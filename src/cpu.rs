use crate::{
    bus::{Bus, REG_IE, REG_IF},
    interrupts::{
        JOYPAD_INTERRUPT_BIT, JOYPAD_INTERRUPT_VEC, SERIAL_INTERRUPT_BIT, SERIAL_INTERRUPT_VEC, STAT_INTERRUPT_BIT, STAT_INTERRUPT_VEC, TIMER_INTERRUPT_BIT, TIMER_INTERRUPT_VEC, VBLANK_INTERRUPT_BIT,
        VBLANK_INTERRUPT_VEC,
    },
};

pub enum CpuState {
    Running,
    Halted,
}

pub struct Cpu {
    pub a: u8,
    pub f: u8,
    pub b: u8,
    pub c: u8,
    pub d: u8,
    pub e: u8,
    pub h: u8,
    pub l: u8,
    pub sp: u16,
    pub pc: u16,
    pub ime: bool,
    pub state: CpuState,
    cycles: u8,
}

const FLAG_Z: u8 = 0x80;
const FLAG_N: u8 = 0x40;
const FLAG_H: u8 = 0x20;
const FLAG_C: u8 = 0x10;

#[derive(Debug, Clone, Copy)]
pub enum Reg8 {
    A,
    B,
    C,
    D,
    E,
    H,
    L,
}

#[derive(Debug, Clone, Copy)]
pub enum Reg16 {
    AF,
    BC,
    DE,
    HL,
    SP,
}

#[derive(Debug, Clone, Copy)]
pub enum Cond {
    NZ,
    Z,
    NC,
    C,
}

#[derive(Debug, Clone, Copy)]
pub enum Op8 {
    Reg(Reg8),
    Imm(u8),
    AddrR(Reg16),
    AddrImm(u16),
    AddrHLInc,
    AddrHLDec,
    HighAddrR(Reg8),
    HighAddrImm(u8),
}

#[derive(Debug, Clone, Copy)]
pub enum Op16 {
    Reg(Reg16),
    Imm(u16),
    Addr(u16),
    SPOff(i8),
}

#[derive(Debug, Clone, Copy)]
pub enum OpA {
    Reg(Reg8),
    AddrHL,
    Imm(u8),
}

#[derive(Debug, Clone, Copy)]
pub enum OpB {
    Reg(Reg8),
    AddrHL,
}

#[derive(Debug, Clone, Copy)]
pub enum Instr {
    Nop { cycles: u8 },
    Stop { cycles: u8 },
    Halt { cycles: u8 },
    DI { cycles: u8 },
    EI { cycles: u8 },
    JR { offset: i8, cycles: u8 },
    JRIf { cond: Cond, offset: i8, cycles: u8, cycles_not_taken: u8 },
    JP { addr: u16, cycles: u8 },
    JPIf { cond: Cond, addr: u16, cycles: u8, cycles_not_taken: u8 },
    JpHl { cycles: u8 },
    Call { addr: u16, cycles: u8 },
    CallIf { cond: Cond, addr: u16, cycles: u8, cycles_not_taken: u8 },
    Ret { cycles: u8 },
    RetIf { cond: Cond, cycles: u8, cycles_not_taken: u8 },
    RetI { cycles: u8 },
    Rst { vec: u8, cycles: u8 },
    LD8 { dst: Op8, src: Op8, cycles: u8 },
    LD16 { dst: Op16, src: Op16, cycles: u8 },
    Push { reg: Reg16, cycles: u8 },
    Pop { reg: Reg16, cycles: u8 },
    Inc { dst: OpA, cycles: u8 },
    Dec { dst: OpA, cycles: u8 },
    Daa { cycles: u8 },
    Scf { cycles: u8 },
    Cpl { cycles: u8 },
    Ccf { cycles: u8 },
    Add { dst: Reg8, src: OpA, cycles: u8 },
    Adc { dst: Reg8, src: OpA, cycles: u8 },
    Sub { dst: Reg8, src: OpA, cycles: u8 },
    Sbc { dst: Reg8, src: OpA, cycles: u8 },
    And { dst: Reg8, src: OpA, cycles: u8 },
    Xor { dst: Reg8, src: OpA, cycles: u8 },
    OR { dst: Reg8, src: OpA, cycles: u8 },
    CP { dst: Reg8, src: OpA, cycles: u8 },
    Inc16 { dst: Reg16, cycles: u8 },
    Dec16 { dst: Reg16, cycles: u8 },
    Add16 { dst: Reg16, src: Reg16, cycles: u8 },
    AddSP { imm: i8, cycles: u8 },
    Rlca { cycles: u8 },
    Rla { cycles: u8 },
    Rrca { cycles: u8 },
    Rra { cycles: u8 },
    Rlc { dst: OpB, cycles: u8 },
    Rrc { dst: OpB, cycles: u8 },
    Rl { dst: OpB, cycles: u8 },
    Rr { dst: OpB, cycles: u8 },
    Sla { dst: OpB, cycles: u8 },
    Sra { dst: OpB, cycles: u8 },
    Swap { dst: OpB, cycles: u8 },
    Srl { dst: OpB, cycles: u8 },
    Bit { bit: u8, dst: OpB, cycles: u8 },
    Res { bit: u8, dst: OpB, cycles: u8 },
    Set { bit: u8, dst: OpB, cycles: u8 },
}

impl Cpu {
    pub fn new() -> Self {
        Self {
            a: 0,
            f: 0,
            b: 0,
            c: 0,
            d: 0,
            e: 0,
            h: 0,
            l: 0,
            sp: 0,
            pc: 0,
            ime: false,
            state: CpuState::Running,
            cycles: 0,
        }
    }

    pub fn init_dmg(&mut self, _bus: &mut Bus) {
        self.a = 0x01;
        self.f = 0xB0;
        self.b = 0x00;
        self.c = 0x13;
        self.d = 0x00;
        self.e = 0xD8;
        self.h = 0x01;
        self.l = 0x4D;
        self.sp = 0xFFFE;
        self.pc = 0x0100;
        self.ime = false;
        self.state = CpuState::Running;
        self.cycles = 0;
    }

    pub fn init_cgb(&mut self, _bus: &mut Bus) {
        self.a = 0x01;
        self.f = 0xB0;
        self.b = 0x00;
        self.c = 0x13;
        self.d = 0x00;
        self.e = 0xD8;
        self.h = 0x01;
        self.l = 0x4D;
        self.sp = 0xFFFE;
        self.pc = 0x0100;
        self.ime = false;
        self.state = CpuState::Running;
        self.cycles = 0;
    }

    fn cycle_tick(&mut self, bus: &mut Bus) {
        self.cycles += 4;
        bus.step(4);
    }

    pub fn step(&mut self, bus: &mut Bus) -> u8 {
        self.cycles = 0;
        let real_cycles;

        let mut cur_instr = Instr::Nop { cycles: 0 };
        match self.state {
            CpuState::Running => {
                let interrupt_cycles = self.handle_interrupts(bus);
                if interrupt_cycles > 0 {
                    real_cycles = interrupt_cycles;
                } else {
                    let instr = self.decode(bus);
                    cur_instr = instr;
                    real_cycles = self.execute(instr, bus);
                }
            }

            CpuState::Halted => {
                if self.halt_should_wake(bus) {
                    self.state = CpuState::Running;
                    self.cycles = 1;
                    real_cycles = 1;
                    bus.step(1);
                } else {
                    let interrupt_cycles = self.handle_interrupts(bus);
                    if interrupt_cycles > 0 {
                        self.state = CpuState::Running;
                        real_cycles = interrupt_cycles;
                    } else {
                        self.cycles = 1;
                        real_cycles = 1;
                        bus.step(1);
                    }
                }
            }
        };

        if real_cycles != self.cycles {
            println!("{:?}\nCycle Mismatch. Got {}, Expected {}", cur_instr, self.cycles, real_cycles);
        }

        self.cycles
    }

    fn halt_should_wake(&self, bus: &mut Bus) -> bool {
        let ie = bus.read8(REG_IE).unwrap();
        let iflag = bus.read8(REG_IF).unwrap();
        let pending = ie & iflag;
        !self.ime && pending != 0
    }

    fn fetch8(&mut self, bus: &mut Bus) -> u8 {
        let pc = self.pc;
        self.pc = self.pc.wrapping_add(1);
        let value = bus.read8(pc).unwrap();
        self.cycle_tick(bus);
        value
    }

    fn fetch8_no_tick(&mut self, bus: &mut Bus) -> u8 {
        let pc = self.pc;
        self.pc = self.pc.wrapping_add(1);
        bus.read8(pc).unwrap()
    }

    fn fetch16(&mut self, bus: &mut Bus) -> u16 {
        let lo = self.fetch8(bus) as u16;
        let hi = self.fetch8(bus) as u16;
        (hi << 8) | lo
    }

    fn decode(&mut self, bus: &mut Bus) -> Instr {
        let opcode = self.fetch8(bus);

        match opcode {
            // Misc / Control
            0x00 => Instr::Nop { cycles: 4 },
            0x10 => {
                let _ = self.fetch8_no_tick(bus);
                Instr::Stop { cycles: 4 }
            }
            0x76 => Instr::Halt { cycles: 4 },
            0xF3 => Instr::DI { cycles: 4 },
            0xFB => Instr::EI { cycles: 4 },

            // Jumps / Calls
            0x20 => Instr::JRIf {
                cond: Cond::NZ,
                offset: self.fetch8(bus) as i8,
                cycles: 12,
                cycles_not_taken: 8,
            },
            0x30 => Instr::JRIf {
                cond: Cond::NC,
                offset: self.fetch8(bus) as i8,
                cycles: 12,
                cycles_not_taken: 8,
            },
            0x18 => Instr::JR {
                offset: self.fetch8(bus) as i8,
                cycles: 12,
            },
            0x28 => Instr::JRIf {
                cond: Cond::Z,
                offset: self.fetch8(bus) as i8,
                cycles: 12,
                cycles_not_taken: 8,
            },
            0x38 => Instr::JRIf {
                cond: Cond::C,
                offset: self.fetch8(bus) as i8,
                cycles: 12,
                cycles_not_taken: 8,
            },
            0xC0 => Instr::RetIf {
                cond: Cond::NZ,
                cycles: 20,
                cycles_not_taken: 8,
            },
            0xD0 => Instr::RetIf {
                cond: Cond::NC,
                cycles: 20,
                cycles_not_taken: 8,
            },
            0xC2 => Instr::JPIf {
                cond: Cond::NZ,
                addr: self.fetch16(bus),
                cycles: 16,
                cycles_not_taken: 12,
            },
            0xD2 => Instr::JPIf {
                cond: Cond::NC,
                addr: self.fetch16(bus),
                cycles: 16,
                cycles_not_taken: 12,
            },
            0xC3 => Instr::JP { addr: self.fetch16(bus), cycles: 16 },
            0xC4 => Instr::CallIf {
                cond: Cond::NZ,
                addr: self.fetch16(bus),
                cycles: 24,
                cycles_not_taken: 12,
            },
            0xD4 => Instr::CallIf {
                cond: Cond::NC,
                addr: self.fetch16(bus),
                cycles: 24,
                cycles_not_taken: 12,
            },
            0xC7 => Instr::Rst { vec: 0x00, cycles: 16 },
            0xD7 => Instr::Rst { vec: 0x10, cycles: 16 },
            0xE7 => Instr::Rst { vec: 0x20, cycles: 16 },
            0xF7 => Instr::Rst { vec: 0x30, cycles: 16 },
            0xC8 => Instr::RetIf {
                cond: Cond::Z,
                cycles: 20,
                cycles_not_taken: 8,
            },
            0xD8 => Instr::RetIf {
                cond: Cond::C,
                cycles: 20,
                cycles_not_taken: 8,
            },
            0xC9 => Instr::Ret { cycles: 16 },
            0xD9 => Instr::RetI { cycles: 16 },
            0xE9 => Instr::JpHl { cycles: 4 },
            0xCA => Instr::JPIf {
                cond: Cond::Z,
                addr: self.fetch16(bus),
                cycles: 16,
                cycles_not_taken: 12,
            },
            0xDA => Instr::JPIf {
                cond: Cond::C,
                addr: self.fetch16(bus),
                cycles: 16,
                cycles_not_taken: 12,
            },
            0xCC => Instr::CallIf {
                cond: Cond::Z,
                addr: self.fetch16(bus),
                cycles: 24,
                cycles_not_taken: 12,
            },
            0xDC => Instr::CallIf {
                cond: Cond::C,
                addr: self.fetch16(bus),
                cycles: 24,
                cycles_not_taken: 12,
            },
            0xCD => Instr::Call { addr: self.fetch16(bus), cycles: 24 },
            0xCF => Instr::Rst { vec: 0x08, cycles: 16 },
            0xDF => Instr::Rst { vec: 0x18, cycles: 16 },
            0xEF => Instr::Rst { vec: 0x28, cycles: 16 },
            0xFF => Instr::Rst { vec: 0x38, cycles: 16 },

            // 8-bit Load
            0x02 => Instr::LD8 {
                dst: Op8::AddrR(Reg16::BC),
                src: Op8::Reg(Reg8::A),
                cycles: 8,
            },
            0x12 => Instr::LD8 {
                dst: Op8::AddrR(Reg16::DE),
                src: Op8::Reg(Reg8::A),
                cycles: 8,
            },
            0x22 => Instr::LD8 {
                dst: Op8::AddrHLInc,
                src: Op8::Reg(Reg8::A),
                cycles: 8,
            },
            0x32 => Instr::LD8 {
                dst: Op8::AddrHLDec,
                src: Op8::Reg(Reg8::A),
                cycles: 8,
            },
            0x06 => Instr::LD8 {
                dst: Op8::Reg(Reg8::B),
                src: Op8::Imm(self.fetch8(bus)),
                cycles: 8,
            },
            0x16 => Instr::LD8 {
                dst: Op8::Reg(Reg8::D),
                src: Op8::Imm(self.fetch8(bus)),
                cycles: 8,
            },
            0x26 => Instr::LD8 {
                dst: Op8::Reg(Reg8::H),
                src: Op8::Imm(self.fetch8(bus)),
                cycles: 8,
            },
            0x36 => Instr::LD8 {
                dst: Op8::AddrR(Reg16::HL),
                src: Op8::Imm(self.fetch8(bus)),
                cycles: 12,
            },
            0x0A => Instr::LD8 {
                dst: Op8::Reg(Reg8::A),
                src: Op8::AddrR(Reg16::BC),
                cycles: 8,
            },
            0x1A => Instr::LD8 {
                dst: Op8::Reg(Reg8::A),
                src: Op8::AddrR(Reg16::DE),
                cycles: 8,
            },
            0x2A => Instr::LD8 {
                dst: Op8::Reg(Reg8::A),
                src: Op8::AddrHLInc,
                cycles: 8,
            },
            0x3A => Instr::LD8 {
                dst: Op8::Reg(Reg8::A),
                src: Op8::AddrHLDec,
                cycles: 8,
            },
            0x0E => Instr::LD8 {
                dst: Op8::Reg(Reg8::C),
                src: Op8::Imm(self.fetch8(bus)),
                cycles: 8,
            },
            0x1E => Instr::LD8 {
                dst: Op8::Reg(Reg8::E),
                src: Op8::Imm(self.fetch8(bus)),
                cycles: 8,
            },
            0x2E => Instr::LD8 {
                dst: Op8::Reg(Reg8::L),
                src: Op8::Imm(self.fetch8(bus)),
                cycles: 8,
            },
            0x3E => Instr::LD8 {
                dst: Op8::Reg(Reg8::A),
                src: Op8::Imm(self.fetch8(bus)),
                cycles: 8,
            },
            0x40..=0x7F => {
                if opcode == 0x76 {
                    return Instr::Halt { cycles: 4 };
                };

                let dst = match opcode {
                    0x40..=0x47 => Op8::Reg(Reg8::B),
                    0x48..=0x4F => Op8::Reg(Reg8::C),
                    0x50..=0x57 => Op8::Reg(Reg8::D),
                    0x58..=0x5F => Op8::Reg(Reg8::E),
                    0x60..=0x67 => Op8::Reg(Reg8::H),
                    0x68..=0x6F => Op8::Reg(Reg8::L),
                    0x70..=0x77 => Op8::AddrR(Reg16::HL),
                    0x78..=0x7F => Op8::Reg(Reg8::A),
                    _ => unreachable!(),
                };
                let src = match opcode & 0x0F {
                    0x0 | 0x8 => Op8::Reg(Reg8::B),
                    0x1 | 0x9 => Op8::Reg(Reg8::C),
                    0x2 | 0xA => Op8::Reg(Reg8::D),
                    0x3 | 0xB => Op8::Reg(Reg8::E),
                    0x4 | 0xC => Op8::Reg(Reg8::H),
                    0x5 | 0xD => Op8::Reg(Reg8::L),
                    0x6 | 0xE => Op8::AddrR(Reg16::HL),
                    0x7 | 0xF => Op8::Reg(Reg8::A),
                    _ => unreachable!(),
                };
                let mut cycles = 4u8;
                match dst {
                    Op8::AddrR(Reg16::HL) => cycles = 8,
                    _ => {}
                };
                match src {
                    Op8::AddrR(Reg16::HL) => cycles = 8,
                    _ => {}
                };

                Instr::LD8 { dst, src, cycles }
            }
            0xE0 => Instr::LD8 {
                dst: Op8::HighAddrImm(self.fetch8(bus)),
                src: Op8::Reg(Reg8::A),
                cycles: 12,
            },
            0xF0 => Instr::LD8 {
                dst: Op8::Reg(Reg8::A),
                src: Op8::HighAddrImm(self.fetch8(bus)),
                cycles: 12,
            },
            0xE2 => Instr::LD8 {
                dst: Op8::HighAddrR(Reg8::C),
                src: Op8::Reg(Reg8::A),
                cycles: 8,
            },
            0xF2 => Instr::LD8 {
                dst: Op8::Reg(Reg8::A),
                src: Op8::HighAddrR(Reg8::C),
                cycles: 8,
            },
            0xEA => Instr::LD8 {
                dst: Op8::AddrImm(self.fetch16(bus)),
                src: Op8::Reg(Reg8::A),
                cycles: 16,
            },
            0xFA => Instr::LD8 {
                dst: Op8::Reg(Reg8::A),
                src: Op8::AddrImm(self.fetch16(bus)),
                cycles: 16,
            },

            // 16-bit Load
            0x01 => Instr::LD16 {
                dst: Op16::Reg(Reg16::BC),
                src: Op16::Imm(self.fetch16(bus)),
                cycles: 12,
            },
            0x11 => Instr::LD16 {
                dst: Op16::Reg(Reg16::DE),
                src: Op16::Imm(self.fetch16(bus)),
                cycles: 12,
            },
            0x21 => Instr::LD16 {
                dst: Op16::Reg(Reg16::HL),
                src: Op16::Imm(self.fetch16(bus)),
                cycles: 12,
            },
            0x31 => Instr::LD16 {
                dst: Op16::Reg(Reg16::SP),
                src: Op16::Imm(self.fetch16(bus)),
                cycles: 12,
            },
            0x08 => Instr::LD16 {
                dst: Op16::Addr(self.fetch16(bus)),
                src: Op16::Reg(Reg16::SP),
                cycles: 20,
            },
            0xF8 => Instr::LD16 {
                dst: Op16::Reg(Reg16::HL),
                src: Op16::SPOff(self.fetch8(bus) as i8),
                cycles: 12,
            },
            0xF9 => Instr::LD16 {
                dst: Op16::Reg(Reg16::SP),
                src: Op16::Reg(Reg16::HL),
                cycles: 8,
            },
            0xC1 | 0xD1 | 0xE1 | 0xF1 | 0xC5 | 0xD5 | 0xE5 | 0xF5 => {
                let reg = match opcode >> 4 {
                    0xC => Reg16::BC,
                    0xD => Reg16::DE,
                    0xE => Reg16::HL,
                    0xF => Reg16::AF,
                    _ => unreachable!(),
                };
                match opcode & 0x0F {
                    0x1 => Instr::Pop { reg, cycles: 12 },
                    0x5 => Instr::Push { reg, cycles: 16 },
                    _ => unreachable!(),
                }
            }

            // 8-bit Arithmetic / Logical
            0x04 | 0x05 | 0x14 | 0x15 | 0x24 | 0x25 | 0x34 | 0x35 => {
                let dst = match opcode >> 4 {
                    0x0 => OpA::Reg(Reg8::B),
                    0x1 => OpA::Reg(Reg8::D),
                    0x2 => OpA::Reg(Reg8::H),
                    0x3 => OpA::AddrHL,
                    _ => unreachable!(),
                };
                let cycles = match dst {
                    OpA::Reg(_) => 4,
                    OpA::AddrHL => 12,
                    _ => unreachable!(),
                };
                match opcode & 0x0F {
                    0x4 => Instr::Inc { dst, cycles },
                    0x5 => Instr::Dec { dst, cycles },
                    _ => unreachable!(),
                }
            }
            0x0C | 0x0D | 0x1C | 0x1D | 0x2C | 0x2D | 0x3C | 0x3D => {
                let dst = match opcode >> 4 {
                    0x0 => OpA::Reg(Reg8::C),
                    0x1 => OpA::Reg(Reg8::E),
                    0x2 => OpA::Reg(Reg8::L),
                    0x3 => OpA::Reg(Reg8::A),
                    _ => unreachable!(),
                };
                match opcode & 0x0F {
                    0xC => Instr::Inc { dst, cycles: 4 },
                    0xD => Instr::Dec { dst, cycles: 4 },
                    _ => unreachable!(),
                }
            }
            0x27 => Instr::Daa { cycles: 4 },
            0x37 => Instr::Scf { cycles: 4 },
            0x2F => Instr::Cpl { cycles: 4 },
            0x3F => Instr::Ccf { cycles: 4 },
            0x80..=0xBF => {
                let dst = Reg8::A;
                let src = match opcode & 0x0F {
                    0x0 | 0x8 => OpA::Reg(Reg8::B),
                    0x1 | 0x9 => OpA::Reg(Reg8::C),
                    0x2 | 0xA => OpA::Reg(Reg8::D),
                    0x3 | 0xB => OpA::Reg(Reg8::E),
                    0x4 | 0xC => OpA::Reg(Reg8::H),
                    0x5 | 0xD => OpA::Reg(Reg8::L),
                    0x6 | 0xE => OpA::AddrHL,
                    0x7 | 0xF => OpA::Reg(Reg8::A),
                    _ => unreachable!(),
                };
                let cycles = match src {
                    OpA::Reg(_) => 4,
                    OpA::AddrHL => 8,
                    _ => unreachable!(),
                };
                match opcode {
                    0x80..=0x87 => Instr::Add { dst, src, cycles },
                    0x88..=0x8F => Instr::Adc { dst, src, cycles },
                    0x90..=0x97 => Instr::Sub { dst, src, cycles },
                    0x98..=0x9F => Instr::Sbc { dst, src, cycles },
                    0xA0..=0xA7 => Instr::And { dst, src, cycles },
                    0xA8..=0xAF => Instr::Xor { dst, src, cycles },
                    0xB0..=0xB7 => Instr::OR { dst, src, cycles },
                    0xB8..=0xBF => Instr::CP { dst, src, cycles },
                    _ => unreachable!(),
                }
            }
            0xC6 | 0xD6 | 0xE6 | 0xF6 => {
                let dst = Reg8::A;
                let src = OpA::Imm(self.fetch8(bus));
                match opcode >> 4 {
                    0xC => Instr::Add { dst, src, cycles: 8 },
                    0xD => Instr::Sub { dst, src, cycles: 8 },
                    0xE => Instr::And { dst, src, cycles: 8 },
                    0xF => Instr::OR { dst, src, cycles: 8 },
                    _ => unreachable!(),
                }
            }
            0xCE | 0xDE | 0xEE | 0xFE => {
                let dst = Reg8::A;
                let src = OpA::Imm(self.fetch8(bus));
                match opcode >> 4 {
                    0xC => Instr::Adc { dst, src, cycles: 8 },
                    0xD => Instr::Sbc { dst, src, cycles: 8 },
                    0xE => Instr::Xor { dst, src, cycles: 8 },
                    0xF => Instr::CP { dst, src, cycles: 8 },
                    _ => unreachable!(),
                }
            }

            // 16-bit Arithmetic / Logical
            0x03 | 0x13 | 0x23 | 0x33 | 0x09 | 0x19 | 0x29 | 0x39 | 0x0B | 0x1B | 0x2B | 0x3B => {
                let reg = match opcode >> 4 {
                    0x0 => Reg16::BC,
                    0x1 => Reg16::DE,
                    0x2 => Reg16::HL,
                    0x3 => Reg16::SP,
                    _ => unreachable!(),
                };
                match opcode & 0x0F {
                    0x3 => Instr::Inc16 { dst: reg, cycles: 8 },
                    0x9 => Instr::Add16 { dst: Reg16::HL, src: reg, cycles: 8 },
                    0xB => Instr::Dec16 { dst: reg, cycles: 8 },
                    _ => unreachable!(),
                }
            }
            0xE8 => Instr::AddSP {
                imm: self.fetch8(bus) as i8,
                cycles: 16,
            },

            // 8-bit Bit Op
            0x07 => Instr::Rlca { cycles: 4 },
            0x0F => Instr::Rrca { cycles: 4 },
            0x17 => Instr::Rla { cycles: 4 },
            0x1F => Instr::Rra { cycles: 4 },

            // Prefixed Table
            0xCB => {
                let prefixed_opcode = self.fetch8(bus);
                let first = prefixed_opcode >> 4;
                let second = prefixed_opcode & 0x0F;
                let dst = match second {
                    0x0 | 0x8 => OpB::Reg(Reg8::B),
                    0x1 | 0x9 => OpB::Reg(Reg8::C),
                    0x2 | 0xA => OpB::Reg(Reg8::D),
                    0x3 | 0xB => OpB::Reg(Reg8::E),
                    0x4 | 0xC => OpB::Reg(Reg8::H),
                    0x5 | 0xD => OpB::Reg(Reg8::L),
                    0x6 | 0xE => OpB::AddrHL,
                    0x7 | 0xF => OpB::Reg(Reg8::A),
                    _ => unreachable!(),
                };
                let cycles = match dst {
                    OpB::Reg(_) => 8,
                    OpB::AddrHL => match first {
                        0x0..=0x3 => 16,
                        0x4..=0x7 => 12,
                        0x8..=0xF => 16,
                        _ => unreachable!(),
                    },
                };

                let bit = 2 * (first % 4) + second / 8;
                match prefixed_opcode {
                    0x00..=0x07 => Instr::Rlc { dst, cycles },
                    0x08..=0x0F => Instr::Rrc { dst, cycles },
                    0x10..=0x17 => Instr::Rl { dst, cycles },
                    0x18..=0x1F => Instr::Rr { dst, cycles },
                    0x20..=0x27 => Instr::Sla { dst, cycles },
                    0x28..=0x2F => Instr::Sra { dst, cycles },
                    0x30..=0x37 => Instr::Swap { dst, cycles },
                    0x38..=0x3F => Instr::Srl { dst, cycles },
                    0x40..=0x7F => Instr::Bit { bit, dst, cycles },
                    0x80..=0xBF => Instr::Res { bit, dst, cycles },
                    0xC0..=0xFF => Instr::Set { bit, dst, cycles },
                }
            }
            _ => {
                println!("Code: {:#02x}", opcode);
                panic!();
            }
        }
    }

    // ----- Register pairs helpers -----
    #[inline]
    fn af(&self) -> u16 {
        ((self.a as u16) << 8) | (self.f as u16 & 0xF0)
    }
    #[inline]
    fn set_af(&mut self, v: u16) {
        self.a = (v >> 8) as u8;
        self.f = (v as u8) & 0xF0;
    }

    #[inline]
    fn bc(&self) -> u16 {
        ((self.b as u16) << 8) | self.c as u16
    }
    #[inline]
    fn set_bc(&mut self, v: u16) {
        self.b = (v >> 8) as u8;
        self.c = v as u8;
    }

    #[inline]
    fn de(&self) -> u16 {
        ((self.d as u16) << 8) | self.e as u16
    }
    #[inline]
    fn set_de(&mut self, v: u16) {
        self.d = (v >> 8) as u8;
        self.e = v as u8;
    }

    #[inline]
    fn hl(&self) -> u16 {
        ((self.h as u16) << 8) | self.l as u16
    }
    #[inline]
    fn set_hl(&mut self, v: u16) {
        self.h = (v >> 8) as u8;
        self.l = v as u8;
    }

    // ----- Flag helpers -----
    #[inline]
    fn set_flag_z(&mut self, v: bool) {
        if v { self.f |= FLAG_Z } else { self.f &= !FLAG_Z }
    }
    #[inline]
    fn set_flag_n(&mut self, v: bool) {
        if v { self.f |= FLAG_N } else { self.f &= !FLAG_N }
    }
    #[inline]
    fn set_flag_h(&mut self, v: bool) {
        if v { self.f |= FLAG_H } else { self.f &= !FLAG_H }
    }
    #[inline]
    fn set_flag_c(&mut self, v: bool) {
        if v { self.f |= FLAG_C } else { self.f &= !FLAG_C }
    }

    #[inline]
    pub fn flag_z(&self) -> bool {
        self.f & FLAG_Z != 0
    }
    #[inline]
    pub fn flag_n(&self) -> bool {
        self.f & FLAG_N != 0
    }
    #[inline]
    pub fn flag_h(&self) -> bool {
        self.f & FLAG_H != 0
    }
    #[inline]
    pub fn flag_c(&self) -> bool {
        self.f & FLAG_C != 0
    }

    fn push16(&mut self, bus: &mut Bus, val: u16) {
        let hi = (val >> 8) as u8;
        let lo = (val & 0xFF) as u8;
        self.sp = self.sp.wrapping_sub(1);
        bus.write8(self.sp, hi).unwrap();
        self.cycle_tick(bus);
        self.sp = self.sp.wrapping_sub(1);
        bus.write8(self.sp, lo).unwrap();
        self.cycle_tick(bus);
    }

    fn pop16(&mut self, bus: &mut Bus) -> u16 {
        let lo = bus.read8(self.sp).unwrap() as u16;
        self.sp = self.sp.wrapping_add(1);
        self.cycle_tick(bus);
        let hi = bus.read8(self.sp).unwrap() as u16;
        self.sp = self.sp.wrapping_add(1);
        self.cycle_tick(bus);
        (hi << 8) | lo
    }

    fn eval_cond(&mut self, cond: Cond) -> bool {
        match cond {
            Cond::NZ => !self.flag_z(),
            Cond::Z => self.flag_z(),
            Cond::NC => !self.flag_c(),
            Cond::C => self.flag_c(),
        }
    }

    fn get_reg16(&mut self, reg: Reg16) -> u16 {
        match reg {
            Reg16::AF => self.af(),
            Reg16::BC => self.bc(),
            Reg16::DE => self.de(),
            Reg16::HL => self.hl(),
            Reg16::SP => self.sp,
        }
    }

    fn set_reg16(&mut self, reg: Reg16, val: u16) {
        match reg {
            Reg16::AF => self.set_af(val),
            Reg16::BC => self.set_bc(val),
            Reg16::DE => self.set_de(val),
            Reg16::HL => self.set_hl(val),
            Reg16::SP => self.sp = val,
        }
    }

    fn get_reg8(&mut self, reg: Reg8) -> u8 {
        match reg {
            Reg8::A => self.a,
            Reg8::B => self.b,
            Reg8::C => self.c,
            Reg8::D => self.d,
            Reg8::E => self.e,
            Reg8::H => self.h,
            Reg8::L => self.l,
        }
    }

    fn set_reg8(&mut self, reg: Reg8, val: u8) {
        match reg {
            Reg8::A => self.a = val,
            Reg8::B => self.b = val,
            Reg8::C => self.c = val,
            Reg8::D => self.d = val,
            Reg8::E => self.e = val,
            Reg8::H => self.h = val,
            Reg8::L => self.l = val,
        }
    }

    fn rlc(&mut self, value: u8) -> (u8, bool) {
        let carry = (value & 0x80) != 0;
        let result = (value << 1) | if carry { 1 } else { 0 };
        (result, carry)
    }
    fn rrc(&mut self, value: u8) -> (u8, bool) {
        let carry = (value & 0x01) != 0;
        let result = (value >> 1) | if carry { 0x80 } else { 0 };
        (result, carry)
    }
    fn rl(&mut self, value: u8) -> (u8, bool) {
        let old_c = self.flag_c() as u8;
        let carry = (value & 0x80) != 0;
        let result = (value << 1) | old_c;
        (result, carry)
    }
    fn rr(&mut self, value: u8) -> (u8, bool) {
        let old_c = self.flag_c() as u8;
        let carry = (value & 0x01) != 0;
        let result = (value >> 1) | (old_c << 7);
        (result, carry)
    }
    fn sla(&mut self, value: u8) -> (u8, bool) {
        let carry = (value & 0x80) != 0;
        let result = value << 1;
        (result, carry)
    }
    fn sra(&mut self, value: u8) -> (u8, bool) {
        let carry = (value & 0x01) != 0;
        let msb = value & 0x80;
        let result = (value >> 1) | msb;
        (result, carry)
    }
    fn srl(&mut self, value: u8) -> (u8, bool) {
        let carry = (value & 0x01) != 0;
        let result = value >> 1;
        (result, carry)
    }

    fn execute(&mut self, instr: Instr, bus: &mut Bus) -> u8 {
        match instr {
            Instr::Nop { cycles } => cycles,
            Instr::Stop { cycles } => {
                println!("stop");
                bus.switch_speed();
                cycles
            }
            Instr::Halt { cycles } => {
                self.state = CpuState::Halted;
                cycles
            }
            Instr::DI { cycles } => {
                self.ime = false;
                cycles
            }
            Instr::EI { cycles } => {
                self.ime = true;
                cycles
            }
            Instr::JR { offset, cycles } => {
                self.pc = self.pc.wrapping_add_signed(offset as i16);
                self.cycle_tick(bus);
                cycles
            }
            Instr::JRIf {
                cond,
                offset,
                cycles,
                cycles_not_taken,
            } => {
                if self.eval_cond(cond) {
                    self.pc = self.pc.wrapping_add_signed(offset as i16);
                    self.cycle_tick(bus);
                    cycles
                } else {
                    cycles_not_taken
                }
            }
            Instr::JP { addr, cycles } => {
                self.pc = addr;
                self.cycle_tick(bus);
                cycles
            }
            Instr::JPIf { cond, addr, cycles, cycles_not_taken } => {
                if self.eval_cond(cond) {
                    self.pc = addr;
                    self.cycle_tick(bus);
                    cycles
                } else {
                    cycles_not_taken
                }
            }
            Instr::JpHl { cycles } => {
                self.pc = self.hl();
                cycles
            }
            Instr::Call { addr, cycles } => {
                self.cycle_tick(bus); // internal
                self.push16(bus, self.pc);
                self.pc = addr;
                cycles
            }
            Instr::CallIf { cond, addr, cycles, cycles_not_taken } => {
                if self.eval_cond(cond) {
                    self.cycle_tick(bus); // internal
                    self.push16(bus, self.pc);
                    self.pc = addr;
                    cycles
                } else {
                    cycles_not_taken
                }
            }
            Instr::Ret { cycles } => {
                self.pc = self.pop16(bus);
                self.cycle_tick(bus); // set pc
                cycles
            }
            Instr::RetIf { cond, cycles, cycles_not_taken } => {
                self.cycle_tick(bus); // internal branch decision
                if self.eval_cond(cond) {
                    self.pc = self.pop16(bus);
                    self.cycle_tick(bus); // set pc
                    cycles
                } else {
                    cycles_not_taken
                }
            }
            Instr::RetI { cycles } => {
                self.ime = true;
                self.pc = self.pop16(bus);
                self.cycle_tick(bus); // set pc
                cycles
            }
            Instr::Rst { vec, cycles } => {
                self.cycle_tick(bus); // internal
                self.push16(bus, self.pc);
                self.pc = vec as u16;
                cycles
            }
            Instr::LD8 { dst, src, cycles } => {
                let value = match src {
                    Op8::Reg(reg8) => self.get_reg8(reg8),
                    Op8::Imm(x) => x,
                    Op8::AddrR(reg16) => {
                        let addr = self.get_reg16(reg16);
                        let val = bus.read8(addr).unwrap();
                        self.cycle_tick(bus);
                        val
                    }
                    Op8::AddrImm(addr) => {
                        let val = bus.read8(addr).unwrap();
                        self.cycle_tick(bus);
                        val
                    }
                    Op8::AddrHLInc => {
                        let addr = self.hl();
                        let val = bus.read8(addr).unwrap();
                        self.set_hl(addr.wrapping_add(1));
                        self.cycle_tick(bus);
                        val
                    }
                    Op8::AddrHLDec => {
                        let addr = self.hl();
                        let val = bus.read8(addr).unwrap();
                        self.set_hl(addr.wrapping_sub(1));
                        self.cycle_tick(bus);
                        val
                    }
                    Op8::HighAddrR(reg8) => {
                        let addr = self.get_reg8(reg8) as u16 + 0xFF00;
                        let val = bus.read8(addr).unwrap();
                        self.cycle_tick(bus);
                        val
                    }
                    Op8::HighAddrImm(x) => {
                        let addr = x as u16 + 0xFF00;
                        let val = bus.read8(addr).unwrap();
                        self.cycle_tick(bus);
                        val
                    }
                };
                match dst {
                    Op8::Reg(reg8) => self.set_reg8(reg8, value),
                    Op8::AddrR(reg16) => {
                        let addr = self.get_reg16(reg16);
                        bus.write8(addr, value).unwrap();
                        self.cycle_tick(bus);
                    }
                    Op8::AddrImm(addr) => {
                        bus.write8(addr, value).unwrap();
                        self.cycle_tick(bus);
                    }
                    Op8::AddrHLInc => {
                        let addr = self.hl();
                        bus.write8(addr, value).unwrap();
                        self.set_hl(addr.wrapping_add(1));
                        self.cycle_tick(bus);
                    }
                    Op8::AddrHLDec => {
                        let addr = self.hl();
                        bus.write8(addr, value).unwrap();
                        self.set_hl(addr.wrapping_sub(1));
                        self.cycle_tick(bus);
                    }
                    Op8::HighAddrR(reg8) => {
                        let addr = self.get_reg8(reg8) as u16 + 0xFF00;
                        bus.write8(addr, value).unwrap();
                        self.cycle_tick(bus);
                    }
                    Op8::HighAddrImm(x) => {
                        let addr = x as u16 + 0xFF00;
                        bus.write8(addr, value).unwrap();
                        self.cycle_tick(bus);
                    }
                    _ => unreachable!(),
                };
                cycles
            }
            Instr::LD16 { dst, src, cycles } => {
                let value = match src {
                    Op16::Reg(reg16) => {
                        match reg16 {
                            // only case is LD SP, HL
                            Reg16::HL => {
                                self.cycle_tick(bus); // internal
                                self.get_reg16(reg16)
                            }
                            // only case is LD (u16), SP
                            Reg16::SP => self.get_reg16(reg16),
                            _ => unreachable!(),
                        }
                    }
                    Op16::Imm(x) => x,
                    Op16::SPOff(off) => {
                        let e = off as i16;
                        let sp = self.sp;
                        let result = sp.wrapping_add(e as u16);
                        let low_sp = (sp & 0xFF) as u8;
                        let low_e = e as i8 as u8;
                        self.set_flag_z(false);
                        self.set_flag_n(false);
                        self.set_flag_h(((low_sp & 0x0F) + (low_e & 0x0F)) > 0x0F);
                        self.set_flag_c((low_sp as u16 + low_e as u16) > 0xFF);
                        self.cycle_tick(bus); // internal
                        result
                    }
                    _ => unreachable!(),
                };
                match dst {
                    Op16::Reg(reg16) => self.set_reg16(reg16, value),
                    Op16::Addr(addr) => {
                        bus.write8(addr, (value & 0xFF) as u8).unwrap();
                        self.cycle_tick(bus);
                        bus.write8(addr + 1, (value >> 8) as u8).unwrap();
                        self.cycle_tick(bus);
                    }
                    _ => unreachable!(),
                };
                cycles
            }
            Instr::Push { reg, cycles } => {
                let val = self.get_reg16(reg);
                self.cycle_tick(bus); // internal
                self.push16(bus, val);
                cycles
            }
            Instr::Pop { reg, cycles } => {
                let val = self.pop16(bus);
                self.set_reg16(reg, val);
                match reg {
                    Reg16::AF => self.f = self.f & 0xF0,
                    _ => {}
                };
                cycles
            }
            Instr::Inc { dst, cycles } => {
                let (value, result) = match dst {
                    OpA::Reg(reg8) => {
                        let val = self.get_reg8(reg8);
                        let res = val.wrapping_add(1);
                        self.set_reg8(reg8, res);
                        (val, res)
                    }
                    OpA::AddrHL => {
                        let val = bus.read8(self.hl()).unwrap();
                        self.cycle_tick(bus);
                        let res = val.wrapping_add(1);
                        bus.write8(self.hl(), res).unwrap();
                        self.cycle_tick(bus);
                        (val, res)
                    }
                    _ => unreachable!(),
                };
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h((value & 0x0F) == 0x0F);
                cycles
            }
            Instr::Dec { dst, cycles } => {
                let (value, result) = match dst {
                    OpA::Reg(reg8) => {
                        let val = self.get_reg8(reg8);
                        let res = val.wrapping_sub(1);
                        self.set_reg8(reg8, res);
                        (val, res)
                    }
                    OpA::AddrHL => {
                        let val = bus.read8(self.hl()).unwrap();
                        self.cycle_tick(bus);
                        let res = val.wrapping_sub(1);
                        bus.write8(self.hl(), res).unwrap();
                        self.cycle_tick(bus);
                        (val, res)
                    }
                    _ => unreachable!(),
                };
                self.set_flag_z(result == 0);
                self.set_flag_n(true);
                self.set_flag_h((value & 0x0F) == 0x00);
                cycles
            }
            Instr::Daa { cycles } => {
                let a = self.a;
                let mut adjustment = 0u8;
                if self.flag_n() {
                    if self.flag_h() {
                        adjustment += 0x6;
                    }
                    if self.flag_c() {
                        adjustment += 0x60;
                    }
                    self.a = a.wrapping_sub(adjustment);
                } else {
                    if self.flag_h() || a & 0xF > 0x9 {
                        adjustment += 0x6;
                    }
                    if self.flag_c() || a > 0x99 {
                        adjustment += 0x60;
                        self.set_flag_c(true);
                    }
                    self.a = a.wrapping_add(adjustment);
                }
                self.set_flag_z(self.a == 0);
                self.set_flag_h(false);
                cycles
            }
            Instr::Scf { cycles } => {
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(true);
                cycles
            }
            Instr::Cpl { cycles } => {
                self.a = !self.a;
                self.set_flag_n(true);
                self.set_flag_h(true);
                cycles
            }
            Instr::Ccf { cycles } => {
                let carry_flag = self.flag_c();
                self.set_flag_c(!carry_flag);
                self.set_flag_n(false);
                self.set_flag_h(false);
                cycles
            }
            Instr::Add { dst, src, cycles } => {
                let val1 = self.get_reg8(dst);
                let val2 = match src {
                    OpA::Reg(reg8) => self.get_reg8(reg8),
                    OpA::AddrHL => {
                        let val = bus.read8(self.hl()).unwrap();
                        self.cycle_tick(bus);
                        val
                    }
                    OpA::Imm(x) => x,
                };
                let (result, carry) = val1.overflowing_add(val2);
                let half = ((val1 & 0x0F) + (val2 & 0x0F)) > 0x0F;
                self.set_reg8(dst, result);
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(half);
                self.set_flag_c(carry);
                cycles
            }
            Instr::Adc { dst, src, cycles } => {
                let val1 = self.get_reg8(dst);
                let val2 = match src {
                    OpA::Reg(reg8) => self.get_reg8(reg8),
                    OpA::AddrHL => {
                        let val = bus.read8(self.hl()).unwrap();
                        self.cycle_tick(bus);
                        val
                    }
                    OpA::Imm(x) => x,
                };
                let c = self.flag_c() as u8;
                let (res1, carry1) = val1.overflowing_add(val2);
                let (res2, carry2) = res1.overflowing_add(c);
                let half = ((val1 & 0x0F) + (val2 & 0x0F) + c) > 0x0F;
                self.set_reg8(dst, res2);
                self.set_flag_z(res2 == 0);
                self.set_flag_n(false);
                self.set_flag_h(half);
                self.set_flag_c(carry1 || carry2);
                cycles
            }
            Instr::Sub { dst, src, cycles } => {
                let val1 = self.get_reg8(dst);
                let val2 = match src {
                    OpA::Reg(reg8) => self.get_reg8(reg8),
                    OpA::AddrHL => {
                        let val = bus.read8(self.hl()).unwrap();
                        self.cycle_tick(bus);
                        val
                    }
                    OpA::Imm(x) => x,
                };
                let (result, borrow) = val1.overflowing_sub(val2);
                let half = (val1 & 0x0F) < (val2 & 0x0F);
                self.set_reg8(dst, result);
                self.set_flag_z(result == 0);
                self.set_flag_n(true);
                self.set_flag_h(half);
                self.set_flag_c(borrow);
                cycles
            }
            Instr::Sbc { dst, src, cycles } => {
                let val1 = self.get_reg8(dst);
                let val2 = match src {
                    OpA::Reg(reg8) => self.get_reg8(reg8),
                    OpA::AddrHL => {
                        let val = bus.read8(self.hl()).unwrap();
                        self.cycle_tick(bus);
                        val
                    }
                    OpA::Imm(x) => x,
                };
                let c = self.flag_c() as u8;
                let (res1, borrow1) = val1.overflowing_sub(val2);
                let (res2, borrow2) = res1.overflowing_sub(c);
                let half = (val1 & 0x0F) < (val2 & 0x0F) + c;
                self.set_reg8(dst, res2);
                self.set_flag_z(res2 == 0);
                self.set_flag_n(true);
                self.set_flag_h(half);
                self.set_flag_c(borrow1 || borrow2);
                cycles
            }
            Instr::And { dst, src, cycles } => {
                let val1 = self.get_reg8(dst);
                let val2 = match src {
                    OpA::Reg(reg8) => self.get_reg8(reg8),
                    OpA::AddrHL => {
                        let val = bus.read8(self.hl()).unwrap();
                        self.cycle_tick(bus);
                        val
                    }
                    OpA::Imm(x) => x,
                };
                let result = val1 & val2;
                self.set_reg8(dst, result);
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(true);
                self.set_flag_c(false);
                cycles
            }
            Instr::Xor { dst, src, cycles } => {
                let val1 = self.get_reg8(dst);
                let val2 = match src {
                    OpA::Reg(reg8) => self.get_reg8(reg8),
                    OpA::AddrHL => {
                        let val = bus.read8(self.hl()).unwrap();
                        self.cycle_tick(bus);
                        val
                    }
                    OpA::Imm(x) => x,
                };
                let result = val1 ^ val2;
                self.set_reg8(dst, result);
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(false);
                cycles
            }
            Instr::OR { dst, src, cycles } => {
                let val1 = self.get_reg8(dst);
                let val2 = match src {
                    OpA::Reg(reg8) => self.get_reg8(reg8),
                    OpA::AddrHL => {
                        let val = bus.read8(self.hl()).unwrap();
                        self.cycle_tick(bus);
                        val
                    }
                    OpA::Imm(x) => x,
                };
                let result = val1 | val2;
                self.set_reg8(dst, result);
                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(false);
                cycles
            }
            Instr::CP { dst, src, cycles } => {
                let val1 = self.get_reg8(dst);
                let val2 = match src {
                    OpA::Reg(reg8) => self.get_reg8(reg8),
                    OpA::AddrHL => {
                        let val = bus.read8(self.hl()).unwrap();
                        self.cycle_tick(bus);
                        val
                    }
                    OpA::Imm(x) => x,
                };
                let (_, borrow) = val1.overflowing_sub(val2);
                let half = (val1 & 0x0F) < (val2 & 0x0F);
                self.set_flag_z(val1 == val2);
                self.set_flag_n(true);
                self.set_flag_h(half);
                self.set_flag_c(borrow);
                cycles
            }
            Instr::Inc16 { dst, cycles } => {
                let val = self.get_reg16(dst);
                let res = val.wrapping_add(1);
                self.set_reg16(dst, res);
                self.cycle_tick(bus);
                cycles
            }
            Instr::Dec16 { dst, cycles } => {
                let val = self.get_reg16(dst);
                let res = val.wrapping_sub(1);
                self.set_reg16(dst, res);
                self.cycle_tick(bus);
                cycles
            }
            Instr::Add16 { dst, src, cycles } => {
                let val1 = self.get_reg16(dst);
                let val2 = self.get_reg16(src);
                let (result, carry) = val1.overflowing_add(val2);
                let half = ((val1 & 0x0FFF) + (val2 & 0x0FFF)) > 0x0FFF;
                self.set_reg16(dst, result);
                self.set_flag_n(false);
                self.set_flag_h(half);
                self.set_flag_c(carry);
                self.cycle_tick(bus); // internal
                cycles
            }
            Instr::AddSP { imm, cycles } => {
                let result = self.sp.wrapping_add(imm as u16);
                let low_sp = (self.sp & 0xFF) as u8;
                let low_e = imm as u8;
                let half = ((low_sp & 0x0F) + (low_e & 0x0F)) > 0x0F;
                let carry = (low_sp as u16 + low_e as u16) > 0xFF;
                self.sp = result;
                self.set_flag_z(false);
                self.set_flag_n(false);
                self.set_flag_h(half);
                self.set_flag_c(carry);
                self.cycle_tick(bus); // internal
                self.cycle_tick(bus); // write
                cycles
            }
            Instr::Rlca { cycles } => {
                let a = self.a;
                let carry = (a & 0x80) != 0;
                self.a = a << 1 | if carry { 1 } else { 0 };
                self.set_flag_z(false);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
                cycles
            }
            Instr::Rla { cycles } => {
                let a = self.a;
                let old_c = self.flag_c();
                let carry = (a & 0x80) != 0;
                self.a = (a << 1) | (old_c as u8);
                self.set_flag_z(false);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
                cycles
            }
            Instr::Rrca { cycles } => {
                let a = self.a;
                let carry = (a & 0x01) != 0;
                self.a = (a >> 1) | if carry { 0x80 } else { 0 };
                self.set_flag_z(false);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
                cycles
            }
            Instr::Rra { cycles } => {
                let a = self.a;
                let old_c = self.flag_c();
                let carry = (a & 0x01) != 0;
                self.a = (a >> 1) | ((old_c as u8) << 7);
                self.set_flag_z(false);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
                cycles
            }
            Instr::Rlc { dst, cycles }
            | Instr::Rrc { dst, cycles }
            | Instr::Rl { dst, cycles }
            | Instr::Rr { dst, cycles }
            | Instr::Sla { dst, cycles }
            | Instr::Sra { dst, cycles }
            | Instr::Srl { dst, cycles } => {
                let value = match dst {
                    OpB::Reg(reg8) => self.get_reg8(reg8),
                    OpB::AddrHL => {
                        let val = bus.read8(self.hl()).unwrap();
                        self.cycle_tick(bus);
                        val
                    }
                };
                let (result, carry) = match instr {
                    Instr::Rlc { dst: _, cycles: _ } => self.rlc(value),
                    Instr::Rrc { dst: _, cycles: _ } => self.rrc(value),
                    Instr::Rl { dst: _, cycles: _ } => self.rl(value),
                    Instr::Rr { dst: _, cycles: _ } => self.rr(value),
                    Instr::Sla { dst: _, cycles: _ } => self.sla(value),
                    Instr::Sra { dst: _, cycles: _ } => self.sra(value),
                    Instr::Srl { dst: _, cycles: _ } => self.srl(value),
                    _ => unreachable!(),
                };
                match dst {
                    OpB::Reg(reg8) => self.set_reg8(reg8, result),
                    OpB::AddrHL => {
                        bus.write8(self.hl(), result).unwrap();
                        self.cycle_tick(bus);
                    }
                };

                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(carry);
                cycles
            }
            Instr::Swap { dst, cycles } => {
                let value = match dst {
                    OpB::Reg(reg8) => self.get_reg8(reg8),
                    OpB::AddrHL => {
                        let val = bus.read8(self.hl()).unwrap();
                        self.cycle_tick(bus);
                        val
                    }
                };
                let result = (value << 4) | (value >> 4);
                match dst {
                    OpB::Reg(reg8) => self.set_reg8(reg8, result),
                    OpB::AddrHL => {
                        bus.write8(self.hl(), result).unwrap();
                        self.cycle_tick(bus);
                    }
                };

                self.set_flag_z(result == 0);
                self.set_flag_n(false);
                self.set_flag_h(false);
                self.set_flag_c(false);
                cycles
            }
            Instr::Bit { bit, dst, cycles } => {
                let value = match dst {
                    OpB::Reg(reg8) => self.get_reg8(reg8),
                    OpB::AddrHL => {
                        let val = bus.read8(self.hl()).unwrap();
                        self.cycle_tick(bus);
                        val
                    }
                };
                let bit_set = (value & (1 << bit)) != 0;
                self.set_flag_z(!bit_set);
                self.set_flag_n(false);
                self.set_flag_h(true);

                cycles
            }
            Instr::Res { bit, dst, cycles } => {
                let value = match dst {
                    OpB::Reg(reg8) => self.get_reg8(reg8),
                    OpB::AddrHL => {
                        let val = bus.read8(self.hl()).unwrap();
                        self.cycle_tick(bus);
                        val
                    }
                };
                let result = value & !(1 << bit);
                match dst {
                    OpB::Reg(reg8) => self.set_reg8(reg8, result),
                    OpB::AddrHL => {
                        bus.write8(self.hl(), result).unwrap();
                        self.cycle_tick(bus);
                    }
                };
                cycles
            }
            Instr::Set { bit, dst, cycles } => {
                let value = match dst {
                    OpB::Reg(reg8) => self.get_reg8(reg8),
                    OpB::AddrHL => {
                        let val = bus.read8(self.hl()).unwrap();
                        self.cycle_tick(bus);
                        val
                    }
                };
                let result = value | (1 << bit);
                match dst {
                    OpB::Reg(reg8) => self.set_reg8(reg8, result),
                    OpB::AddrHL => {
                        bus.write8(self.hl(), result).unwrap();
                        self.cycle_tick(bus);
                    }
                };
                cycles
            }
        }
    }

    pub fn memory_around_pc(&mut self, bus: &mut Bus, radius: usize) -> Vec<(u16, u8)> {
        let mut result = Vec::new();
        let start = self.pc.saturating_sub(radius as u16);
        let end = self.pc.saturating_add(radius as u16);

        for addr in start..=end {
            if let Ok(value) = bus.read8_unrestricted(addr) {
                result.push((addr, value));
            }
        }
        result
    }

    fn handle_interrupts(&mut self, bus: &mut Bus) -> u8 {
        if !self.ime {
            return 0;
        }

        let ie = bus.read8(REG_IE).unwrap_or(0);
        let iflag = bus.read8(REG_IF).unwrap_or(0);
        let pending = ie & iflag;

        if pending == 0 {
            return 0;
        }

        let (serviced_bit, interrupt_vector) = if pending & VBLANK_INTERRUPT_BIT != 0 {
            (VBLANK_INTERRUPT_BIT, VBLANK_INTERRUPT_VEC)
        } else if pending & STAT_INTERRUPT_BIT != 0 {
            (STAT_INTERRUPT_BIT, STAT_INTERRUPT_VEC)
        } else if pending & TIMER_INTERRUPT_BIT != 0 {
            (TIMER_INTERRUPT_BIT, TIMER_INTERRUPT_VEC)
        } else if pending & SERIAL_INTERRUPT_BIT != 0 {
            (SERIAL_INTERRUPT_BIT, SERIAL_INTERRUPT_VEC)
        } else if pending & JOYPAD_INTERRUPT_BIT != 0 {
            (JOYPAD_INTERRUPT_BIT, JOYPAD_INTERRUPT_VEC)
        } else {
            return 0;
        };

        bus.write8(REG_IF, iflag & !serviced_bit).unwrap();

        let pc = self.pc;
        self.cycle_tick(bus); // nop

        self.sp = self.sp.wrapping_sub(1);
        self.cycle_tick(bus);

        bus.write8(self.sp, (pc >> 8) as u8).unwrap();
        self.cycle_tick(bus);

        self.sp = self.sp.wrapping_sub(1);
        bus.write8(self.sp, (pc & 0xFF) as u8).unwrap();

        self.pc = interrupt_vector;
        self.ime = false;
        self.cycle_tick(bus);

        self.cycle_tick(bus); // nop

        20
    }
}
