//! x86_64 support.

mod port;
pub mod serial;

/// Early hardware setup. Call once, first thing in `kmain`.
pub fn init() {
    serial::init();
}

/// Stops this CPU forever: interrupts off, then halt in a loop.
pub fn halt() -> ! {
    loop {
        // SAFETY: `cli` and `hlt` only stop this CPU; they touch no memory.
        unsafe { core::arch::asm!("cli", "hlt", options(nomem, nostack)) };
    }
}
