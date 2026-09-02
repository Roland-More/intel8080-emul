// This module contains the logic for all the instructions of the
// intel 8080 microprocessor, theres also helper functions for
use crate::Intel8080;
use crate::register_indices::B;
use crate::register_indices::C;
use crate::register_indices::D;
use crate::register_indices::E;
use crate::register_indices::H;
use crate::register_indices::L;
use crate::register_indices::M;
use crate::register_indices::A;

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
            // DCR B/C/D/E/H/L/A - DECREMENT
            // subtracts one from the given register, does not affect the carry flag
            // 1 byte
            // 5/10 cycles (10 if reg is M)
            // flags: S Z A P -
            _ if opcode & 0xC7 == 0x05 => {
                let reg_index = ((opcode >> 3) & 0x7) as usize;
                let reg = *self.reg(reg_index);

                let result = reg - 1;

                // set flags
                self.setflags_szp(result);
                self.ac = (reg & 0xF) + (!1_u8 & 0xF) + 1 > 0xF;

                if reg_index == M { return 10 }
                return 5
            }
            // DAD B/D/H/SP - DOUBLE REGISTER ADD
            // adds a given register pair to the H and L registers (performs a 16-bit
            // addition)
            // bits 4 and 5 determine the register pair:
            // 0 -> BC
            // 1 -> DE
            // 2 -> HL
            // 3 -> SP (stack pointer, technically not a register pair)
            // 1 byte
            // 10 cycles
            // flags: - - - - C
            _ if opcode & 0xCF == 0x09 => {
                let mut hl_pair = ( *self.reg(H) as u16) << 8 | *self.reg(L) as u16;
                let rp = (opcode >> 4) & 0x3;
                let operand = match rp {
                    0 => ( *self.reg(B) as u16) << 8 | *self.reg(C) as u16,
                    1 => ( *self.reg(D) as u16) << 8 | *self.reg(E) as u16,
                    2 => ( *self.reg(H) as u16) << 8 | *self.reg(L) as u16,
                    3 => self.stack_ptr,
                    _ => u16::MAX // not even possible to reach this
                };

                // sets the flag here
                (hl_pair, self.c) = hl_pair.overflowing_add(operand);
                *self.reg(H) = (hl_pair >> 8) as u8;
                *self.reg(L) = hl_pair as u8;

                return 10
            }
            // DAA - DECIMAL ADJUST ACCUMULATOR
            // adjusts the eight-bit value in the accumulator to form two four-bit binary
            // coded decimal digits. It is used when adding decimal numbers. It is the
            // only instruction that uses the auxilliary carry flag. In multi-byte
            // arithmetic operations, the DAA instruction typically is coded immediately
            // after the arithmetic instruction so that the auxiliary carry flag is not
            // altered unintentionally.
            // DAA operates as follows:
            // 1.
            // If the least significant four bits of the accumulator have a value greater
            // than nine, or if the auxiliary carry flag is ON, DAA adds six to the
            // accumulator.
            // 2.
            // If the most significant four bits of the accumulator have a value greater
            // than nine, or if the carry flag is ON, DAA adds six to the most significant
            // four bits of the accumulator.
            // The instruction can only set the carry flag to 1
            // 1 byte
            // 4 cycles
            // flags: S Z A P C
            0x27 => {
                let mut a = *self.reg(A);

                if a & 0xF > 9 || self.ac {
                    if (a & 0xF) + 6 > 0xF {
                        self.ac = true;
                    } else {
                        self.ac = false;
                    }
                    let carry_out;
                    (a, carry_out) = a.overflowing_add(6);
                    if carry_out { self.c = carry_out }
                }

                if (a >> 4) & 0xF > 9 || self.c {
                    let carry_out;
                    (a, carry_out) = a.overflowing_add(6 << 4);
                    if carry_out { self.c = carry_out }
                }

                *self.reg(A) = a;
                // set flags
                self.setflags_szp(a);

                return 4
            }
            // DCX B/D/H/SP - DECREMENT REGISTER PAIR
            // subtracts one from a given register pair
            // bits 4 and 5 determine the register pair:
            // 0 -> BC
            // 1 -> DE
            // 2 -> HL
            // 3 -> SP (stack pointer, technically not a register pair)
            // 1 byte
            // 5 cycles
            // flags: - - - - -
            _ if opcode & 0xCF == 0x0B => {
                let rp = (opcode >> 4) & 0x3;
                let mut operand = match rp {
                    0 => ( *self.reg(B) as u16) << 8 | *self.reg(C) as u16,
                    1 => ( *self.reg(D) as u16) << 8 | *self.reg(E) as u16,
                    2 => ( *self.reg(H) as u16) << 8 | *self.reg(L) as u16,
                    3 => self.stack_ptr,
                    _ => u16::MAX // not even possible to reach this
                };

                operand = operand.wrapping_sub(1);
                let high_byte = (operand >> 8) as u8;
                let low_byte = operand as u8;

                match rp {
                    0 => { *self.reg(B) = high_byte;
                           *self.reg(C) = low_byte; }
                    1 => { *self.reg(D) = high_byte;
                           *self.reg(E) = low_byte; }
                    2 => { *self.reg(H) = high_byte;
                           *self.reg(L) = low_byte; }
                    3 => { self.stack_ptr = operand }
                    _ => () // not even possible to reach this
                };

                return 5
            }
            // CMA - COMPLEMENT ACCUMULATOR
            // flips every bit of the accumulator
            // 1 byte
            // 4 cycles
            // flags: - - - - -
            0x2F => {
                *self.reg(A) = !*self.reg(A);

                return 4
            }
            // CMC - COMPLEMENT CARRY
            // flips the carry flag bit
            // 1 byte
            // 4 cycles
            // flags: - - - - C
            0x3F => {
                self.c = !self.c;

                return 4
            }
            // ADD B/C/D/E/H/L/M/A - ADD
            // adds the contents of a given register (defined by the lower 3 bits)
            // to the contents of the accumulator (without the carry bit)
            // 1 byte
            // 4/7 cycles (7 if reg is M)
            // flags: S Z A P C
            0x80..=0x87 => {
                let a_before = *self.reg(A);
                let reg_index = (opcode & 0x07) as usize;
                let reg = *self.reg(reg_index);

                let (result, carry_out) = a_before.overflowing_add(reg);
                *self.reg(A) = result;
                // set flags
                self.setflags_szpc(result, carry_out);
                self.ac = (a_before & 0x0F) + (reg & 0x0F) > 0x0F;

                if reg_index == M { return 7 }
                return 4
            }
            // ADC B/C/D/E/H/L/M/A - ADD WITH CARRY
            // adds the contents of a given register (defined by the lower 3 bits)
            // and the carry bit to the contents of the accumulator
            // 1 byte
            // 4/7 cycles (7 if reg is M)
            // flags: S Z A P C
            0x88..=0x8F => {
                let a_before = *self.reg(A);
                let reg_index = (opcode & 0x07) as usize;
                let reg = *self.reg(reg_index);
                let carry_in = self.c;

                let (result, carry_out) = a_before.carrying_add(reg, carry_in);
                *self.reg(A) = result;
                // set flags
                self.setflags_szpc(result, carry_out);
                self.ac = (a_before & 0x0F) + (reg & 0x0F) + (carry_in as u8) > 0x0F;

                if reg_index == M { return 7 }
                return 4
            }
            // ANA B/C/D/E/H/L/M/A - LOGICAL AND WITH ACCUMULATOR
            // performs a logical AND on the contents of a given register
            // (defined by the lower 3 bits) with the contents of the accumulator
            // 1 byte
            // 4/7 cycles (7 if reg is M)
            // flags: S Z A P C
            0xA0..=0xA7 => {
                let a_before = *self.reg(A);
                let reg_index = (opcode & 0x07) as usize;
                let reg = *self.reg(reg_index);

                let result = a_before & reg;
                *self.reg(A) = result;
                // set flags
                self.setflags_szpc(result, false);
                self.ac = ((a_before | reg) & 0x08) != 0;

                if reg_index == M { return 7 }
                return 4
            }
            // CMP B/C/D/E/H/L/M/A - COMPARE WITH ACCUMULATOR
            // compares the specified byte with the contents of the accumulator ,and
            // indicates the result by setting the carry and zero flags. The values being
            // compared remain unchanged. The zero flag indicates equality. No carry
            // indicates that the accumulator is greater than the specified byte; a carry
            // indicates that the accumulator is less than the byte. However, the meaning
            // of the carry flag is reversed when the values have different signs or one
            // of the values is complemented.
            // 1 byte
            // 4/7 cycles (7 if reg is M)
            // flags: S Z A P C
            0xB8..=0xBF => {
                // Comparisons are performed by subtracting the specified byte from the
                // contents of the accumulator, which is why the zero and carry flags
                // indicate the result. This subtraction uses the processors internal
                // registers so that source data is preserved. Because subtraction uses
                // two's complement addition, the CMP instruction recomplements the carry
                // flag generated by the subtraction. Rust's overflowing_sub does the same
                let a = *self.reg(A);
                let reg_index = (opcode & 0x07) as usize;
                let reg = *self.reg(reg_index);

                // overflowing_sub calculates the exact 8080 Carry state
                let (result, carry_out) = a.overflowing_sub(reg);
                // set flags
                self.setflags_szpc(result, carry_out);
                self.ac = (a & 0x0F) + (!reg & 0x0F) + 1 > 0x0F;

                if reg_index == M { return 7 }
                return 4
            }
            // CNZ a16 - CALL IF NOT ZERO
            // Similiar to CALL a16
            // if the zero flag is reset (0):
            // pushes the contents of the program counter (the address of the
            // next sequential instruction) onto the stack and then jumps to the
            // address specificd in the CNZ instruction.
            // Otherwise, skip the instruction.
            // 3 bytes
            // 17/11 cycles (11 if condition doesnt pass)
            // flags: - - - - -
            0xC4 => {
                if !self.z {
                    self.stack_ptr -= 2;
                    // high byte at sp+1, low byte at sp
                    self.ram[(self.stack_ptr + 1) as usize] = (self.pc >> 8) as u8;
                    self.ram[self.stack_ptr as usize] = self.pc as u8;

                    self.pc = ((byte3 as u16) << 8) | (byte2 as u16);

                    return 17
                }
                return 11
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
                self.ac = (a_before & 0x0F) + (byte2 & 0x0F) > 0x0F;

                return 7
            }
            // CZ a16 - CALL IF ZERO
            // Similiar to CALL a16
            // if the zero flag is set (1):
            // pushes the contents of the program counter (the address of the
            // next sequential instruction) onto the stack and then jumps to the
            // address specificd in the CZ instruction.
            // Otherwise, skip the instruction.
            // 3 bytes
            // 17/11 cycles (11 if condition doesnt pass)
            // flags: - - - - -
            0xCC => {
                if self.z {
                    self.stack_ptr -= 2;
                    // high byte at sp+1, low byte at sp
                    self.ram[(self.stack_ptr + 1) as usize] = (self.pc >> 8) as u8;
                    self.ram[self.stack_ptr as usize] = self.pc as u8;

                    self.pc = ((byte3 as u16) << 8) | (byte2 as u16);

                    return 17
                }
                return 11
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
                self.ac = (a_before & 0x0F) + (byte2 & 0x0F) + (carry_in as u8) > 0x0F;

                return 7
            }
            // CNC a16 - CALL IF NO CARRY
            // Similiar to CALL a16
            // if the carry flag is reset (0):
            // pushes the contents of the program counter (the address of the
            // next sequential instruction) onto the stack and then jumps to the
            // address specificd in the CNC instruction.
            // Otherwise, skip the instruction.
            // 3 bytes
            // 17/11 cycles (11 if condition doesnt pass)
            // flags: - - - - -
            0xD4 => {
                if !self.c {
                    self.stack_ptr -= 2;
                    // high byte at sp+1, low byte at sp
                    self.ram[(self.stack_ptr + 1) as usize] = (self.pc >> 8) as u8;
                    self.ram[self.stack_ptr as usize] = self.pc as u8;

                    self.pc = ((byte3 as u16) << 8) | (byte2 as u16);

                    return 17
                }
                return 11
            }
            // CC a16 - CALL IF CARRY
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
            // CPO a16 - CALL IF PARITY ODD
            // Similiar to CALL a16
            // if the parity flag is reset (0):
            // pushes the contents of the program counter (the address of the
            // next sequential instruction) onto the stack and then jumps to the
            // address specificd in the CPO instruction.
            // Otherwise, skip the instruction.
            // 3 bytes
            // 17/11 cycles (11 if condition doesnt pass)
            // flags: - - - - -
            0xE4 => {
                if !self.p {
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
                self.ac = ((a_before | byte2) & 0x08) != 0;

                return 7
            }
            // CPE a16 - CALL IF PARITY EVEN
            // Similiar to CALL a16
            // if the parity flag is set (1):
            // pushes the contents of the program counter (the address of the
            // next sequential instruction) onto the stack and then jumps to the
            // address specificd in the CPE instruction.
            // Otherwise, skip the instruction.
            // 3 bytes
            // 17/11 cycles (11 if condition doesnt pass)
            // flags: - - - - -
            0xEC => {
                if self.p {
                    self.stack_ptr -= 2;
                    // high byte at sp+1, low byte at sp
                    self.ram[(self.stack_ptr + 1) as usize] = (self.pc >> 8) as u8;
                    self.ram[self.stack_ptr as usize] = self.pc as u8;

                    self.pc = ((byte3 as u16) << 8) | (byte2 as u16);

                    return 17
                }
                return 11
            }
            // CP a16 - CALL IF POSITIVE
            // Similiar to CALL a16
            // if the sign flag is reset (0):
            // pushes the contents of the program counter (the address of the
            // next sequential instruction) onto the stack and then jumps to the
            // address specificd in the CP instruction.
            // Otherwise, skip the instruction.
            // 3 bytes
            // 17/11 cycles (11 if condition doesnt pass)
            // flags: - - - - -
            0xF4 => {
                if !self.s {
                    self.stack_ptr -= 2;
                    // high byte at sp+1, low byte at sp
                    self.ram[(self.stack_ptr + 1) as usize] = (self.pc >> 8) as u8;
                    self.ram[self.stack_ptr as usize] = self.pc as u8;

                    self.pc = ((byte3 as u16) << 8) | (byte2 as u16);

                    return 17
                }
                return 11
            }
            // CM a16 - CALL IF MINUS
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
            // CPI d8 - COMPARE IMMEDIATE
            // Similiar to the CMP instruction
            // compares the specified byte with the contents of the accumulator, and
            // indicates the result by setting the carry and zero flags. The values being
            // compared remain unchanged. The zero flag indicates equality. No carry
            // indicates that the accumulator is greater than the specified byte; a carry
            // indicates that the accumulator is less than the byte. However, the meaning
            // of the carry flag is reversed when the values have different signs or one
            // of the values is complemented.
            // 2 bytes
            // 7 cycles
            // flags: S Z A P C
            0xFE => {
                // Comparisons are performed by subtracting the specified byte from the
                // contents of the accumulator, which is why the zero and carry flags
                // indicate the result. This subtraction uses the processors internal
                // registers so that source data is preserved. Because subtraction uses
                // two's complement addition, the CPI instruction recomplements the carry
                // flag generated by the subtraction. Rust's overflowing_sub does the same
                let a = *self.reg(A);
                // overflowing_sub calculates the exact 8080 Carry state
                let (result, carry_out) = a.overflowing_sub(byte2);
                // set flags
                self.setflags_szpc(result, carry_out);
                self.ac = (a & 0x0F) + (!byte2 & 0x0F) + 1 > 0x0F;

                return 7
            }

            _ => -1
        }
    }
    // Checks if the opcode has an operand
    // if yes then it retrieves it
    // if not it returns a 0
    fn get_byte2(&mut self, opcode: u8) -> u8 {
        let operand = match opcode {
            0xC4 => true,
            0xC6 => true,
            0xCC => true,
            0xCD => true,
            0xCE => true,
            0xD4 => true,
            0xDC => true,
            0xE4 => true,
            0xE6 => true,
            0xEC => true,
            0xF4 => true,
            0xFC => true,
            0xFE => true,

            _ => false
        };
        if operand {
            let byte = self.ram[self.pc as usize];
            self.pc += 1;
            return byte;
        }

        0
    }
    // Checks if the opcode has a second operand
    // if yes then it retrieves it
    // if not it returns a 0
    fn get_byte3(&mut self, opcode: u8) -> u8 {
        let operand = match opcode {
            0xC4 => true,
            0xCC => true,
            0xCD => true,
            0xD4 => true,
            0xDC => true,
            0xE4 => true,
            0xEC => true,
            0xF4 => true,
            0xFC => true,

            _ => false
        };
        if operand {
            let byte = self.ram[self.pc as usize];
            self.pc += 1;
            return byte;
        }

        0
    }
}
