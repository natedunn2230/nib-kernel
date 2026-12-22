//! CPU-specific code. Each architecture lives in its own folder and exposes
//! the same small set of functions, re-exported here, so the rest of the
//! kernel can call `arch::halt()` without caring which CPU it runs on.
//!
//! Every architecture provides:
//! - `init()`: early hardware setup (serial port, ...)
//! - `halt() -> !`: stop this CPU forever
//! - `serial::write_str(&str)`: debug output on the platform's UART

#[cfg(target_arch = "x86_64")]
mod x86_64;
#[cfg(target_arch = "x86_64")]
pub use self::x86_64::*;
