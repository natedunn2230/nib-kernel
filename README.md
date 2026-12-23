# Nib

A small hobby operating system kernel written in Rust, built to learn how operating systems work. It boots on x86_64 PCs (BIOS and UEFI) through the [Limine](https://github.com/Limine-Bootloader/Limine) bootloader. ARM support (QEMU `virt`, Raspberry Pi) is planned.

Today Nib boots, reads the machine's memory map, and prints to the screen and the serial port:

```
Hello from Nib!
Booted by Limine 12.12.0
Physical memory is mapped at 0xffff800000000000

Memory map:
  0x0000001000 - 0x000007a000       484 KiB  BootloaderReclaimable
  0x000007a000 - 0x000009f000       148 KiB  Usable
  ...
Total usable: 253 MiB
```

## Getting started (macOS)

These steps are for macOS with [Homebrew](https://brew.sh). They work on Apple Silicon and Intel Macs.

### 1. Install the tools

```sh
brew install rustup qemu limine xorriso
```

| Tool | Used for |
| --- | --- |
| `rustup` | Installs the Rust compiler |
| `qemu` | Emulates a PC to run Nib in |
| `limine` | The bootloader, plus its boot files |
| `xorriso` | Builds the bootable ISO image |

### 2. Put rustup on your PATH

Homebrew's `rustup` is "keg-only", so it isn't on your PATH by default. Add this to `~/.zshrc`, then open a new terminal:

```sh
export PATH="/opt/homebrew/opt/rustup/bin:$HOME/.cargo/bin:$PATH"
```

On an Intel Mac, use `/usr/local/opt/rustup/bin` instead of `/opt/homebrew/opt/rustup/bin`.

### 3. Build and run

```sh
cd nib
cargo run
```

The first build downloads the right Rust toolchain by itself. `rust-toolchain.toml` pins Rust nightly and the bare-metal targets, so there's no separate Rust setup step.

A QEMU window opens showing Nib's output, and the same text appears in your terminal through the serial port. Close the QEMU window to stop.

## Everyday commands

| Command | What it does |
| --- | --- |
| `cargo run` | Build, then boot in QEMU with BIOS firmware |
| `NIB_FIRMWARE=uefi cargo run` | Boot with UEFI firmware instead |
| `cargo run -- -m 1G` | Give the VM 1 GiB of RAM (default 256 MiB) |
| `NIB_SERIAL=file:log.txt cargo run` | Write serial output to `log.txt` instead of the terminal |
| `cargo build` | Compile only |
| `cargo build --release` | Optimized build |
| `cargo check` | Fast error check without building |

Anything after `cargo run --` is passed straight to QEMU.

## Project layout

```
src/
├── main.rs          kmain, the kernel entry point, and the panic handler
├── boot/            bootloader adapters → BootInfo (Limine today)
├── arch/x86_64/     CPU-specific code: serial port, I/O ports, halt
├── drivers/         device drivers: framebuffer text console
└── console.rs       print! and println!
linker/x86_64.ld     where each part of the kernel goes in memory
limine.conf          bootloader menu
scripts/run.sh       builds the ISO and starts QEMU
```

**[ARCHITECTURE.md](ARCHITECTURE.md)** explains how everything fits together, with plain-language notes for readers new to OS development and a glossary. Start there.

## Troubleshooting

| Problem | Fix |
| --- | --- |
| `cargo: command not found` | Step 2: rustup isn't on your PATH. Open a new terminal after editing `~/.zshrc`. |
| `brew: No such keg` or `limine: command not found` in `scripts/run.sh` | `brew install limine xorriso` |
| Build error mentioning `feature` or `ptr_metadata` | You're on stable Rust. Run from inside the `nib` folder so `rust-toolchain.toml` selects nightly. |
| QEMU window stays black | Check the terminal: serial output still appears there. The screen console only runs on 32-bit-per-pixel framebuffers. |
| QEMU restarts in a loop | The kernel crashed before it could print. Interrupt handling isn't implemented yet, so CPU errors reset the machine. |
