# Nib architecture

_Last updated: 2026-12-22_

## Start here: OS basics in plain terms

Each section below opens with an **In plain terms** note for readers new to OS development. The technical detail follows it. Words in **bold** are defined in the [Glossary](#glossary) at the end.

**What a kernel is.** When you write a web app, a lot of machinery sits under your code: the browser or Node, then the operating system, then the hardware. The **kernel** is the bottom layer of the operating system. It's the one program that talks to the hardware directly. It hands out memory, decides which program runs next, and turns raw devices (a screen, a disk, a network card) into things other programs can use. Nib is a kernel, so for Nib there's nothing underneath except the hardware itself.

**What's missing when you are the kernel.** Things you take for granted don't exist yet:

- No `console.log`: printing text means writing to the screen's memory or to a serial port yourself.
- No `new` or `malloc`: there's no **heap** until the kernel builds one.
- No crash reporter: if the kernel breaks badly, the machine just resets.
- No standard library: Rust's `std` assumes an OS underneath. Nib uses `core`, the part of Rust that works anywhere.

**How a computer starts.** Power on → **firmware** (built into the motherboard) checks the hardware and finds something bootable → a **bootloader** loads the kernel into memory and jumps to it → the kernel takes over. Nib's bootloader is Limine.

**How Nib runs on a Mac.** **QEMU** is an emulator: a program that pretends to be a whole PC. Nib boots inside QEMU exactly as it would on real hardware, and a crash only closes a window.

## Overview

> **In plain terms:** Nib is written in Rust and runs on bare hardware (no OS under it). A bootloader called Limine starts it. Nib keeps everything specific to Limine in one file, so swapping the bootloader later is easy. It can print text two ways: to the screen, and to a **serial port**, a simple text cable that QEMU connects to your terminal. Rust is used in "nightly" form (the experimental channel), because some OS crates need features that aren't stable yet.

Nib is a hobby kernel in Rust, built to run on x86_64 today and on ARM (QEMU `virt`, Raspberry Pi) later. The Limine bootloader starts it in 64-bit mode, and every bootloader-specific detail is turned into Nib's own `BootInfo` at one boundary. Output goes to the serial port and to a framebuffer text console.

| Piece | Choice |
| --- | --- |
| Language | Rust nightly, `no_std`, `no_main` |
| Target | Built-in `x86_64-unknown-none` (later also `aarch64-unknown-none`) |
| Bootloader | Limine 12.12 (Limine boot protocol), BIOS and UEFI from one ISO |
| Boot info | `limine` crate 0.6, used only in `src/boot/limine.rs` |
| Output | COM1 serial (16550 UART) + framebuffer console with an 8x8 font |
| Emulator | QEMU (`qemu-system-x86_64 -M q35`), BIOS by default or UEFI (edk2) |

What works today: boot under BIOS and UEFI, read the memory map, framebuffer and physical memory offset from Limine, print formatted text to serial and screen with scrolling, print panic messages. Nothing else exists yet: no interrupts, no allocator, no input.

## Layering

> **In plain terms:** this is the same idea as layering a web app into routes, services and data access. The diagram shows who calls whom. `kmain` is the kernel's "main function". It calls three kinds of code, each in its own folder:
>
> - `boot/` knows how *this bootloader* describes the machine, and translates that into Nib's own format, `BootInfo`. Think of it as an adapter around a third-party API.
> - `arch/` ("architecture") knows how *this CPU* works. x86_64 (Intel and AMD) and ARM (Raspberry Pi, Apple Silicon) do the same jobs with different instructions, so each gets its own folder.
> - `drivers/` and `console` know how to talk to *devices*, like the screen.
>
> The payoff is the three rules below: to run Nib on a Raspberry Pi later, you add new files to `boot/` and `arch/`, and the rest of the kernel doesn't change.

```
              kmain (src/main.rs)
                     │
     ┌───────────────┼──────────────────┐
     ▼               ▼                  ▼
   boot::init()   console (println!)   arch::halt(), arch::init()
     │               │        │              │
     ▼               ▼        ▼              ▼
 boot/limine.rs  drivers/   arch::serial   arch/x86_64/
 (only file that framebuffer (COM1 today,  (port I/O, serial,
  knows Limine)  .rs         PL011 on ARM)  cli/hlt)
     │
     ▼
  BootInfo ── memory map, framebuffer, physical memory offset, bootloader name
```

Three rules keep Nib portable:

1. **Only `src/boot/<loader>.rs` knows a bootloader.** It fills in `BootInfo`. A Raspberry Pi boot path will be `src/boot/rpi.rs`, filling the same struct from a device tree.
2. **Only `src/arch/<cpu>/` knows a CPU.** Each architecture exports the same functions: `init()`, `halt()`, `serial::write_str()`. `src/arch/mod.rs` re-exports the one being built.
3. **`println!` never knows which devices exist.** The console sends text to every available output.

## Boot flow

> **In plain terms:** this is everything that happens between pressing the power button and Nib printing its first line.
>
> 1. **Firmware** runs first. Old PCs use **BIOS** (from the 1980s); modern ones use **UEFI**. Nib supports both, because the ISO file contains a boot entry for each.
> 2. **Limine** loads Nib's program file into memory. It also gets the CPU into **64-bit mode**. x86 CPUs start up pretending to be a 1978 chip (**real mode**, 16-bit), and have to be switched step by step into modern mode. Limine does that for us.
> 3. Limine sets up **virtual memory** (explained under Memory layout), then jumps to `kmain`.
> 4. `kmain` turns on the serial port, reads what Limine found out about the machine, sets up the screen, prints a report and stops the CPU (**halt**).
>
> "Interrupts off" in the diagram means the CPU ignores hardware signals like key presses for now. Handling those is a later milestone.

```
 Stage                                         CPU state
 ┌───────────────────────────────────────┐
 │ Firmware (BIOS or UEFI)               │ ··· BIOS: 16-bit real mode
 │ Loads Limine from the ISO             │     UEFI: 64-bit already
 └───────────────────┬───────────────────┘
                     ▼
 ┌───────────────────────────────────────┐
 │ Limine 12.12                          │ ··· switches to 64-bit long mode
 │ Reads boot/limine/limine.conf,        │     itself on BIOS
 │ loads boot/nib (ELF), finds requests  │
 │ in .limine_requests, fills responses, │
 │ maps the kernel at 0xffffffff80000000 │
 │ and all RAM at 0xffff800000000000     │
 └───────────────────┬───────────────────┘
                     ▼
 ┌───────────────────────────────────────┐
 │ kmain (src/main.rs)                   │ ··· 64-bit, paging on,
 │ arch::init()  → serial ready          │     interrupts off,
 │ boot::init()  → BootInfo              │     Limine's stack
 │ console::init → framebuffer console   │
 │ print boot info and memory map, halt  │
 └───────────────────────────────────────┘
```

### How Limine requests work

> **In plain terms:** it works like filling out a form and leaving it in a known drawer. Nib puts a set of "request" structs in a special labelled area of its program file. Before Nib even starts, Limine opens that area, reads each request ("please tell me the memory map", "please give me a screen"), does the work, and writes its answer back next to each one. When `kmain` runs, the answers are already waiting. It's like a config object that a framework fills in before calling your code.
>
> `#[used]` matters because the compiler deletes code and data that nothing appears to use. No Rust code reads these structs before Limine writes to them, so without `#[used]` the compiler would throw the form away.

The kernel asks Limine for things by placing **request** structs in the `.limine_requests` linker section, between a start and an end marker. Limine scans that section before jumping to `kmain`, does the work, and writes a pointer to a **response** into each request. Nib requests:

| Request | Gives |
| --- | --- |
| `BaseRevision` | Which protocol version Nib speaks. Checked first. |
| `BootloaderInfoRequest` | Bootloader name and version |
| `FramebufferRequest` | The screen: address, size, pitch, pixel format |
| `MemmapRequest` | Physical memory regions and their types |
| `HhdmRequest` | The higher-half direct map offset |

`#[used]` stops the compiler from deleting the request statics, since no Rust code reads them before Limine writes to them.

## Memory layout

> **In plain terms:** RAM is one long row of numbered bytes. The number of a byte is its **physical address**. But programs, including the kernel, don't use physical addresses directly. The CPU has a translation layer called **paging**: every address the code uses is a **virtual address**, and a set of lookup tables (**page tables**) maps it to a physical one, in 4 KiB chunks called **pages**. It's like URL routing: the path in the request isn't where the file actually lives on disk, a routing table decides that.
>
> Why bother? Because it lets the kernel put things wherever it wants, mark memory read-only or non-executable, and later give every program its own private view of memory.
>
> Addresses are 64-bit numbers, written in hex. The ones starting with `0xffff…` are near the very top of the address space, called the **higher half**. Kernels traditionally live there and leave the lower half for user programs. Limine sets up two areas for Nib:
>
> - **The kernel itself** at `0xffffffff80000000`, split into parts with different permissions: code you can run but not change, constants you can read but not change, and variables you can change but not run. Mistakes then crash loudly instead of silently corrupting things.
> - **All of physical RAM**, copied into view at `0xffff800000000000`. To read physical address `P`, Nib reads virtual address `0xffff800000000000 + P`. This is called the **higher-half direct map** (HHDM), and it's how the kernel will reach any piece of RAM it needs.

| Virtual address | What lives there |
| --- | --- |
| `0xffffffff80000000` | `.limine_requests` (read-write) |
| `0xffffffff80001000` + | `.text` (read-execute), then `.rodata` (read-only), then `.data` and `.bss` (read-write), each page-aligned |
| `0xffff800000000000` + phys | All physical memory (the higher-half direct map). Physical address P is readable at `0xffff800000000000 + P`. |

The kernel is linked at a fixed address in the top 2 GiB (`linker/x86_64.ld`), which is what the `kernel` code model expects. Limine maps each ELF segment with matching page permissions, so writing to code or executing data faults.

Measured in QEMU with `-m 256M`: 253 MiB usable under BIOS (20 regions), 202 MiB under UEFI (35 regions, more held by firmware).

## The boot boundary (`src/boot/`)

> **In plain terms:** `BootInfo` is Nib's own "machine description" type. Limine's data comes in Limine's format. `src/boot/limine.rs` converts it into `BootInfo`, the same way you'd map a third-party API response into your own domain model. Nothing outside `src/boot/` ever sees Limine's types.
>
> The **memory map** is the most important part. It's a list of RAM regions with a label for each: free to use, used by the firmware, holding the kernel, holding the screen, and so on. It's the kernel's only reliable source for "which memory may I use?". Writing to the wrong region can corrupt firmware data or hardware. The **framebuffer** entry describes the screen (see below).
>
> It's stored in a fixed-size array, not a `Vec`, because a `Vec` needs a heap, and Nib doesn't have one yet.

`BootInfo` is Nib's own description of the machine:

| Field | Type | Meaning |
| --- | --- | --- |
| `bootloader_name`, `bootloader_version` | `&'static str` | For display |
| `framebuffer` | `Option<Framebuffer>` | Address, width, height, pitch, bits per pixel, channel shifts |
| `memory_map` | `MemoryMap` | Up to 256 `MemoryRegion { base, length, kind }`, stored in a fixed array (no heap yet) |
| `physical_memory_offset` | `u64` | Virtual = physical + this |

`MemoryKind` has Nib's own names: `Usable`, `BootloaderReclaimable`, `KernelAndModules`, `AcpiReclaimable`, `AcpiNvs`, `Framebuffer`, `BadMemory`, `Reserved`.

## Console and output

> **In plain terms:** `println!` works like `console.log` with two transports. Every message goes to the **serial port** and, once the screen is set up, to the screen too. The code calling `println!` doesn't know or care which outputs exist.
>
> Serial matters because it's simple and robust. It works from the very first line of `kmain`, and if the screen code breaks, the log still reaches your terminal.
>
> A **mutex** (here, a **spinlock**) guards the screen, so two pieces of code can't draw at the same time and garble the text. "Spin" means a waiting caller just loops until the lock is free. There's no scheduler yet that could put it to sleep instead.

```
println!("x = {}", 42)
  └─ print!("{}\n", format_args!(...))
       └─ console::_print(args)
            ├─ Serial.write_fmt     → arch::serial::write_str → COM1 (\n sent as \r\n)
            └─ SCREEN.lock()        → FramebufferConsole::write_fmt
                                        └─ write_byte → draw_glyph → put_pixel (volatile)
```

- **Serial works from the first instruction**, before `console::init`, and survives anything that breaks the screen. It's the kernel's log. In `cargo run` it prints to the terminal.
- **The screen** is `Option<FramebufferConsole>` behind a `spin::Mutex`, set by `console::init` when Limine provides a 32-bit-per-pixel framebuffer.

### Framebuffer console (`src/drivers/framebuffer.rs`)

> **In plain terms:** a **framebuffer** is a block of memory where every few bytes are one pixel on screen: write a number there and the pixel changes colour. It's like a `<canvas>` with `putImageData`, except the "image data" is the screen itself. There are no letters built in, so the console draws them itself. It uses a **bitmap font**: each character is an 8 × 8 grid of on/off dots, stored as 8 bytes (one byte per row, one bit per dot). To print "A", the console looks up A's 8 bytes and colours the matching pixels. Each dot is drawn 2 × 2 pixels so the text is readable.
>
> **Volatile** writes tell the compiler "don't optimize this away". The compiler sees memory being written but never read back, and could decide the writes are pointless. The screen *is* reading them; the compiler just can't see that.

Built on the design of Nib's earlier VGA text driver: a cursor (`row_position`, `column_position`), `write_byte`, `write_string`, `new_line` (scrolls), `clear_row`, and the 16-colour VGA palette as `Color`.

| Detail | Value |
| --- | --- |
| Font | `font8x8` crate, `BASIC_LEGACY` table (ASCII 0–127), bit 0 = leftmost pixel |
| Cell size | 16 × 20 pixels: each font pixel drawn 2 × 2, plus 2 blank font rows between lines |
| At 1280 × 800 | 80 columns × 40 rows |
| Non-ASCII bytes | Drawn as a filled box, like `0xfe` in VGA text mode |
| Colours | `Color::rgb()` gives VGA's RGB values; `pack` shifts them into the pixel format Limine reports |
| Scrolling | `core::ptr::copy` moves the pixels of rows 1..n up by one text row, then the last row is cleared |

### Serial (`src/arch/x86_64/serial.rs`)

> **In plain terms:** a **serial port** sends text one bit at a time over a wire. It's the oldest and simplest way for a computer to talk to the outside world, and every PC, Pi and microcontroller has some form of one. QEMU connects it to your terminal, which is why `cargo run` shows the kernel's output there.
>
> On x86, you talk to the serial chip through **I/O ports**: a separate set of numbered "mailboxes" that x86 CPUs reach with two special instructions, `in` and `out`. COM1, the first serial port, sits at port number `0x3F8`. Settings like "115200 baud" (bits per second) are written into the chip at startup. ARM chips have no ports, so the ARM version will talk to its serial chip through memory addresses instead.

COM1 at I/O port `0x3F8`, set to 115200 baud, 8N1, FIFOs on, polled (no interrupts). `port.rs` wraps the `in` / `out` instructions. A spinlock keeps two messages from interleaving.

## Build pipeline

> **In plain terms:** think of it as a build-and-deploy script. Cargo compiles the Rust code into a program file (an **ELF** file: the standard executable format on Linux-like systems). A **linker script** decides where in memory each part of the program goes, which normal apps never have to think about. Then a script packs the kernel and the bootloader into an **ISO**, a disc image like an old CD, which is what QEMU "inserts" and boots from.
>
> A **target** tells the Rust compiler what kind of machine it's compiling for. `x86_64-unknown-none` means "64-bit x86, no operating system". Its settings avoid CPU features that are unsafe in a kernel. For example, it doesn't use the CPU's floating-point registers, because saving and restoring them on every interrupt would be costly.

One command, `cargo run`, takes the source to a running VM:

1. **Compile** for the built-in `x86_64-unknown-none` target, with `-C relocation-model=static` so the kernel links at a fixed address. No custom target JSON and no `build-std`: rustup ships a prebuilt `core` for this target.
2. **Link.** `build.rs` passes `-T linker/<arch>.ld` to `rust-lld`, which writes the ELF to `target/x86_64-unknown-none/debug/nib`.
3. **Package.** The runner, `scripts/run.sh`, copies the kernel, `limine.conf` and Limine's boot files into `target/iso_root/`. The boot files come from `LIMINE_DIR`, or from Homebrew's `limine` package on macOS.
4. **Make the ISO.** `xorriso` builds `target/nib.iso` with both a BIOS and a UEFI boot entry, then `limine bios-install` patches in the BIOS boot code.
5. **Boot.** `qemu-system-x86_64 -M q35 -m 256M -cdrom target/nib.iso -serial stdio`.

| Command | Does |
| --- | --- |
| `cargo run` | Build and boot under BIOS, serial in the terminal |
| `NIB_FIRMWARE=uefi cargo run` | Boot under UEFI (QEMU's edk2 firmware) |
| `NIB_SERIAL=file:log.txt cargo run` | Send serial output to a file |
| `cargo run -- <qemu args>` | Extra QEMU arguments |
| `LIMINE_DIR=<dir> cargo run` | Use Limine boot files from `<dir>` (Linux/WSL). Default: Homebrew's `limine` package |
| `NIB_OVMF=<file> cargo run` | Use this UEFI firmware image. Default: searched in Homebrew and common Linux paths |
| `cargo build --release` | Optimized kernel |

`x86_64-unknown-none` already has the kernel settings the old custom target had: no red zone, soft-float (no SSE/AVX), `kernel` code model, abort on panic.

## Source map

> **In plain terms:** a quick "where does this live" table. The general pattern: `boot/` adapts the bootloader, `arch/` wraps the CPU, `drivers/` talks to devices, `console.rs` is the logging front door, and `main.rs` runs the startup sequence.

| File | Role |
| --- | --- |
| `src/main.rs` | `kmain` (entry point), the panic handler |
| `src/boot/mod.rs` | `BootInfo`, `Framebuffer`, `MemoryMap`, `MemoryKind`, `boot::init()` |
| `src/boot/limine.rs` | Limine requests, conversion to `BootInfo` |
| `src/console.rs` | `print!` / `println!`, fan-out to serial and screen |
| `src/drivers/mod.rs` | Lists the drivers |
| `src/drivers/framebuffer.rs` | Framebuffer text console and the `Color` palette |
| `src/arch/mod.rs` | Picks the architecture being built and re-exports it |
| `src/arch/x86_64/mod.rs` | `init()`, `halt()` |
| `src/arch/x86_64/port.rs` | `inb` / `outb` for x86 I/O ports |
| `src/arch/x86_64/serial.rs` | COM1 serial driver |
| `linker/x86_64.ld` | Higher-half layout, Limine request section, one segment per permission |
| `build.rs` | Passes `linker/<arch>.ld` to the linker |
| `limine.conf` | Limine menu: one entry, no timeout, `boot():/boot/nib` |
| `scripts/run.sh` | Builds the Limine ISO and starts QEMU |
| `.cargo/config.toml` | Default target, static relocation, the runner |
| `Cargo.toml` | Dependencies: `limine` 0.6, `spin` 0.9, `font8x8` 0.3 |
| `rust-toolchain.toml` | Pins Rust nightly and the bare-metal targets; rustup installs them automatically |
| `README.md` | Getting started: install, build, run, troubleshooting |
| `ARCHITECTURE.md` | This document. Update it with every change. |

## Limitations and next steps

> **In plain terms:** right now Nib can boot and report, but it can't *respond* to anything. The next big piece is **interrupts**: the CPU's way of saying "stop what you're doing, something happened", for example a key press, a timer tick, or an error like dividing by zero. Without an interrupt handler, an error has nowhere to go, the CPU gives up (a **triple fault**), and QEMU resets.
>
> After that comes memory management: tracking which 4 KiB chunks of RAM are free (a **frame allocator**), then a **heap** so `Box` and `Vec` work. Then the ARM port, and eventually **multitasking**: running several things by switching between them many times a second.

Nib boots and reports the machine, but it can't react to anything yet: one CPU fault and QEMU resets.

Known limitations:

- **No interrupt handling.** Any CPU exception triple-faults.
- **32-bit pixels only.** The console stays off for other framebuffer formats; serial still works.
- **Screen drawing is slow.** Every pixel is a separate volatile write, and scrolling copies the whole screen. Fine for a boot log.
- **Locks aren't interrupt-safe.** A `println!` inside a future interrupt handler can deadlock if the interrupted code held the same lock.
- **Limine's stack** (64 KiB by default) is still in use, with no guard page.
- **x86_64 only so far.** The `arch/` and `boot/` split is in place for ARM, but no ARM code exists yet.

Planned milestones, in order:

- [x] VGA text driver with colours, scrolling and a `println!` macro (GRUB era, since replaced)
- [x] Move to Limine with a `BootInfo` boundary, BIOS and UEFI boot
- [x] Framebuffer console and serial output, behind one `println!`
- [x] Read the memory map and print the available RAM
- [ ] Interrupt descriptor table: CPU exceptions, then timer and keyboard
- [ ] Physical frame allocator and a kernel heap
- [ ] aarch64 on `qemu-system-aarch64 -M virt` with Limine (UEFI), PL011 serial
- [ ] Native Raspberry Pi boot: `src/boot/rpi.rs` from the device tree
- [ ] Multitasking

## Glossary

| Term | Meaning |
| --- | --- |
| BIOS | The original PC firmware (1980s). Starts the CPU in 16-bit real mode. |
| Bootloader | The program that loads the kernel into memory and starts it. Nib uses Limine. |
| Device tree | A data file that describes an ARM board's hardware (where each device lives). Raspberry Pis use one. |
| ELF | The standard format for executable files on Linux-like systems. Nib's kernel is an ELF file. |
| Firmware | Software built into the machine that runs first at power-on: BIOS or UEFI. |
| Frame allocator | Kernel code that tracks which 4 KiB chunks of physical RAM are free. Planned. |
| Framebuffer | Memory where each few bytes are one screen pixel. Writing there changes the screen. |
| Halt | Stopping the CPU (`hlt` instruction). Nib halts when it has nothing left to do. |
| Heap | Memory handed out on demand (`Box`, `Vec`, `new`). Nib doesn't have one yet. |
| Higher half | The top half of the 64-bit address space, where kernels traditionally live. |
| HHDM | Higher-half direct map: all physical RAM mapped at one fixed virtual offset (`0xffff800000000000` in Nib). |
| Interrupt | A signal that makes the CPU pause and run a handler: a key press, a timer tick, or an error. |
| I/O port | x86-only numbered channels to old devices, used with the `in` and `out` instructions. |
| ISO | A disc image file. QEMU boots Nib from one. |
| Kernel | The core of the OS: the one program that controls the hardware directly. |
| Linker script | Instructions telling the linker where each part of the program goes in memory. |
| Long mode / 64-bit mode | The CPU's modern 64-bit operating mode. Rust code needs it. |
| Memory map | The list of RAM regions and what each is used for, provided by the bootloader. |
| Multitasking | Running several tasks by switching between them quickly. Planned. |
| Mutex / spinlock | A lock so only one piece of code uses something at a time. A spinlock waits by looping. |
| Page / page table | Paging works in 4 KiB chunks (pages). Page tables are the lookup tables from virtual to physical addresses. |
| Paging | The CPU feature that translates virtual addresses to physical ones. |
| Physical address | A byte's real position in RAM. |
| QEMU | An emulator that pretends to be a whole computer. Nib runs in it. |
| Real mode | The 16-bit mode x86 CPUs start in, for compatibility with 1978 software. |
| Serial port | A simple one-bit-at-a-time text connection. Nib's log goes there (COM1 on x86). |
| Target | What the compiler builds for: CPU type and OS. Nib's is `x86_64-unknown-none` (no OS). |
| Triple fault | What happens when the CPU hits an error it can't report. The machine resets. |
| UEFI | Modern PC firmware, replacing BIOS. ARM servers and some Pis can use it too. |
| Virtual address | The address code actually uses. Paging translates it to a physical address. |
| Volatile | A read or write the compiler must not optimize away, used for hardware memory. |

