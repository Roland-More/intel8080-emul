// This module containts the main class for the emulator, it contains:
// microprocessor's internal structure and initialization functions
// for windowing and audio implementations

// register symbolic reference <-> index
// index 6 is used for directly accesing the memory address that
// registers H and L point to
const B: u8 = 0;
const C: u8 = 1;
const D: u8 = 2;
const E: u8 = 3;
const H: u8 = 4;
const L: u8 = 5;
const A: u8 = 7;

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
    // Everything starts at zero, except:
    // nothing for now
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
}
