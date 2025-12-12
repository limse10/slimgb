use crate::bus::Bus;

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

    pub fn step(&mut self, cycles: u8, bus: &mut impl Bus) {
        self.div = self.div.wrapping_add(cycles as u16);
        bus.write8(0xFF04, (self.div >> 8) as u8).unwrap();

        if self.tac & 0b100 == 0 {
            return;
        }

        let freq = match self.tac & 0b11 {
            0 => 1024,
            1 => 16,
            2 => 64,
            3 => 256,
            _ => unreachable!(),
        };

        if ((self.div & (freq - 1)) + cycles as u16) >= freq {
            self.tima = self.tima.wrapping_add(1);
            if self.tima == 0 {
                self.tima = self.tma;
                let iflag = bus.read8(0xFF0F).unwrap_or(0);
                bus.write8(0xFF0F, iflag | 0b100).unwrap();
            }
        }
    }

    pub fn read(&self, addr: u16) -> u8 {
        match addr {
            0xFF04 => (self.div >> 8) as u8,
            0xFF05 => self.tima,
            0xFF06 => self.tma,
            0xFF07 => self.tac,
            _ => 0,
        }
    }

    pub fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0xFF04 => self.div = 0,
            0xFF05 => self.tima = val,
            0xFF06 => self.tma = val,
            0xFF07 => self.tac = val & 0b111,
            _ => {}
        }
    }
}
