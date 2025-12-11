use crate::{bus::Bus, cartridge::Cartridge};

pub struct Memory {
    pub cart: Cartridge,         // 0x0000 to 0x7FFF ROM, 0xA000 - 0xBFFF External RAM
    pub vram: [u8; 0x2000],      // 8KiB 0x8000 to 0x9FFF
    pub wram: [[u8; 0x2000]; 8], // 8KiB 0xC000 to DFFF
    pub oam: [u8; 0x100],        // 0xFE00 to 0xFE9F
    pub io: [u8; 0x80],          // 0xFF00 to 0xFF7F
    pub hram: [u8; 0x7f],        // 0xFF80 to 0xFFFE
    pub ie: u8,                  // 0xFFFF

    pub wram_bank: usize,
}

impl Memory {
    pub fn new(cart: Cartridge) -> Self {
        Self {
            cart,
            vram: [0; 0x2000],
            wram: [[0; 0x2000]; 8],
            oam: [0; 0x100],
            io: [0; 0x80],
            hram: [0; 0x7f],
            ie: 0,
            wram_bank: 1,
        }
    }
}

const REG_SERIAL_DATA: u16 = 0xFF01;
const REG_SERIAL_CTRL: u16 = 0xFF02;

impl Bus for Memory {
    fn read8(&mut self, addr: u16) -> Result<u8, String> {
        match addr {
            0x0000..=0x7FFF => self.cart.read8(addr),
            0x8000..=0x9FFF => Ok(self.vram[(addr - 0x8000) as usize]),
            0xA000..=0xBFFF => self.cart.read8(addr),
            0xC000..=0xCFFF => Ok(self.wram[0][(addr - 0xC000) as usize]),
            0xD000..=0xDFFF => Ok(self.wram[self.wram_bank][(addr - 0xD000) as usize]),
            // Echo
            0xE000..=0xEFFF => Ok(self.wram[0][(addr - 0xE000) as usize]),
            0xF000..=0xFDFF => Ok(self.wram[self.wram_bank][(addr - 0xF000) as usize]),
            0xFE00..=0xFE9F => Ok(self.oam[(addr - 0xFE00) as usize]),
            0xFF00..=0xFF7F => Ok(self.io[(addr - 0xFF00) as usize]),
            0xFF80..=0xFFFE => Ok(self.hram[(addr - 0xFF80) as usize]),
            0xFFFF => Ok(self.ie),
            _ => Err(format!("Invalid memory read: {:#04x}", addr)),
        }
    }
    fn write8(&mut self, addr: u16, value: u8) -> Result<(), String> {
        match addr {
            0x0000..=0x7FFF => return self.cart.write8(addr, value),
            0x8000..=0x9FFF => self.vram[(addr - 0x8000) as usize] = value,
            0xA000..=0xBFFF => return self.cart.write8(addr, value),
            0xC000..=0xCFFF => self.wram[0][(addr - 0xC000) as usize] = value,
            0xD000..=0xDFFF => self.wram[self.wram_bank][(addr - 0xD000) as usize] = value,
            // Echo
            0xE000..=0xEFFF => self.wram[0][(addr - 0xE000) as usize] = value,
            0xF000..=0xFDFF => self.wram[self.wram_bank][(addr - 0xF000) as usize] = value,
            0xFE00..=0xFE9F => self.oam[(addr - 0xFE00) as usize] = value,
            REG_SERIAL_DATA => {
                print!("{}", value as char); // print to stdout
            }
            REG_SERIAL_CTRL => {}
            0xFF00..=0xFF7F => self.io[(addr - 0xFF00) as usize] = value,
            0xFF80..=0xFFFE => self.hram[(addr - 0xFF80) as usize] = value,
            0xFFFF => self.ie = value,
            _ => return Err(format!("Invalid memory write: {:#04x}", addr)),
        };
        Ok(())
    }
}
