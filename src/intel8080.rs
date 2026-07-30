// This module containts the main class for the emulator, it contains:
// microprocessor's internal structure and initialization functions
// for windowing and audio implementations
use std::fs;
use std::io;

// register symbolic reference <-> index
// index 6 is used for directly accesing the memory address that
// registers H and L point to
#[expect(dead_code)]
const B: u8 = 0;
#[expect(dead_code)]
const C: u8 = 1;
#[expect(dead_code)]
const D: u8 = 2;
#[expect(dead_code)]
const E: u8 = 3;
#[expect(dead_code)]
const H: u8 = 4;
#[expect(dead_code)]
const L: u8 = 5;
#[expect(dead_code)]
const A: u8 = 7;

#[expect(dead_code)]
pub struct Intel8080 {
    pub reg: [u8; 8],
    // flag register
    pub s: bool,
    pub z: bool,
    pub a: bool,
    pub p: bool,
    pub c: bool,

    // program counter, points to the next instruction in memory
    pub pc: u16,

    pub sp: u16,

    pub ram: [u8; 65536] // 2^16
}

impl Intel8080 {
    // Everything starts at zero
    pub fn new() -> Intel8080 {
        // ---- Processor state init ----
        let i8080 = Intel8080 {
            reg: [0; 8],
            s: false,
            z: false,
            a: false,
            p: false,
            c: false,
            pc: 0,
            sp: 0,
            ram: [0; 65536] // 2^16
        };

        i8080
    }
    // Loads the rom as raw data into the addressale memory by filename
    pub fn load_rom(&mut self, rom: &str) -> io::Result<()> {
        let bytes = fs::read(rom)?;

        if bytes.len() <= 65536 {
            for (i, byte) in bytes.iter().enumerate() {
                self.ram[i] = *byte; // The ROM starts at memory address 0x0
            }
            self.pc = 0;
        }

        Ok(())
    }
}
