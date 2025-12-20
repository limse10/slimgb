use crate::bus::Bus;

pub struct Ppu {
    pub vram: [u8; 0x2000],
    pub oam: [u8; 0x100],
    pub lcdc: u8,
    pub stat: u8,
    pub scy: u8,
    pub scx: u8,
    pub ly: u8,
    pub lyc: u8,
    pub wy: u8,
    pub wx: u8,
    pub bgp: u8,
    pub obp1: u8,
    pub obp2: u8,
    pub mode: PpuMode,
    pub cycles: u8,
    pub frame_buf: [[u8; 160]; 144],
}

pub enum PpuMode {
    HBlank,
    VBlank,
    OamScan,
    DrawingPixels,
}

impl Ppu {
    pub fn new() -> Self {
        Self {
            vram: [0; 0x2000],
            oam: [0; 0x100],
            lcdc: 0,
            stat: 0,
            scy: 0,
            scx: 0,
            ly: 0,
            lyc: 0,
            wy: 0,
            wx: 0,
            bgp: 0,
            obp1: 0,
            obp2: 0,
            mode: PpuMode::HBlank,
            cycles: 0,
            frame_buf: [[0; 160]; 144],
        }
    }

    pub fn step(&mut self, cycles: u8) {}
}

impl Bus for Ppu {
    fn read8(&mut self, addr: u16) -> Result<u8, String> {
        if matches!(self.mode, PpuMode::DrawingPixels) {
            return Ok(0xFF);
        }

        match addr {
            0x8000..=0x9FFF => Ok(self.vram[(addr - 0x8000) as usize]),
            0xFE00..=0xFE9F => Ok(self.oam[(addr - 0xFE00) as usize]),
            _ => unreachable!(),
        }
    }

    fn write8(&mut self, addr: u16, value: u8) -> Result<(), String> {
        if matches!(self.mode, PpuMode::DrawingPixels) {
            return Ok(());
        }

        match addr {
            0x8000..=0x9FFF => self.vram[(addr - 0x8000) as usize] = value,
            0xFE00..=0xFE9F => self.oam[(addr - 0xFE00) as usize] = value,
            _ => unreachable!(),
        };
        Ok(())
    }
}
