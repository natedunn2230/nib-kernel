//! The boot boundary.
//!
//! Every bootloader describes the machine differently. Each one gets an adapter
//! in this folder that turns its data into Nib's own [`BootInfo`]. The rest of
//! the kernel only ever sees `BootInfo`, so supporting a new way to boot (a
//! Raspberry Pi's firmware, a UEFI stub) means adding one adapter file here.

mod limine;

/// Everything the kernel needs to know from whoever booted it.
pub struct BootInfo {
    /// Name and version of the bootloader, for display.
    pub bootloader_name: &'static str,
    pub bootloader_version: &'static str,
    /// The screen, if the machine has one.
    pub framebuffer: Option<Framebuffer>,
    /// Physical memory regions and what they're used for.
    pub memory_map: MemoryMap,
    /// All physical memory is mapped at this virtual offset:
    /// virtual address = physical address + `physical_memory_offset`.
    pub physical_memory_offset: u64,
}

/// A linear framebuffer: a block of memory where each pixel is a few bytes.
#[derive(Clone, Copy)]
pub struct Framebuffer {
    /// Virtual address of the top-left pixel.
    pub address: *mut u8,
    pub width: usize,
    pub height: usize,
    /// Bytes per row. Can be larger than `width * bytes_per_pixel` (padding).
    pub pitch: usize,
    pub bits_per_pixel: u16,
    /// Bit positions of each colour channel inside a pixel.
    pub red_shift: u8,
    pub green_shift: u8,
    pub blue_shift: u8,
}

// The framebuffer is plain memory that only the console touches, behind a lock.
unsafe impl Send for Framebuffer {}

/// What a region of physical memory is used for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryKind {
    /// Free RAM the kernel can use.
    Usable,
    /// Used by the bootloader. Free once we no longer need its data.
    BootloaderReclaimable,
    /// The kernel image and any loaded modules.
    KernelAndModules,
    /// ACPI tables. Free once they have been read.
    AcpiReclaimable,
    /// Firmware-owned ACPI memory. Never touch.
    AcpiNvs,
    /// Screen memory.
    Framebuffer,
    /// Broken RAM reported by the firmware.
    BadMemory,
    /// Anything else: firmware, devices, holes.
    Reserved,
}

#[derive(Debug, Clone, Copy)]
pub struct MemoryRegion {
    pub base: u64,
    pub length: u64,
    pub kind: MemoryKind,
}

/// A fixed-capacity list of memory regions. There is no heap yet, so no `Vec`.
pub struct MemoryMap {
    regions: [MemoryRegion; Self::CAPACITY],
    len: usize,
}

impl MemoryMap {
    pub const CAPACITY: usize = 256;

    pub const fn new() -> Self {
        Self {
            regions: [MemoryRegion { base: 0, length: 0, kind: MemoryKind::Reserved }; Self::CAPACITY],
            len: 0,
        }
    }

    /// Adds a region. Regions past `CAPACITY` are dropped.
    pub fn push(&mut self, region: MemoryRegion) {
        if self.len < Self::CAPACITY {
            self.regions[self.len] = region;
            self.len += 1;
        }
    }

    pub fn regions(&self) -> &[MemoryRegion] {
        &self.regions[..self.len]
    }

    /// Total bytes of memory of one kind.
    pub fn total(&self, kind: MemoryKind) -> u64 {
        self.regions().iter().filter(|r| r.kind == kind).map(|r| r.length).sum()
    }
}

/// Reads the boot information from the bootloader that started Nib.
pub fn init() -> BootInfo {
    limine::boot_info()
}
