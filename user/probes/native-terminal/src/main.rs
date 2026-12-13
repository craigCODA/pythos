#![cfg_attr(not(test), no_std)]
#![cfg_attr(not(test), no_main)]

#[cfg(not(test))]
use core::{arch::asm, panic::PanicInfo};
#[cfg(not(test))]
use pythos_shared::native_terminal::{LINE_LEN, REPLY_LEN};

/// Interpret one terminal line in the protected request task.
///
/// # Safety
/// PythCore must provide disjoint, private input and output regions with the
/// respective lengths and permissions for the duration of the invocation.
#[cfg(not(test))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _start(input: *const [u8; LINE_LEN], output: *mut [u8; REPLY_LEN]) -> ! {
    // SAFETY: PythCore provides an initialized read-only page with at least
    // LINE_LEN bytes and byte alignment. The task borrows it until the return
    // trap with no concurrent writer. Violating admission could fault or make
    // the read invalid.
    let reply = pythos_user_native_terminal::interpret(unsafe { &*input });
    // SAFETY: PythCore dedicates a separate writable page to this invocation
    // with at least REPLY_LEN bytes and byte alignment. Only this task writes
    // it, and PythCore reads it after the return trap. An invalid pointer or
    // concurrent access could fault or corrupt the reply.
    unsafe { output.write(reply.encode()) };
    // SAFETY: PythCore arms the ring-3 breakpoint return for this invocation.
    // No pointers or stack space are accessed by this sequence. If execution
    // resumes here, UD2 faults within the same protected task.
    unsafe { asm!("int3", "ud2", options(noreturn, nostack)) };
}

#[cfg(not(test))]
#[panic_handler]
fn panic(_info: &PanicInfo<'_>) -> ! {
    // SAFETY: PythCore contains ring-3 faults for the lifetime of this task.
    // UD2 accesses no memory and has no alignment or concurrency requirements.
    // The fault ends the invocation without returning a reply.
    unsafe { asm!("ud2", options(noreturn, nomem, nostack)) };
}
