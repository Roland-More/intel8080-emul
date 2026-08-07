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
        // move the program counter to the next instruction
        self.pc += 1;
        // decoding / checking for byte operands
        let byte2 = self.get_byte2(opcode);
        let byte3 = self.get_byte3(opcode);
        // --- instruction execution ----
        match opcode {
            // CMA - COMPLEMENT ACCUMULATOR
            // flips every bit of the accumulator
            // 1 byte
            // 4 cycles
            // flags: - - - - -
            0x2F => {
                *self.reg(A) = !*self.reg(A);

                return 4
            }
            // ADD B/C/D/E/H/L/M/A - ADD
            // adds the contents of a given register (defined by the lower 3 bits)
            // to the contents of the accumulator (without the carry bit)
            // 1 byte
            // 4/7 cycles (7 if reg is M)
            // flags: S Z A P C
            0x80..= 0x87 => {
                let a_before = *self.reg(A);
                let reg_index = (opcode & 0x07) as usize;
                let reg = *self.reg(reg_index);

                let (result, carry_out) = a_before.overflowing_add(reg);
                *self.reg(A) = result;
                // set flags
                self.setflags_szpc(result, carry_out);
                self.a = (a_before & 0x0F) + (reg & 0x0F) > 0x0F;

                if reg_index == 6 { return 7 }
                return 4
            }
            // ADC B/C/D/E/H/L/M/A - ADD WITH CARRY
            // adds the contents of a given register (defined by the lower 3 bits)
            // and the carry bit to the contents of the accumulator
            // 1 byte
            // 4/7 cycles (7 if reg is M)
            // flags: S Z A P C
            0x88..= 0x8F => {
                let a_before = *self.reg(A);
                let reg_index = (opcode & 0x07) as usize;
                let reg = *self.reg(reg_index);
                let carry_in = self.c;

                let (result, carry_out) = a_before.carrying_add(reg, carry_in);
                *self.reg(A) = result;
                // set flags
                self.setflags_szpc(result, carry_out);
                self.a = (a_before & 0x0F) + (reg & 0x0F) + (carry_in as u8) > 0x0F;

                if reg_index == 6 { return 7 }
                return 4
            }
            // ANA B/C/D/E/H/L/M/A - LOGICAL AND WITH ACCUMULATOR
            // performs a logical AND on the contents of a given register
            // (defined by the lower 3 bits) with the contents of the accumulator
            // 1 byte
            // 4/7 cycles (7 if reg is M)
            // flags: S Z A P C
            0xA0..= 0xA7 => {
                let a_before = *self.reg(A);
                let reg_index = (opcode & 0x07) as usize;
                let reg = *self.reg(reg_index);

                let result = a_before & reg;
                *self.reg(A) = result;
                // set flags
                self.setflags_szpc(result, false);
                self.a = ((a_before | reg) & 0x08) != 0;

                if reg_index == 6 { return 7 }
                return 4
            }
            // ADI d8 - ADD IMMEDIATE
            // adds the contents of the second instruction byte
            // to the contents of the accumulator (without the carry bit)
            // 2 bytes
            // 7 cycles
            // flags: S Z A P C
            0xC6 => {
                let a_before = *self.reg(A);

                let (result, carry_out) = a_before.overflowing_add(byte2);
                *self.reg(A) = result;
                // set flags
                self.setflags_szpc(result, carry_out);
                self.a = (a_before & 0x0F) + (byte2 & 0x0F) > 0x0F;

                return 7
            }
            // CALL a16
            // pushes the contents of the program counter (the address of the
            // next sequential instruction) onto the stack and then jumps to the
            // address specificd in the CALL instruction.
            // 3 bytes
            // 17 cycles
            // flags: - - - - -
            0xCD => {
                self.stack_ptr -= 2;
                // high byte at sp+1, low byte at sp
                self.ram[(self.stack_ptr + 1) as usize] = (self.pc >> 8) as u8;
                self.ram[self.stack_ptr as usize] = self.pc as u8;

                self.pc = ((byte3 as u16) << 8) | (byte2 as u16);

                return 17
            }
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
            // CC a16
            // Similiar to CALL a16
            // if the carry flag is set (1):
            // pushes the contents of the program counter (the address of the
            // next sequential instruction) onto the stack and then jumps to the
            // address specificd in the CC instruction.
            // Otherwise, skip the instruction.
            // 3 bytes
            // 17/11 cycles (11 if condition doesnt pass)
            // flags: - - - - -
            0xDC => {
                if self.c {
                    self.stack_ptr -= 2;
                    // high byte at sp+1, low byte at sp
                    self.ram[(self.stack_ptr + 1) as usize] = (self.pc >> 8) as u8;
                    self.ram[self.stack_ptr as usize] = self.pc as u8;

                    self.pc = ((byte3 as u16) << 8) | (byte2 as u16);

                    return 17
                }
                return 11
            }
            // ANI d8 - AND IMMEDIATE WITH ACCUMULATOR
            // performs a logical AND on the contents of the second
            // instruction byte with the contents of the accumulator
            // 2 bytes
            // 7 cycles
            // flags: S Z A P C
            0xE6 => {
                let a_before = *self.reg(A);

                let result = a_before & byte2;
                *self.reg(A) = result;
                // set flags
                self.setflags_szpc(result, false);
                self.a = ((a_before | byte2) & 0x08) != 0;

                return 7
            }
            // CM a16
            // Similiar to CALL a16
            // if the sign flag is set (1):
            // pushes the contents of the program counter (the address of the
            // next sequential instruction) onto the stack and then jumps to the
            // address specificd in the CM instruction.
            // Otherwise, skip the instruction.
            // 3 bytes
            // 17/11 cycles (11 if condition doesnt pass)
            // flags: - - - - -
            0xFC => {
                if self.s {
                    self.stack_ptr -= 2;
                    // high byte at sp+1, low byte at sp
                    self.ram[(self.stack_ptr + 1) as usize] = (self.pc >> 8) as u8;
                    self.ram[self.stack_ptr as usize] = self.pc as u8;

                    self.pc = ((byte3 as u16) << 8) | (byte2 as u16);

                    return 17
                }
                return 11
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
            0xC6 => { operand = true }
            0xCD => { operand = true }
            0xCE => { operand = true }
            0xE6 => { operand = true }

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
        let mut operand = false;
        match opcode {
            0xCD => { operand = true }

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
