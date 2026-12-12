//! CHIP-8 CPU Fetch-Decode-Execute throughput benchmark.
//!
//! Run with:
//!     cargo run --release --example bench

use std::hint::black_box;
use std::time::Instant;

use chip8_vm::Cpu;

fn bench_workload(name: &str, program: &[u16], sub_addr: Option<(usize, &[u16])>, iterations: u64) {
    let mut cpu = Cpu::new();
    cpu.registers[0] = 7;
    cpu.registers[1] = 13;
    cpu.registers[2] = 0x5A;

    cpu.load_program(0x000, program);
    if let Some((addr, sub)) = sub_addr {
        cpu.load_program(addr, sub);
    }

    let mut total_cycles = 0u64;
    let start = Instant::now();
    for _ in 0..iterations {
        cpu.position_in_memory = 0;
        total_cycles += cpu.run();
        black_box(cpu.registers[0]);
    }
    let elapsed = start.elapsed();

    let sec = elapsed.as_secs_f64();
    let mips = (total_cycles as f64 / sec) / 1e6;
    let ns_per_cycle = (sec * 1e9) / total_cycles as f64;

    println!(
        "| {:<32} | {:>11} | {:>7.2} ms | {:>7.2} MIPS | {:>6.2} ns |",
        name,
        total_cycles,
        sec * 1e3,
        mips,
        ns_per_cycle
    );
}

fn main() {
    println!("chip8-vm Fetch-Decode-Execute Throughput Benchmark (release)");
    println!("| Workload | Total Cycles | Elapsed | Throughput | ns/cycle |");
    println!("|---|---:|---:|---:|---:|");

    // 1. Tight ALU sequence (64 ops + HALT = 65 cycles/iter)
    let mut alu_prog = Vec::with_capacity(65);
    for i in 0..64u8 {
        let op = match i % 6 {
            0 => Cpu::opcode_8xy(0, 1, 0x4), // ADD
            1 => Cpu::opcode_8xy(0, 1, 0x5), // SUB
            2 => Cpu::opcode_8xy(0, 2, 0x3), // XOR
            3 => Cpu::opcode_8xy(0, 2, 0x1), // OR
            4 => Cpu::opcode_8xy(0, 2, 0x2), // AND
            _ => Cpu::opcode_8xy(3, 0, 0x0), // MOV
        };
        alu_prog.push(op);
    }
    alu_prog.push(0x0000);
    bench_workload("ALU Mix (ADD/SUB/XOR/OR/AND/MOV)", &alu_prog, None, 1_000_000);

    // 2. Subroutine CALL/RET + ALU (32 calls * 4 cycles + HALT = 129 cycles/iter)
    let mut call_prog = vec![Cpu::opcode_call(0x200); 32];
    call_prog.push(0x0000);
    let sub = [
        Cpu::opcode_8xy(0, 1, 0x4),
        Cpu::opcode_8xy(0, 1, 0x5),
        0x00EE,
    ];
    bench_workload("Subroutine CALL/RET + ALU", &call_prog, Some((0x200, &sub)), 500_000);
}
