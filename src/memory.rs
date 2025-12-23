use crate::{
    bus::Bus,
    cartridge::Cartridge,
    joypad::Joypad,
    ppu::{OAM_DMA_REG, Ppu},
};

pub struct Memory {
    pub cart: Cartridge, // 0x0000 to 0x7FFF ROM, 0xA000 - 0xBFFF External RAM
    pub ppu: Ppu,
    pub joypad: Joypad,
    pub wram: [[u8; 0x2000]; 8], // 8KiB 0xC000 to DFFF
    pub iflag: u8,
    pub io: [u8; 0x80],   // 0xFF00 to 0xFF7F
    pub hram: [u8; 0x7f], // 0xFF80 to 0xFFFE
    pub ie: u8,           // 0xFFFF

    pub wram_bank: usize,
    pub oam_dma_cycles_left: u16,
}

impl Memory {
    pub fn new(cart: Cartridge) -> Self {
        Self {
            cart,
            wram: [[0; 0x2000]; 8],
            io: [0; 0x80],
            hram: [0; 0x7f],
            ie: 0,
            wram_bank: 1,
            ppu: Ppu::new(),
            oam_dma_cycles_left: 0,
            joypad: Joypad::new(),
            iflag: 0,
        }
    }

    pub fn step(&mut self, cycles: u8) {
        let (lcd_irq, stat_irq) = self.ppu.step(cycles);
        self.oam_dma_cycles_left = self.oam_dma_cycles_left.saturating_sub(cycles as u16);
        if lcd_irq {
            let iflag = self.read8(0xFF0F).unwrap();
            self.write8(0xFF0F, iflag | 0x01).unwrap();
        }
        if stat_irq {
            let iflag = self.read8(0xFF0F).unwrap();
            self.write8(0xFF0F, iflag | 0x02).unwrap();
        }

        if !self.oam_dma_cycles_left > 0 {
            return;
        }
    }

    fn oam_dma_start(&mut self, addr: u16) {
        for i in 0..160usize {
            let byte = self.read8_unrestricted(addr + i as u16).unwrap();
            self.ppu.oam[i] = byte;
        }
        self.oam_dma_cycles_left = 200;
    }

    pub fn range(&mut self, start: u16, length: usize) -> Vec<(u16, u8)> {
        let mut result = Vec::new();
        let end = start.saturating_add(length as u16);

        if start == end {
            result.push((start, self.read8_unrestricted(start).unwrap()));
            return result;
        };
        for addr in start..end {
            if let Ok(value) = self.read8_unrestricted(addr) {
                result.push((addr, value));
            }
        }
        result
    }

    #[inline]
    pub fn read8_unrestricted(&mut self, addr: u16) -> Result<u8, String> {
        match addr {
            0x0000..=0x7FFF => self.cart.read8(addr),
            0x8000..=0x9FFF => self.ppu.read8(addr),
            0xA000..=0xBFFF => self.cart.read8(addr),
            0xC000..=0xCFFF => Ok(self.wram[0][(addr - 0xC000) as usize]),
            0xD000..=0xDFFF => Ok(self.wram[self.wram_bank][(addr - 0xD000) as usize]),
            // Echo
            0xE000..=0xEFFF => Ok(self.wram[0][(addr - 0xE000) as usize]),
            0xF000..=0xFDFF => Ok(self.wram[self.wram_bank][(addr - 0xF000) as usize]),
            0xFE00..=0xFE9F => self.ppu.read8(addr),
            0xFF40..=0xFF4B => self.ppu.read8(addr),
            0xFF00 => Ok(self.joypad.read(&mut self.iflag)),
            0xFF01 => Ok(0xFF),
            0xFF0F => Ok(self.iflag | 0xE0),
            0xFF00..=0xFF7F => Ok(self.io[(addr - 0xFF00) as usize]),
            0xFF80..=0xFFFE => Ok(self.hram[(addr - 0xFF80) as usize]),
            0xFFFF => Ok(self.ie),
            _ => Err(format!("Invalid memory read: {:#04x}", addr)),
        }
    }
}

const REG_SERIAL_DATA: u16 = 0xFF01;
const REG_SERIAL_CTRL: u16 = 0xFF02;

fn is_hram(addr: u16) -> bool {
    match addr {
        0xFF80..=0xFFFE => true,
        _ => false,
    }
}

impl Bus for Memory {
    #[inline]
    fn read8(&mut self, addr: u16) -> Result<u8, String> {
        if self.oam_dma_cycles_left > 0 && !is_hram(addr) {
            return Ok(0xFF);
        }
        self.read8_unrestricted(addr)
    }

    #[inline]
    fn write8(&mut self, addr: u16, value: u8) -> Result<(), String> {
        if self.oam_dma_cycles_left > 0 && !is_hram(addr) {
            return Ok(());
        }

        match addr {
            0x0000..=0x7FFF => return self.cart.write8(addr, value),
            0x8000..=0x9FFF => return self.ppu.write8(addr, value),
            0xA000..=0xBFFF => return self.cart.write8(addr, value),
            0xC000..=0xCFFF => self.wram[0][(addr - 0xC000) as usize] = value,
            0xD000..=0xDFFF => self.wram[self.wram_bank][(addr - 0xD000) as usize] = value,
            // Echo
            0xE000..=0xEFFF => self.wram[0][(addr - 0xE000) as usize] = value,
            0xF000..=0xFDFF => self.wram[self.wram_bank][(addr - 0xF000) as usize] = value,
            0xFE00..=0xFE9F => return self.ppu.write8(addr, value),
            REG_SERIAL_DATA => {
                print!("{}", value as char); // print to stdout
            }
            REG_SERIAL_CTRL => {}
            OAM_DMA_REG => {
                let src_addr = (value as u16) << 8;
                self.oam_dma_start(src_addr)
            }
            0xFF40..=0xFF4B => return self.ppu.write8(addr, value),
            0xFF00 => return self.joypad.write(value),
            0xFF0F => self.iflag = value & 0x1F,
            0xFF00..=0xFF7F => self.io[(addr - 0xFF00) as usize] = value,
            0xFF80..=0xFFFE => self.hram[(addr - 0xFF80) as usize] = value,
            0xFFFF => self.ie = value,
            _ => {} // return Err(format!("Invalid memory write: {:#04x}", addr)),
        };
        Ok(())
    }
}
