// This module contains the logic for all the instructions of the
// intel 8080 microprocessor, theres also helper functions for
use crate::Intel8080;
use crate::A;

impl Intel8080 {
    // Processes a single instruction
    // Returns the number of cycles the instruction
    // takes or -1 if the instruction is invalid or
    // the program ends
    pub fn exec_next(&mut self) -> i32 {
        // fetch instruction
        let opcode = self.ram[self.pc as usize];
        self.pc += 1;
        // decoding / checking for operands
        let byte2 = self.get_byte2(opcode);
        #[expect(unused_variables)]
        let byte3 = self.get_byte3(opcode);
        // --- instruction execution ----
        match opcode {
            // ACI d8 - ADD IMMEDIATE WITH CARRY
            // adds the contents of the second instruction byte
            // and the carry bit to the contents of the accumulator
            // 2 bytes
            // 7 cycles
            // flags: S Z A P C
            0xCE => {
                let a_before = *self.reg(A);
                let carry_in = self.c;

                let (result, carry_out) = a_before.carrying_add(byte2, carry_in);
                *self.reg(A) = result;
                // set flags
                self.setflags_szpc(result, carry_out);
                self.a = (a_before & 0x0F) + (byte2 & 0x0F) + (carry_in as u8) > 0x0F;

                return 7
            }

            _ => -1
        }
    }
    // Checks if the opcode has an operand
    // if yes then it retrieves it
    // if not it returns a 0
    fn get_byte2(&mut self, opcode: u8) -> u8 {
        let mut operand = false;
        match opcode {
            0xCE => { operand = true }

            _ => ()
        }
        if operand {
            let byte = self.ram[self.pc as usize];
            self.pc += 1;
            return byte;
        } else {
            return 0;
        }
    }
    // Checks if the opcode has a second operand
    // if yes then it retrieves it
    // if not it returns a 0
    fn get_byte3(&mut self, opcode: u8) -> u8 {
        #[expect(unused_mut)]
        let mut operand = false;
        match opcode {

            _ => ()
        }
        if operand {
            let byte = self.ram[self.pc as usize];
            self.pc += 1;
            return byte;
        } else {
            return 0;
        }
    }
}
