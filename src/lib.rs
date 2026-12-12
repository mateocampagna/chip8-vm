pub const MEMORY_SIZE: usize = 0x1000;
pub const REGISTER_COUNT: usize = 16;
pub const STACK_DEPTH: usize = 16;
pub const DISPLAY_WIDTH: usize = 64;
pub const DISPLAY_HEIGHT: usize = 32;

/// Core CHIP-8 CPU implementing the Fetch-Decode-Execute cycle, 4 KiB RAM,
/// 16 general-purpose registers (V0–VF), a 16-level call stack, and a 64x32 display buffer.
pub struct Cpu {
    pub registers: [u8; REGISTER_COUNT],
    pub position_in_memory: usize,
    pub memory: [u8; MEMORY_SIZE],
    pub stack: [u16; STACK_DEPTH],
    pub stack_pointer: usize,
    pub display: [bool; DISPLAY_WIDTH * DISPLAY_HEIGHT],
}

impl Default for Cpu {
    fn default() -> Self {
        Self::new()
    }
}

impl Cpu {
    pub fn new() -> Self {
        Self {
            registers: [0; REGISTER_COUNT],
            position_in_memory: 0,
            memory: [0; MEMORY_SIZE],
            stack: [0; STACK_DEPTH],
            stack_pointer: 0,
            display: [false; DISPLAY_WIDTH * DISPLAY_HEIGHT],
        }
    }

    /// Loads big-endian 16-bit opcodes into RAM starting at `start_addr`.
    pub fn load_program(&mut self, start_addr: usize, opcodes: &[u16]) {
        assert!(
            start_addr + opcodes.len() * 2 <= MEMORY_SIZE,
            "Program exceeds 4 KiB memory bounds"
        );
        let mut pc = start_addr;
        for &op in opcodes {
            self.memory[pc] = (op >> 8) as u8;
            self.memory[pc + 1] = (op & 0xFF) as u8;
            pc += 2;
        }
    }

    /// Reads the 16-bit big-endian opcode at the current program counter.
    #[inline]
    pub fn read_curr_opcode(&self) -> u16 {
        let p = self.position_in_memory;
        let hi = self.memory[p] as u16;
        let lo = self.memory[p + 1] as u16;
        (hi << 8) | lo
    }

    /// Executes a single Fetch-Decode-Execute cycle. Returns `true` on HALT (`0x0000`).
    #[inline]
    pub fn step(&mut self) -> bool {
        let op_code = self.read_curr_opcode();
        self.position_in_memory += 2;

        let c = ((op_code & 0xF000) >> 12) as u8;
        let x = ((op_code & 0x0F00) >> 8) as u8;
        let y = ((op_code & 0x00F0) >> 4) as u8;
        let d = (op_code & 0x000F) as u8;
        let nnn = op_code & 0x0FFF;

        match c {
            0x0 => self.exec_0(op_code),
            0x2 => {
                self.call(nnn);
                false
            }
            0x8 => {
                self.exec_8xy(x, y, d);
                false
            }
            _ => todo!("unimplemented opcode {:04x}", op_code),
        }
    }

    /// Runs the CPU loop until HALT (`0x0000`) and returns the number of executed cycles.
    pub fn run(&mut self) -> u64 {
        let mut cycles = 0u64;
        loop {
            cycles += 1;
            if self.step() {
                return cycles;
            }
        }
    }

    fn exec_0(&mut self, op_code: u16) -> bool {
        match op_code {
            0x0000 => true, // HALT
            0x00E0 => {
                self.display.fill(false); // CLS
                false
            }
            0x00EE => {
                self.ret(); // RET
                false
            }
            _ => todo!("unimplemented 0x0 opcode {:04x}", op_code),
        }
    }

    fn exec_8xy(&mut self, x: u8, y: u8, d: u8) {
        match d {
            0x0 => self.mov_xy(x, y),
            0x1 => self.or_xy(x, y),
            0x2 => self.and_xy(x, y),
            0x3 => self.xor_xy(x, y),
            0x4 => self.add_xy(x, y),
            0x5 => self.sub_xy(x, y),
            _ => todo!("unimplemented 8xy{:x}", d),
        }
    }

    // ALU operations
    fn mov_xy(&mut self, x: u8, y: u8) {
        self.registers[x as usize] = self.registers[y as usize];
    }

    fn or_xy(&mut self, x: u8, y: u8) {
        self.registers[x as usize] |= self.registers[y as usize];
    }

    fn and_xy(&mut self, x: u8, y: u8) {
        self.registers[x as usize] &= self.registers[y as usize];
    }

    fn xor_xy(&mut self, x: u8, y: u8) {
        self.registers[x as usize] ^= self.registers[y as usize];
    }

    fn add_xy(&mut self, x: u8, y: u8) {
        let arg1 = self.registers[x as usize];
        let arg2 = self.registers[y as usize];
        let (value, carry) = arg1.overflowing_add(arg2);
        self.registers[x as usize] = value;
        self.registers[0xF] = u8::from(carry);
    }

    fn sub_xy(&mut self, x: u8, y: u8) {
        let arg1 = self.registers[x as usize];
        let arg2 = self.registers[y as usize];
        let (value, borrow) = arg1.overflowing_sub(arg2);
        self.registers[x as usize] = value;
        self.registers[0xF] = u8::from(!borrow);
    }

    // Stack control
    fn call(&mut self, addr: u16) {
        if self.stack_pointer >= self.stack.len() {
            panic!("Stack overflow: exceeded max depth of {}", self.stack.len());
        }
        self.stack[self.stack_pointer] = self.position_in_memory as u16;
        self.stack_pointer += 1;
        self.position_in_memory = addr as usize;
    }

    fn ret(&mut self) {
        if self.stack_pointer == 0 {
            panic!("Stack underflow: RET executed with empty call stack");
        }
        self.stack_pointer -= 1;
        self.position_in_memory = self.stack[self.stack_pointer] as usize;
    }

    // Opcode construction helpers
    pub const fn opcode_8xy(x: u8, y: u8, d: u8) -> u16 {
        (0x8 << 12) | ((x as u16) << 8) | ((y as u16) << 4) | (d as u16)
    }

    pub const fn opcode_call(addr: u16) -> u16 {
        0x2000 | (addr & 0x0FFF)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alu_bitwise_and_mov_operations() {
        let mut cpu = Cpu::new();
        cpu.registers[0] = 0b1010_0000;
        cpu.registers[1] = 0b0011_1100;
        cpu.registers[2] = 0x42;

        cpu.load_program(
            0x000,
            &[
                Cpu::opcode_8xy(0, 1, 0x1), // OR  -> 1011_1100
                Cpu::opcode_8xy(0, 1, 0x2), // AND -> 0011_1100
                Cpu::opcode_8xy(0, 1, 0x3), // XOR -> 0000_0000
                Cpu::opcode_8xy(0, 2, 0x0), // MOV -> 0x42
                0x0000,
            ],
        );

        let cycles = cpu.run();
        assert_eq!(cycles, 5);
        assert_eq!(cpu.registers[0], 0x42);
    }

    #[test]
    fn add_sets_and_clears_vf_carry_flag() {
        let mut cpu = Cpu::new();
        cpu.registers[0] = 250;
        cpu.registers[1] = 10;
        cpu.load_program(0x000, &[Cpu::opcode_8xy(0, 1, 0x4), 0x0000]);
        cpu.run();
        assert_eq!(cpu.registers[0], 4);
        assert_eq!(cpu.registers[0xF], 1);

        let mut cpu2 = Cpu::new();
        cpu2.registers[0] = 20;
        cpu2.registers[1] = 15;
        cpu2.load_program(0x000, &[Cpu::opcode_8xy(0, 1, 0x4), 0x0000]);
        cpu2.run();
        assert_eq!(cpu2.registers[0], 35);
        assert_eq!(cpu2.registers[0xF], 0);
    }

    #[test]
    fn sub_sets_vf_not_borrow_flag() {
        let mut cpu = Cpu::new();
        cpu.registers[0] = 15;
        cpu.registers[1] = 5;
        cpu.load_program(0x000, &[Cpu::opcode_8xy(0, 1, 0x5), 0x0000]);
        cpu.run();
        assert_eq!(cpu.registers[0], 10);
        assert_eq!(cpu.registers[0xF], 1); // no borrow

        let mut cpu2 = Cpu::new();
        cpu2.registers[0] = 5;
        cpu2.registers[1] = 15;
        cpu2.load_program(0x000, &[Cpu::opcode_8xy(0, 1, 0x5), 0x0000]);
        cpu2.run();
        assert_eq!(cpu2.registers[0], 246);
        assert_eq!(cpu2.registers[0xF], 0); // borrow occurred
    }

    #[test]
    fn nested_subroutine_call_and_ret() {
        let mut cpu = Cpu::new();
        cpu.registers[0] = 5;
        cpu.registers[1] = 10;

        cpu.load_program(0x000, &[Cpu::opcode_call(0x100), Cpu::opcode_call(0x100), 0x0000]);
        cpu.load_program(0x100, &[Cpu::opcode_call(0x200), 0x00EE]);
        cpu.load_program(0x200, &[Cpu::opcode_8xy(0, 1, 0x4), 0x00EE]);

        cpu.run();
        assert_eq!(cpu.registers[0], 25);
        assert_eq!(cpu.stack_pointer, 0);
    }

    #[test]
    fn clear_screen_resets_display_buffer() {
        let mut cpu = Cpu::new();
        cpu.display.fill(true);
        cpu.load_program(0x000, &[0x00E0, 0x0000]);
        cpu.run();
        assert!(cpu.display.iter().all(|&px| !px));
    }

    #[test]
    #[should_panic(expected = "Stack overflow")]
    fn call_detects_stack_overflow() {
        let mut cpu = Cpu::new();
        // Self-recursive call at 0x000 exceeds 16-level stack
        cpu.load_program(0x000, &[Cpu::opcode_call(0x000)]);
        cpu.run();
    }

    #[test]
    #[should_panic(expected = "Stack underflow")]
    fn ret_detects_stack_underflow() {
        let mut cpu = Cpu::new();
        cpu.load_program(0x000, &[0x00EE]);
        cpu.run();
    }
}
