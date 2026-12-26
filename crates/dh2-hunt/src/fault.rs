//! Writes down where the program crashed, in `Crash report.txt` beside it.
//!
//! Twice it ended right after its first start, before it had said anything, and it didn't do so
//! again in hundreds of tries. The name of the module tells whether a driver or another program's
//! overlay is to blame.

use std::ffi::c_void;
use std::fmt::Write;

#[repr(C)]
struct Record {
    code: u32,
    flags: u32,
    next: *const Record,
    address: *const c_void,
    count: u32,
    more: [usize; 15],
}
#[repr(C)]
struct Pointers {
    record: *const Record,
    context: *const c_void,
}

unsafe extern "system" {
    fn SetUnhandledExceptionFilter(f: Option<unsafe extern "system" fn(*const Pointers) -> i32>) -> *const c_void;
    fn GetModuleHandleExW(flags: u32, address: *const c_void, module: *mut *const c_void) -> i32;
    fn GetModuleFileNameW(module: *const c_void, name: *mut u16, size: u32) -> u32;
    fn GetCurrentProcess() -> *const c_void;
    fn TerminateProcess(process: *const c_void, code: u32) -> i32;
    fn RtlCaptureStackBackTrace(skip: u32, count: u32, all: *mut *const c_void, hash: *mut u32) -> u16;
}

/// The file that this address belongs to, and how far into it.
fn place(address: *const c_void) -> String {
    const FROM_ADDRESS: u32 = 4;
    const COUNT_UNCHANGED: u32 = 2;
    let mut module = std::ptr::null();
    let mut name = [0u16; 512];
    // Both only fill in the variables given to them, which are large enough.
    let long = unsafe {
        if GetModuleHandleExW(FROM_ADDRESS | COUNT_UNCHANGED, address, &mut module) == 0 {
            return format!("{address:p}, in no module");
        }
        GetModuleFileNameW(module, name.as_mut_ptr(), name.len() as u32)
    };
    format!("{} + {:#x}", String::from_utf16_lossy(&name[..long as usize]), address as usize - module as usize)
}

unsafe extern "system" fn crashed(p: *const Pointers) -> i32 {
    // Windows gives valid pointers here.
    let record = unsafe { &*(*p).record };
    let mut all = [std::ptr::null(); 48];
    let count = unsafe { RtlCaptureStackBackTrace(0, all.len() as u32, all.as_mut_ptr(), std::ptr::null_mut()) };
    let mut s = format!("Error {:#x} at {}\n", record.code, place(record.address));
    all[..count as usize].iter().for_each(|&a| _ = writeln!(s, "  {}", place(a)));
    note(&s);
    // Then Windows ends the program as usual.
    0
}

fn note(s: &str) {
    eprint!("{s}");
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::fs::write(exe.with_file_name("Crash report.txt"), format!("Deer Hunter II, version {}\n{s}", env!("CARGO_PKG_VERSION")));
    }
}

/// Writes down what was wrong with files, in `Problems.txt` beside the program. Each start begins
/// a new one when it has something to say.
pub fn note_problems() {
    static FIRST: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
    let all = dh2_formats::pack::problems();
    if all.is_empty() {
        return;
    }
    let text = all.join("\n") + "\n";
    eprint!("{text}");
    let first = FIRST.swap(false, std::sync::atomic::Ordering::Relaxed);
    let file = std::env::current_exe().and_then(|p| std::fs::OpenOptions::new().create(true).write(true).truncate(first).append(!first).open(p.with_file_name("Problems.txt")));
    if let Ok(mut f) = file {
        let _ = std::io::Write::write_all(&mut f, text.as_bytes());
    }
}

/// Ends the program at once. All files are written by now. The usual way gives every driver a turn,
/// and NVIDIA's for DirectX, which its Vulkan starts too, once crashed in it.
pub fn end(code: u32) -> ! {
    use std::io::Write;
    let _ = std::io::stdout().flush();
    unsafe { TerminateProcess(GetCurrentProcess(), code) };
    std::process::exit(code as i32)
}

pub fn watch() {
    unsafe { SetUnhandledExceptionFilter(Some(crashed)) };
    let usual = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |p| {
        note(&format!("{p}\n{}\n", std::backtrace::Backtrace::force_capture()));
        usual(p);
    }));
}

#[cfg(test)]
mod tests {
    #[test]
    fn addresses_have_a_module() {
        let s = super::place(super::watch as *const () as *const _);
        assert!(s.contains(".exe + 0x"), "{s}");
    }
}
