//! x86 I/O ports.
//!
//! Besides memory, x86 CPUs have a separate 64 KiB "port" address space for
//! talking to older devices: the serial port, the keyboard controller, the
//! timer. The `in` and `out` instructions read and write a byte at a port.
//! Other CPUs (ARM, RISC-V) have no ports; their devices are memory-mapped.

/// Writes a byte to an I/O port.
///
/// # Safety
/// Writing to a port can reconfigure hardware; the caller must know the device.
pub unsafe fn outb(port: u16, value: u8) {
    unsafe {
        core::arch::asm!("out dx, al", in("dx") port, in("al") value, options(nomem, nostack, preserves_flags));
    }
}

/// Reads a byte from an I/O port.
///
/// # Safety
/// Reading some ports has side effects on the device.
pub unsafe fn inb(port: u16) -> u8 {
    let value: u8;
    unsafe {
        core::arch::asm!("in al, dx", out("al") value, in("dx") port, options(nomem, nostack, preserves_flags));
    }
    value
}
