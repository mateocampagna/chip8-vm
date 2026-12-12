# chip8-vm

[![CI](https://github.com/mateocampagna/chip8-vm/actions/workflows/ci.yml/badge.svg)](https://github.com/mateocampagna/chip8-vm/actions/workflows/ci.yml)
![Rust](https://img.shields.io/badge/Rust-2024-black?logo=rust)
![Dependencies: Zero](https://img.shields.io/badge/Dependencies-Zero-blue)
![License: MIT](https://img.shields.io/badge/License-MIT-green.svg)

A zero-dependency **CHIP-8 CPU core emulator** written in Rust implementing the **Fetch-Decode-Execute** cycle, 4 KiB RAM, 16 registers (`V0`–`VF`), a 16-level call stack with overflow/underflow guards, and a 64×32 framebuffer.

---

## Architecture

```rust
pub struct Cpu {
    pub registers: [u8; 16],           // General-purpose registers V0–VF (VF = flag)
    pub position_in_memory: usize,     // Program Counter (PC)
    pub memory: [u8; 0x1000],          // 4 KiB RAM (big-endian 16-bit opcodes)
    pub stack: [u16; 16],              // 16-level subroutine return stack
    pub stack_pointer: usize,          // Stack Pointer (SP)
    pub display: [bool; 64 * 32],      // 64x32 monochrome display buffer
}
```

### Key Features
- **Full 0x8XY ALU Family:** `MOV`, `OR`, `AND`, `XOR`, `ADD`, and `SUB` with accurate `VF` carry (`8xy4`) and not-borrow (`8xy5`) flag semantics via Rust's `overflowing_add` / `overflowing_sub`.
- **Safe Subroutine Control:** Nested `CALL` (`2NNN`) and `RET` (`00EE`) with explicit stack overflow (`SP >= 16`) and underflow (`SP == 0`) protection.
- **Modular Opcode Helpers:** `const fn` constructors (`Cpu::opcode_8xy`, `Cpu::opcode_call`) and `Cpu::load_program` for writing readable, testable bytecode programs.

---

## Implemented Opcodes

| Opcode | Mnemonic | Description |
| :--- | :--- | :--- |
| `0x0000` | `HALT` | Terminates execution loop |
| `0x00E0` | `CLS` | Clears the 64×32 display buffer |
| `0x00EE` | `RET` | Returns from subroutine (pops PC from call stack) |
| `0x2NNN` | `CALL addr` | Pushes PC and jumps to subroutine at `NNN` |
| `0x8XY0` | `MOV Vx, Vy` | Sets `Vx = Vy` |
| `0x8XY1` | `OR Vx, Vy` | Sets `Vx = Vx | Vy` |
| `0x8XY2` | `AND Vx, Vy` | Sets `Vx = Vx & Vy` |
| `0x8XY3` | `XOR Vx, Vy` | Sets `Vx = Vx ^ Vy` |
| `0x8XY4` | `ADD Vx, Vy` | Sets `Vx = Vx + Vy`; sets `VF = 1` on carry, else `0` |
| `0x8XY5` | `SUB Vx, Vy` | Sets `Vx = Vx - Vy`; sets `VF = 1` on no borrow, else `0` |

---

## Benchmarks

Fetch-Decode-Execute loop throughput (`examples/bench.rs`) in release mode on an **AMD Ryzen 7 5700G (8C/16T), Fedora Linux**.

| Workload | Total Cycles | Elapsed | Throughput | Latency |
| --- | ---: | ---: | ---: | ---: |
| ALU Mix (`ADD`/`SUB`/`XOR`/`OR`/`AND`/`MOV`) | 65,000,000 | 224.10 ms | **290.05 MIPS** | 3.45 ns/cycle |
| Subroutine `CALL`/`RET` + ALU | 64,500,000 | 130.59 ms | **493.91 MIPS** | 2.02 ns/cycle |

---

## Quick Start, Testing & Benchmarking

Requires Rust (`cargo`).

```bash
git clone https://github.com/mateocampagna/chip8-vm.git
cd chip8-vm

# Run the demo program
cargo run

# Run all 7 unit tests (ALU, VF carry/borrow flags, nested CALL/RET, CLS, stack guards)
cargo test

# Lint with Clippy
cargo clippy --all-targets -- -D warnings

# Run release throughput benchmark
cargo run --release --example bench
```

---

## License

MIT License — see [`LICENSE`](./LICENSE). Built by **Mateo Campagna**.
