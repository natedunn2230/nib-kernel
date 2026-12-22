//! Framebuffer text console.
//!
//! The successor to Nib's earlier VGA text driver. VGA text
//! mode only exists on BIOS PCs; UEFI machines and ARM boards give us a
//! framebuffer instead: a grid of pixels with no built-in characters. So this
//! driver draws each character itself from an 8x8 bitmap font.
//!
//! The structure follows the VGA `Writer`: a cursor (row, column), a colour,
//! `write_byte`, `write_string`, `new_line` (scrolls) and `clear_row`.

use crate::boot::Framebuffer;
use font8x8::legacy::BASIC_LEGACY;

/// Each font pixel is drawn as a SCALE x SCALE block, so 8x8 glyphs become
/// 16x16 on screen: readable on a typical 1024x768 or larger display.
const SCALE: usize = 2;
/// Blank font rows under each line of text, so lines don't touch.
const LINE_GAP: usize = 2;
const CELL_WIDTH: usize = 8 * SCALE;
const CELL_HEIGHT: usize = (8 + LINE_GAP) * SCALE;

/// Drawn for bytes outside printable ASCII, like `0xfe` (■) in VGA text mode.
const UNKNOWN_GLYPH: [u8; 8] = [0x00, 0x3c, 0x3c, 0x3c, 0x3c, 0x3c, 0x3c, 0x00];

/// The classic 16-colour VGA palette, kept from the VGA driver.
#[allow(dead_code)] // a full palette: not every colour is used yet
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Color {
    Black,
    Blue,
    Green,
    Cyan,
    Red,
    Magenta,
    Brown,
    LightGray,
    DarkGray,
    LightBlue,
    LightGreen,
    LightCyan,
    LightRed,
    Pink,
    Yellow,
    White,
}

impl Color {
    /// The colour as (red, green, blue), 0–255 each, matching VGA's palette.
    const fn rgb(self) -> (u8, u8, u8) {
        match self {
            Color::Black => (0x00, 0x00, 0x00),
            Color::Blue => (0x00, 0x00, 0xaa),
            Color::Green => (0x00, 0xaa, 0x00),
            Color::Cyan => (0x00, 0xaa, 0xaa),
            Color::Red => (0xaa, 0x00, 0x00),
            Color::Magenta => (0xaa, 0x00, 0xaa),
            Color::Brown => (0xaa, 0x55, 0x00),
            Color::LightGray => (0xaa, 0xaa, 0xaa),
            Color::DarkGray => (0x55, 0x55, 0x55),
            Color::LightBlue => (0x55, 0x55, 0xff),
            Color::LightGreen => (0x55, 0xff, 0x55),
            Color::LightCyan => (0x55, 0xff, 0xff),
            Color::LightRed => (0xff, 0x55, 0x55),
            Color::Pink => (0xff, 0x55, 0xff),
            Color::Yellow => (0xff, 0xff, 0x55),
            Color::White => (0xff, 0xff, 0xff),
        }
    }
}

pub struct FramebufferConsole {
    fb: Framebuffer,
    columns: usize,
    rows: usize,
    column_position: usize,
    row_position: usize,
    /// Foreground and background, already packed into this framebuffer's pixel format.
    fg: u32,
    bg: u32,
}

impl FramebufferConsole {
    /// Takes over the framebuffer and clears it. Returns `None` for pixel
    /// formats this driver can't draw (anything but 32 bits per pixel).
    pub fn new(fb: Framebuffer) -> Option<Self> {
        if fb.bits_per_pixel != 32 {
            return None;
        }
        let mut console = Self {
            fb,
            columns: fb.width / CELL_WIDTH,
            rows: fb.height / CELL_HEIGHT,
            column_position: 0,
            row_position: 0,
            fg: 0,
            bg: 0,
        };
        console.set_color(Color::White, Color::Black);
        console.clear_screen();
        Some(console)
    }

    pub fn set_color(&mut self, fg: Color, bg: Color) {
        self.fg = self.pack(fg);
        self.bg = self.pack(bg);
    }

    pub fn write_byte(&mut self, byte: u8) {
        if byte == b'\n' {
            self.new_line();
            return;
        }
        if self.column_position >= self.columns {
            self.new_line();
        }
        let glyph = match byte {
            0x20..=0x7e => BASIC_LEGACY[byte as usize],
            _ => UNKNOWN_GLYPH,
        };
        self.draw_glyph(glyph, self.column_position, self.row_position);
        self.column_position += 1;
    }

    pub fn write_string(&mut self, s: &str) {
        for byte in s.bytes() {
            self.write_byte(byte);
        }
    }

    fn new_line(&mut self) {
        if self.row_position + 1 < self.rows {
            self.row_position += 1;
        } else {
            self.scroll();
            self.clear_row(self.rows - 1);
        }
        self.column_position = 0;
    }

    /// Moves every text row up by one, dropping the top row.
    fn scroll(&mut self) {
        let row_bytes = CELL_HEIGHT * self.fb.pitch;
        // SAFETY: both ranges lie inside the framebuffer; `copy` handles the overlap.
        unsafe {
            core::ptr::copy(
                self.fb.address.add(row_bytes),
                self.fb.address,
                (self.rows - 1) * row_bytes,
            );
        }
    }

    fn clear_row(&mut self, row: usize) {
        for y in row * CELL_HEIGHT..(row + 1) * CELL_HEIGHT {
            for x in 0..self.columns * CELL_WIDTH {
                self.put_pixel(x, y, self.bg);
            }
        }
    }

    fn clear_screen(&mut self) {
        for y in 0..self.fb.height {
            for x in 0..self.fb.width {
                self.put_pixel(x, y, self.bg);
            }
        }
    }

    /// Draws an 8x8 glyph into a text cell, plus the blank gap rows below it.
    /// In font8x8, each byte is one row of the glyph and bit 0 is the leftmost pixel.
    fn draw_glyph(&mut self, glyph: [u8; 8], column: usize, row: usize) {
        let x0 = column * CELL_WIDTH;
        let y0 = row * CELL_HEIGHT;
        let gap = [0u8; LINE_GAP];
        for (gy, bits) in glyph.iter().chain(gap.iter()).enumerate() {
            for gx in 0..8 {
                let color = if bits & (1 << gx) != 0 { self.fg } else { self.bg };
                for dy in 0..SCALE {
                    for dx in 0..SCALE {
                        self.put_pixel(x0 + gx * SCALE + dx, y0 + gy * SCALE + dy, color);
                    }
                }
            }
        }
    }

    fn put_pixel(&mut self, x: usize, y: usize, color: u32) {
        let offset = y * self.fb.pitch + x * 4;
        // SAFETY: callers keep x < width and y < height, so the pixel is inside
        // the framebuffer. Volatile: the screen reads this memory, not our code.
        unsafe { (self.fb.address.add(offset) as *mut u32).write_volatile(color) };
    }

    /// Packs a colour into this framebuffer's pixel layout, using the channel
    /// positions the bootloader reported (usually 0x00RRGGBB).
    fn pack(&self, color: Color) -> u32 {
        let (r, g, b) = color.rgb();
        (r as u32) << self.fb.red_shift | (g as u32) << self.fb.green_shift | (b as u32) << self.fb.blue_shift
    }
}

impl core::fmt::Write for FramebufferConsole {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        self.write_string(s);
        Ok(())
    }
}
