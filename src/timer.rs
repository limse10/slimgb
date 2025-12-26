use crate::interrupts::{InterruptType, request_interrupt};

pub const REG_DIV: u16 = 0xFF04;
pub const REG_TIMA: u16 = 0xFF05;
pub const REG_TMA: u16 = 0xFF06;
pub const REG_TAC: u16 = 0xFF07;

pub struct Timer {
    div: u16,
    tima: u8,
    tma: u8,
    tac: u8,
}

impl Timer {
    pub fn new() -> Self {
        Self { div: 0, tima: 0, tma: 0, tac: 0 }
    }

    pub fn step(&mut self, cycles: u8, iflag: &mut u8) {
        for _ in 0..cycles {
            let prev_bit = self.timer_bit();
            self.div = self.div.wrapping_add(1);

            let new_bit = self.timer_bit();
            if self.enabled() && prev_bit == 1 && new_bit == 0 {
                let (new_tima, overflow) = self.tima.overflowing_add(1);

                if overflow {
                    self.tima = self.tma;
                    request_interrupt(iflag, InterruptType::Timer);
                } else {
                    self.tima = new_tima;
                }
            }
        }
    }

    fn timer_bit(&self) -> u16 {
        match self.tac & 0b11 {
            0 => (self.div >> 9) & 1, // 4096 Hz → bit 9
            1 => (self.div >> 3) & 1, // 262144 Hz → bit 3
            2 => (self.div >> 5) & 1, // 65536 Hz → bit 5
            3 => (self.div >> 7) & 1, // 16384 Hz → bit 7
            _ => unreachable!(),
        }
    }

    fn enabled(&self) -> bool {
        (self.tac & 0b100) != 0
    }
    pub fn read(&self, addr: u16) -> u8 {
        match addr {
            REG_DIV => (self.div >> 8) as u8,
            REG_TIMA => self.tima,
            REG_TMA => self.tma,
            REG_TAC => self.tac,
            _ => 0,
        }
    }

    pub fn write(&mut self, addr: u16, val: u8) {
        match addr {
            REG_DIV => self.div = 0,
            REG_TIMA => self.tima = val,
            REG_TMA => self.tma = val,
            REG_TAC => self.tac = val & 0b111,
            _ => {}
        }
    }
}
