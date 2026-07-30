use crate::Intel8080;

impl Intel8080 {
    // Processes a single instruction
    pub fn exec_next(&mut self) {
        // fetch instruction
        let opcode = self.ram[self.pc as usize];
        self.pc += 1;
        // decoding / checking for operands
        #[expect(unused_variables)]
        let byte2 = self.get_byte2(opcode);
        #[expect(unused_variables)]
        let byte3 = self.get_byte3(opcode);
        // --- instruction execution ----
        match opcode {
            // ACI db8 - ADD IMMEDIATE WITH CARRY
            // adds the contents of the second instruction byte
            // and the carry bit to the contents of the accumulator
            0xCE => {

            }

            _ => ()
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
