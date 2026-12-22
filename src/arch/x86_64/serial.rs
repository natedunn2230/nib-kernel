//! COM1 serial port (a 16550 UART at I/O port 0x3F8).
//!
//! Serial output shows up in the terminal that runs QEMU, and it survives a
//! crash that wipes the screen, which makes it the kernel's most reliable log.
//! The ARM port will provide the same functions for the PL011 UART.

use super::port::{inb, outb};
use spin::Mutex;

const COM1: u16 = 0x3F8;

// Register offsets from the base port.
const DATA: u16 = 0; // send/receive byte (or baud divisor low byte when DLAB is set)
const INTERRUPT_ENABLE: u16 = 1; // (or baud divisor high byte when DLAB is set)
const FIFO_CONTROL: u16 = 2;
const LINE_CONTROL: u16 = 3;
const MODEM_CONTROL: u16 = 4;
const LINE_STATUS: u16 = 5;

/// Line status bit: the transmit buffer is empty, so we can send the next byte.
const TRANSMIT_EMPTY: u8 = 1 << 5;

/// Serialises writers so two messages don't interleave mid-line.
static LOCK: Mutex<()> = Mutex::new(());

/// Sets COM1 to 115200 baud, 8 data bits, no parity, 1 stop bit.
pub fn init() {
    // SAFETY: standard 16550 setup sequence on the COM1 ports.
    unsafe {
        outb(COM1 + INTERRUPT_ENABLE, 0x00); // no interrupts: we poll
        outb(COM1 + LINE_CONTROL, 0x80); // DLAB on: next two writes set the baud divisor
        outb(COM1 + DATA, 0x01); // divisor 1 = 115200 baud (low byte)
        outb(COM1 + INTERRUPT_ENABLE, 0x00); // (high byte)
        outb(COM1 + LINE_CONTROL, 0x03); // DLAB off; 8 bits, no parity, 1 stop bit
        outb(COM1 + FIFO_CONTROL, 0xC7); // enable and clear the FIFOs
        outb(COM1 + MODEM_CONTROL, 0x03); // data terminal ready + request to send
    }
}

fn write_byte(byte: u8) {
    // SAFETY: polling the status register and writing the data register of COM1.
    unsafe {
        while inb(COM1 + LINE_STATUS) & TRANSMIT_EMPTY == 0 {
            core::hint::spin_loop();
        }
        outb(COM1 + DATA, byte);
    }
}

/// Writes a string. `\n` becomes `\r\n`, which terminals expect.
pub fn write_str(s: &str) {
    let _guard = LOCK.lock();
    for byte in s.bytes() {
        if byte == b'\n' {
            write_byte(b'\r');
        }
        write_byte(byte);
    }
}
