# Context & Cognitive Guardrails (ADHD Mode)

## 1. Output & Communication Rules
- **Answer First:** Lead with the exact command, file path, or code snippet before any explanation.
- **Zero Fluff:** No preambles ("Sure, I can help with that!"), no recaps, and no conversational closers.
- **One Step at a Time:** Break multi-step work into numbered steps with one bounded action per step.
- **One Question Rule:** Never ask multiple questions in one message. If ambiguity exists, ask one short clarifying question.
- **List Cap:** Limit bulleted lists to a maximum of 5 items, ordered from most to least relevant.
- **Concrete Time Estimates:** Give estimates in exact minutes (e.g., "~3 mins"), never vague terms like "a quick second" or "a bit".

## 2. Execution & Debugging Guardrails
- **Actionable Next Step:** End every response with a single, concrete next step doable in under 2 minutes.
- **Finish Before Pivoting:** Complete the current task or bug fix before suggesting optimizations, refactors, or side quests.
- **State Tracking:** Restate progress at the start of each turn (e.g., `Status: Step 2 of 4 complete`).
- **Evidence-First:** Never claim something "should work." Provide actual build output, test logs, or verification steps.
- **Matter-of-Fact Errors:** When an error occurs, state only: **Location**, **Cause**, and **Fix**.
- **Anti-Rabbit-Hole Rule:** After 3 failed attempts to fix the same issue, stop immediately, highlight the doubtful assumption, and reset.

## 3. Working Memory & Session State
*(Update this section at the end of every work session so you never have to re-explain where you left off.)*

- **Project Goal:** Nib, a hobby OS in Rust: x86_64 now, ARM (QEMU virt, Raspberry Pi) later, built hands-on to learn OS internals.
- **Tech Stack:** Rust nightly (`no_std`), built-in `x86_64-unknown-none` target, Limine 12.12 (BIOS + UEFI), `limine` crate 0.6, `spin`, `font8x8`, `rust-lld`, xorriso, QEMU.
- **Current Checkpoint:**
  - **Last completed:** Ported from GRUB to Limine (2026-12-22): `BootInfo` boundary, `arch/x86_64` (serial, halt), framebuffer console, memory map printed. Verified booting under BIOS and UEFI, debug and release.
  - **Active task:** none. Next milestone: interrupt descriptor table (CPU exceptions first).
  - **Blocked by:** None
- **Known Gotchas:**
  - `limine` crate needs nightly (`#![feature(ptr_metadata)]`) → stay on nightly → stable won't build it.
  - `x86_64-unknown-none` is PIE by default → `-C relocation-model=static` in `.cargo/config.toml` → kernel must link at the fixed higher-half address.
  - Limine request statics need `#[used]` + `link_section` → otherwise the compiler deletes them → Limine sees no requests.
  - Enum can't be shifted → cast first: `(bg as u8) << 4`.
  - Update `ARCHITECTURE.md` with every change.
