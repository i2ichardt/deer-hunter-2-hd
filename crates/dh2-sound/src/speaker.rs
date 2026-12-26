//! Hands what [`Sounds`] mixes to Windows. Nothing else in this crate opens a sound card.

use crate::{RATE, Sounds};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, mpsc};
use std::thread::JoinHandle;
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::Media::Audio::*;
use windows_sys::Win32::Media::MMSYSERR_NOERROR;
use windows_sys::Win32::System::Threading::{CreateEventW, WaitForSingleObject};

/// Four pieces of 23 ms wait to be played: enough not to run dry, and a click is still heard at once.
const PIECES: usize = 4;
const FRAMES: usize = 512;

/// Plays sounds until it is dropped.
pub struct Speaker {
    sounds: Arc<Mutex<Sounds>>,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Speaker {
    /// Fails if there is nothing to play on.
    pub fn open(sounds: Sounds) -> Result<Speaker, String> {
        let sounds = Arc::new(Mutex::new(sounds));
        let stop = Arc::new(AtomicBool::new(false));
        let (tell, opened) = mpsc::channel();
        let (theirs, stopped) = (sounds.clone(), stop.clone());
        let thread = std::thread::spawn(move || match Device::open() {
            Ok(mut d) => {
                let _ = tell.send(Ok(()));
                // Ends by itself if the sound card is unplugged.
                while !stopped.load(Relaxed) && d.fill(|| lock(&theirs).render(FRAMES)).is_ok() {}
            }
            Err(e) => {
                let _ = tell.send(Err(e));
            }
        });
        opened.recv().map_err(|e| e.to_string())??;
        Ok(Speaker { sounds, stop, thread: Some(thread) })
    }

    pub fn sounds(&self) -> MutexGuard<'_, Sounds> {
        lock(&self.sounds)
    }
}

impl Drop for Speaker {
    fn drop(&mut self) {
        self.stop.store(true, Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

fn lock(s: &Mutex<Sounds>) -> MutexGuard<'_, Sounds> {
    s.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The standard output, with a ring of pieces. It stays on the thread that made it.
struct Device {
    out: HWAVEOUT,
    /// Set by Windows each time it is through with a piece.
    done: HANDLE,
    /// Windows keeps pointers to both until a piece is done, so they never move.
    pieces: Box<[(WAVEHDR, [i16; FRAMES * 2])]>,
}

fn check(what: &str, result: u32) -> Result<(), String> {
    if result == MMSYSERR_NOERROR { Ok(()) } else { Err(format!("{what} failed with {result}")) }
}

impl Device {
    fn open() -> Result<Device, String> {
        let format = WAVEFORMATEX {
            wFormatTag: WAVE_FORMAT_PCM as u16,
            nChannels: 2,
            nSamplesPerSec: RATE,
            nAvgBytesPerSec: RATE * 4,
            nBlockAlign: 4,
            wBitsPerSample: 16,
            cbSize: 0,
        };
        unsafe {
            let done = CreateEventW(null(), 0, 0, null());
            let mut out = null_mut();
            let r = waveOutOpen(&mut out, WAVE_MAPPER, &format, done as usize, 0, CALLBACK_EVENT);
            if let Err(e) = check("waveOutOpen", r) {
                CloseHandle(done);
                return Err(e);
            }
            let empty = || (std::mem::zeroed::<WAVEHDR>(), [0; FRAMES * 2]);
            let mut d = Device { out, done, pieces: (0..PIECES).map(|_| empty()).collect() };
            for (h, data) in &mut d.pieces {
                h.lpData = data.as_mut_ptr().cast();
                h.dwBufferLength = size_of_val(data) as u32;
                check("waveOutPrepareHeader", waveOutPrepareHeader(out, h, size_of::<WAVEHDR>() as u32))?;
            }
            Ok(d)
        }
    }

    /// Fills every piece that isn't waiting to be played, then waits for one to be done.
    fn fill(&mut self, mut next: impl FnMut() -> Vec<i16>) -> Result<(), String> {
        for (h, data) in &mut self.pieces {
            // Windows changes the flags behind the compiler's back.
            if unsafe { (&raw const h.dwFlags).read_volatile() } & WHDR_INQUEUE == 0 {
                data.copy_from_slice(&next());
                check("waveOutWrite", unsafe { waveOutWrite(self.out, h, size_of::<WAVEHDR>() as u32) })?;
            }
        }
        unsafe { WaitForSingleObject(self.done, 100) };
        Ok(())
    }
}

impl Drop for Device {
    fn drop(&mut self) {
        unsafe {
            waveOutReset(self.out);
            for (h, _) in &mut self.pieces {
                waveOutUnprepareHeader(self.out, h, size_of::<WAVEHDR>() as u32);
            }
            waveOutClose(self.out);
            CloseHandle(self.done);
        }
    }
}
