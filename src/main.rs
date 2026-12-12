use chip8_vm::Cpu;

fn main() {
    let mut cpu = Cpu::new();

    let x = 5;
    let y = 10;
    cpu.registers[0] = x;
    cpu.registers[1] = y;

    // Main program at 0x000: call subroutine twice, then halt
    cpu.load_program(0x000, &[Cpu::opcode_call(0x100), Cpu::opcode_call(0x100), 0x0000]);

    // Subroutine at 0x100: V0 += V1, V0 -= V1, return
    cpu.load_program(
        0x100,
        &[
            Cpu::opcode_8xy(0, 1, 0x4), // ADD V0, V1
            Cpu::opcode_8xy(0, 1, 0x5), // SUB V0, V1
            0x00EE,                     // RET
        ],
    );

    let cycles = cpu.run();
    assert_eq!(cpu.registers[0], x);

    println!("Executed {cycles} cycles | V0={x} (+{y}, -{y}) => V0={}", cpu.registers[0]);
}
