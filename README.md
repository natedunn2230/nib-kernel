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

## Getting started

Pick your platform. Every path ends with `cargo run` booting Nib in QEMU.

- [macOS](#macos) (Apple Silicon or Intel)
- [Linux](#linux) (Debian/Ubuntu, Fedora, Arch)
- [Windows](#windows) (through WSL2)

### macOS

Uses [Homebrew](https://brew.sh).

1. **Install the tools:**

   ```sh
   brew install rustup qemu limine xorriso
   ```

2. **Put rustup on your PATH.** Homebrew's `rustup` is "keg-only", so it isn't on your PATH by default. Add this line to `~/.zshrc`, then open a new terminal:

   ```sh
   export PATH="/opt/homebrew/opt/rustup/bin:$HOME/.cargo/bin:$PATH"
   ```

   On an Intel Mac, use `/usr/local/opt/rustup/bin` instead of `/opt/homebrew/opt/rustup/bin`.

3. **Build and run:**

   ```sh
   cd nib
   cargo run
   ```

### Linux

1. **Install the tools** with your distribution's package manager:

   | Distribution | Command |
   | --- | --- |
   | Debian / Ubuntu | `sudo apt install qemu-system-x86 xorriso ovmf git make gcc curl` |
   | Fedora | `sudo dnf install qemu-system-x86 xorriso edk2-ovmf git make gcc curl` |
   | Arch | `sudo pacman -S qemu-desktop xorriso edk2-ovmf git base-devel curl` |

   `ovmf` / `edk2-ovmf` is the UEFI firmware for QEMU. It's only needed for `NIB_FIRMWARE=uefi`.

2. **Install Rust** with the official installer, then open a new terminal:

   ```sh
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

3. **Get Limine.** Download its prebuilt boot files and build its small `limine` tool:

   ```sh
   git clone https://github.com/limine-bootloader/limine.git --branch=v11.x-binary --depth=1 ~/limine
   make -C ~/limine
   ```

   Then tell Nib where it is. Add this line to `~/.bashrc` (or `~/.zshrc`) and open a new terminal:

   ```sh
   export LIMINE_DIR="$HOME/limine"
   ```

   The `v11.x-binary` branch is the newest prebuilt release on GitHub. Nib is tested with Limine 11.4 and 12.12.

4. **Build and run:**

   ```sh
   cd nib
   cargo run
   ```

### Windows

Nib's build script is a Bash script, so on Windows it runs inside **WSL2** (Windows Subsystem for Linux), a real Linux environment built into Windows 10 and 11.

1. **Install WSL2 with Ubuntu.** Open PowerShell **as Administrator** and run:

   ```powershell
   wsl --install -d Ubuntu
   ```

   Restart when asked. Ubuntu then opens and asks you to create a Linux username and password.

2. **Follow the [Linux](#linux) steps** inside the Ubuntu terminal, using the Debian / Ubuntu command in step 1.

3. **Keep the project inside Linux.** Clone or copy Nib to your Linux home folder (for example `~/nib`), not to `/mnt/c/...`. Builds there are much faster, and file permissions work correctly.

4. **Build and run** from the Ubuntu terminal with `cargo run`. On Windows 11, the QEMU window opens like any other app (WSLg). If no window appears, run `cargo run -- -display none`: the output still shows in the terminal through the serial port.

### What to expect

The first `cargo run` downloads the right Rust toolchain by itself: `rust-toolchain.toml` pins Rust nightly and the bare-metal targets, so there's no separate Rust setup step.

A QEMU window opens showing Nib's output, and the same text appears in your terminal through the serial port. Close the QEMU window to stop.

## Everyday commands

| Command | What it does |
| --- | --- |
| `cargo run` | Build, then boot in QEMU with BIOS firmware |
| `NIB_FIRMWARE=uefi cargo run` | Boot with UEFI firmware instead |
| `cargo run -- -m 1G` | Give the VM 1 GiB of RAM (default 256 MiB) |
| `NIB_SERIAL=file:log.txt cargo run` | Write serial output to `log.txt` instead of the terminal |
| `cargo run -- -display none` | No QEMU window; output only in the terminal |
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
| `cargo: command not found` | Rust isn't on your PATH. macOS: step 2. Linux: open a new terminal after installing Rust. |
| `error: set LIMINE_DIR to your Limine folder` | Linux / Windows: step 3 of the Linux setup. Open a new terminal after editing `~/.bashrc`. |
| `brew: No such keg` or `limine: command not found` (macOS) | `brew install limine xorriso` |
| `error: no UEFI firmware found` | Install `ovmf` (Debian/Ubuntu) or `edk2-ovmf` (Fedora, Arch), or point `NIB_OVMF` at an `OVMF_CODE.fd` file. |
| `qemu-system-x86_64: command not found` | Install QEMU for your platform (step 1). |
| Build error mentioning `feature` or `ptr_metadata` | You're on stable Rust. Run from inside the `nib` folder so `rust-toolchain.toml` selects nightly. |
| QEMU window stays black | Check the terminal: serial output still appears there. The screen console only runs on 32-bit-per-pixel framebuffers. |
| QEMU restarts in a loop | The kernel crashed before it could print. Interrupt handling isn't implemented yet, so CPU errors reset the machine. |
