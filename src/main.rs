#![no_std] // no standard library: there's no OS underneath us to provide files, threads, etc.
#![no_main] // no normal `main`: nothing exists yet to call it

mod arch; // CPU-specific code (x86_64 today, aarch64 later)
mod boot; // bootloader adapters → BootInfo
mod console; // print! / println!
mod drivers; // hardware drivers

use boot::MemoryKind;
use core::panic::PanicInfo;

/// Kernel entry point. Limine jumps here with the CPU already in 64-bit mode,
/// paging on, the kernel mapped in the higher half, and a stack ready.
#[unsafe(no_mangle)]
extern "C" fn kmain() -> ! {
    arch::init();
    let boot_info = boot::init();
    console::init(&boot_info);

    println!("Hello from Nib!");
    println!(
        "Booted by {} {}",
        boot_info.bootloader_name, boot_info.bootloader_version
    );

    println!(
        "Physical memory is mapped at {:#x}",
        boot_info.physical_memory_offset
    );

    println!();
    println!("Memory map:");
    for region in boot_info.memory_map.regions() {
        println!(
            "  {:#012x} - {:#012x}  {:>8} KiB  {:?}",
            region.base,
            region.base + region.length,
            region.length / 1024,
            region.kind
        );
    }
    let usable_mib = boot_info.memory_map.total(MemoryKind::Usable) / (1024 * 1024);
    println!("Total usable: {} MiB", usable_mib);

    arch::halt();
}

/// Called on panic. Without std, we must provide this ourselves.
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("{}", info);
    arch::halt();
}
