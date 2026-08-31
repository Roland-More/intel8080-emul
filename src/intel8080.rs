// This module containts the main class for the emulator, it contains:
// microprocessor's internal structure and initialization functions
// for windowing and audio implementations
use std::fs;
use std::io;

// register symbolic reference <-> index
// index 6 is used for directly accesing the memory address that
// registers H and L point to
pub mod register_indices {
    #[expect(dead_code)]
    pub const B: usize = 0;
    #[expect(dead_code)]
    pub const C: usize = 1;
    #[expect(dead_code)]
    pub const D: usize = 2;
    #[expect(dead_code)]
    pub const E: usize = 3;
    pub const H: usize = 4;
    pub const L: usize = 5;
    pub const M: usize = 6;
    pub const A: usize = 7;
}
use register_indices::H;
use register_indices::L;

pub struct Intel8080 {
    registers: [u8; 8],
    // flag register
    pub s: bool,
    pub z: bool,
    pub ac: bool,
    pub p: bool,
    pub c: bool,

    // program counter, points to the next instruction in memory
    pub pc: u16,

    pub stack_ptr: u16,

    pub ram: [u8; 65536] // 2^16
}

impl Intel8080 {
    // Everything starts at zero
    pub fn new() -> Intel8080 {
        // ---- Processor state init ----
        let i8080 = Intel8080 {
            registers: [0; 8],
            s: false,
            z: false,
            ac: false,
            p: false,
            c: false,
            pc: 0,
            stack_ptr: 0,
            ram: [0; 65536] // 2^16
        };

        i8080
    }
    // Loads the rom as raw data into the addressale memory by filename
    // The ROM starts at memory address 0x0
    pub fn load_rom(&mut self, rom: &str) -> io::Result<()> {
        let bytes = fs::read(rom)?;

        if bytes.len() <= 65536 {
            for (i, byte) in bytes.iter().enumerate() {
                self.ram[i] = *byte;
            }
            self.pc = 0;
        }

        Ok(())
    }
    // wrapper function for accessing registers
    // index 6 is used to directly access the memory address
    // (not a register) that registers H and L point to
    pub fn reg(&mut self, index: usize) -> &mut u8 {
        if index == 6 {
            let address = ((self.registers[H] as u16) << 8) |
                            self.registers[L] as u16;
            return &mut self.ram[address as usize];
        }
        return &mut self.registers[index];
    }
    // Functions for setting the flag
    // register's flags after an instruction
    // Flag list:
    // Sign: If the 7th bit (the highest bit of an 8-bit number) is 1.
    // Zero: If the result (not including overflow) is exactly 0.
    // Auxiliary Carry (Half-Carry):
        // Addition: If the lower 4 bits overflow into the upper 4 bits
        // Logical AND: If the bitwise OR of bit 3 of both operands is 1
    // Parity: If the number of 1s is even.
    // Carry: If the result is larger than an 8-bit max (255), it carried over.

    // sets the S Z P C flags
    pub fn setflags_szpc(&mut self, result: u8, carry_out: bool) {
        self.s = (result & 0x80) != 0;
        self.z = result == 0;
        self.p = result.count_ones() % 2 == 0;
        self.c = carry_out;
    }
    // sets the S Z P  flags
    pub fn setflags_szp(&mut self, result: u8) {
        self.s = (result & 0x80) != 0;
        self.z = result == 0;
        self.p = result.count_ones() % 2 == 0;
    }
}
