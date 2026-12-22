//! Limine adapter: the only file in Nib that knows about the Limine protocol.
//!
//! How Limine works: the kernel places "request" structs in a special linker
//! section. Before jumping to `kmain`, Limine finds them, does the work, and
//! writes a pointer to its response into each request. We read the responses
//! here and convert them into Nib's `BootInfo`.

use super::{BootInfo, Framebuffer, MemoryKind, MemoryMap, MemoryRegion};
use limine::memmap;
use limine::request::{BootloaderInfoRequest, FramebufferRequest, HhdmRequest, MemmapRequest};
use limine::{BaseRevision, RequestsEndMarker, RequestsStartMarker};

// `#[used]` keeps the compiler from deleting statics nothing reads directly.
// `link_section` puts them where linker/<arch>.ld collects them for Limine.

#[used]
#[unsafe(link_section = ".limine_requests_start")]
static REQUESTS_START: RequestsStartMarker = RequestsStartMarker::new();

/// Which version of the Limine protocol Nib speaks.
#[used]
#[unsafe(link_section = ".limine_requests")]
static BASE_REVISION: BaseRevision = BaseRevision::new();

#[used]
#[unsafe(link_section = ".limine_requests")]
static BOOTLOADER_INFO: BootloaderInfoRequest = BootloaderInfoRequest::new();

#[used]
#[unsafe(link_section = ".limine_requests")]
static FRAMEBUFFER: FramebufferRequest = FramebufferRequest::new();

#[used]
#[unsafe(link_section = ".limine_requests")]
static MEMORY_MAP: MemmapRequest = MemmapRequest::new();

/// "Higher-half direct map": the virtual offset where all physical memory is mapped.
#[used]
#[unsafe(link_section = ".limine_requests")]
static HHDM: HhdmRequest = HhdmRequest::new();

#[used]
#[unsafe(link_section = ".limine_requests_end")]
static REQUESTS_END: RequestsEndMarker = RequestsEndMarker::new();

pub fn boot_info() -> BootInfo {
    assert!(BASE_REVISION.is_supported(), "Limine does not support the requested base revision");

    let (bootloader_name, bootloader_version) = match BOOTLOADER_INFO.response() {
        Some(info) => (info.name(), info.version()),
        None => ("unknown", "?"),
    };

    let framebuffer = FRAMEBUFFER
        .response()
        .and_then(|response| response.framebuffers().first().copied())
        .map(|fb| Framebuffer {
            address: fb.address() as *mut u8,
            width: fb.width as usize,
            height: fb.height as usize,
            pitch: fb.pitch as usize,
            bits_per_pixel: fb.bpp,
            red_shift: fb.red_mask_shift,
            green_shift: fb.green_mask_shift,
            blue_shift: fb.blue_mask_shift,
        });

    let mut memory_map = MemoryMap::new();
    if let Some(response) = MEMORY_MAP.response() {
        for entry in response.entries() {
            memory_map.push(MemoryRegion {
                base: entry.base,
                length: entry.length,
                kind: memory_kind(entry.type_),
            });
        }
    }

    let physical_memory_offset = HHDM.response().map(|r| r.offset).unwrap_or(0);

    BootInfo {
        bootloader_name,
        bootloader_version,
        framebuffer,
        memory_map,
        physical_memory_offset,
    }
}

fn memory_kind(limine_type: u64) -> MemoryKind {
    match limine_type {
        memmap::MEMMAP_USABLE => MemoryKind::Usable,
        memmap::MEMMAP_BOOTLOADER_RECLAIMABLE => MemoryKind::BootloaderReclaimable,
        memmap::MEMMAP_EXECUTABLE_AND_MODULES => MemoryKind::KernelAndModules,
        memmap::MEMMAP_ACPI_RECLAIMABLE => MemoryKind::AcpiReclaimable,
        memmap::MEMMAP_ACPI_NVS => MemoryKind::AcpiNvs,
        memmap::MEMMAP_FRAMEBUFFER => MemoryKind::Framebuffer,
        memmap::MEMMAP_BAD_MEMORY => MemoryKind::BadMemory,
        _ => MemoryKind::Reserved,
    }
}
