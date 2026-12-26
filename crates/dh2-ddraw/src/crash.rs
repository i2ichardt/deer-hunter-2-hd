//! Writes crashes to the log: where, the registers, and the return addresses on the stack,
//! which is enough to find the spot in the decompiled code.

use crate::log;
use std::fmt::Write;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use windows_sys::Win32::Foundation::{EXCEPTION_ACCESS_VIOLATION, EXCEPTION_ILLEGAL_INSTRUCTION, EXCEPTION_INT_DIVIDE_BY_ZERO, EXCEPTION_STACK_OVERFLOW};
use windows_sys::Win32::System::Diagnostics::Debug::{AddVectoredExceptionHandler, EXCEPTION_POINTERS, ReadProcessMemory};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleA;
use windows_sys::Win32::System::Threading::GetCurrentProcess;

/// The game's own code.
const CODE: std::ops::Range<u32> = 0x0040_1000..0x0049_f600;

/// Reads memory that may not be there.
fn peek(a: u32) -> Option<u32> {
    let mut v = 0u32;
    let ok = unsafe { ReadProcessMemory(GetCurrentProcess(), a as *const _, (&raw mut v).cast(), 4, std::ptr::null_mut()) };
    (ok != 0).then_some(v)
}

unsafe extern "system" fn handler(e: *mut EXCEPTION_POINTERS) -> i32 {
    static COUNT: AtomicU32 = AtomicU32::new(0);
    unsafe {
        let (r, c) = (&*(*e).ExceptionRecord, &*(*e).ContextRecord);
        let bad = matches!(r.ExceptionCode, EXCEPTION_ACCESS_VIOLATION | EXCEPTION_ILLEGAL_INSTRUCTION | EXCEPTION_INT_DIVIDE_BY_ZERO | EXCEPTION_STACK_OVERFLOW);
        if bad && COUNT.fetch_add(1, Relaxed) < 4 {
            let mut s = format!(
                "CRASH {:x} at {:x} (address {:x}; our dll at {:x})\n  eax {:x} ebx {:x} ecx {:x} edx {:x} esi {:x} edi {:x} ebp {:x} esp {:x}\n  stack:",
                r.ExceptionCode, c.Eip, r.ExceptionInformation[1], GetModuleHandleA(c"ddraw.dll".as_ptr().cast()) as usize,
                c.Eax, c.Ebx, c.Ecx, c.Edx, c.Esi, c.Edi, c.Ebp, c.Esp
            );
            for i in 0..1500 {
                let Some(v) = peek(c.Esp + i * 4) else { break };
                // A return address has a call before it.
                if CODE.contains(&v) && (peek(v - 5).is_some_and(|b| b as u8 == 0xe8) || (2..7).any(|n| peek(v - n).is_some_and(|b| b as u8 == 0xff && (b >> 8) as u8 & 0x38 == 0x10))) {
                    let _ = write!(s, " {v:x}");
                }
            }
            log::line(&s);
        }
    }
    0 // go on as if we weren't here
}

pub fn install() {
    unsafe { AddVectoredExceptionHandler(1, Some(handler)) };
}
