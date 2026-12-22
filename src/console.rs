//! The kernel console: where `print!` and `println!` go.
//!
//! Output fans out to every available device: always the serial port (from
//! the first instruction), plus the framebuffer once `init` has found a screen.
//! Code that prints never needs to know which devices exist.

use crate::boot::BootInfo;
use crate::drivers::framebuffer::FramebufferConsole;
use spin::Mutex;

/// The screen console, if there is a screen. `None` until `init` runs.
static SCREEN: Mutex<Option<FramebufferConsole>> = Mutex::new(None);

/// Connects the screen, if the bootloader gave us a usable framebuffer.
pub fn init(boot_info: &BootInfo) {
    if let Some(fb) = boot_info.framebuffer {
        *SCREEN.lock() = FramebufferConsole::new(fb);
    }
}

/// Sends text to the serial port; implements `fmt::Write` so it can format.
struct Serial;

impl core::fmt::Write for Serial {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        crate::arch::serial::write_str(s);
        Ok(())
    }
}

#[doc(hidden)]
pub fn _print(args: core::fmt::Arguments) {
    use core::fmt::Write;
    let _ = Serial.write_fmt(args);
    if let Some(screen) = SCREEN.lock().as_mut() {
        let _ = screen.write_fmt(args);
    }
}

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => ($crate::console::_print(format_args!($($arg)*)));
}

#[macro_export]
macro_rules! println {
    () => ($crate::print!("\n"));
    ($($arg:tt)*) => ($crate::print!("{}\n", format_args!($($arg)*)));
}
