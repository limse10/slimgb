use crate::{
    cartridge::Cartridge,
    joypad::Joypad,
    ppu::{Ppu, REG_OAM_DMA},
    timer::{REG_DIV, REG_TAC, Timer},
};

pub const ROM_START: u16 = 0x0000;
pub const ROM_END: u16 = 0x7FFF;
pub const VRAM_START: u16 = 0x8000;
pub const VRAM_END: u16 = 0x9FFF;
pub const ERAM_START: u16 = 0xA000;
pub const ERAM_END: u16 = 0xBFFF;
pub const WRAM0_START: u16 = 0xC000;
pub const WRAM0_END: u16 = 0xCFFF;
pub const WRAM1_START: u16 = 0xD000;
pub const WRAM1_END: u16 = 0xDFFF;
pub const ECHO_START: u16 = 0xE000;
pub const ECHO_END: u16 = 0xFDFF;
pub const OAM_START: u16 = 0xFE00;
pub const OAM_END: u16 = 0xFE9F;
pub const HRAM_START: u16 = 0xFF80;
pub const HRAM_END: u16 = 0xFFFE;
pub const IO_START: u16 = 0xFF00;
pub const IO_END: u16 = 0xFF7F;

pub const REG_SERIAL_DATA: u16 = 0xFF01;
pub const REG_SERIAL_CTRL: u16 = 0xFF02;
pub const REG_IE: u16 = 0xFFFF;
pub const REG_IF: u16 = 0xFF0F;
pub const REG_JOYPAD: u16 = 0xFF00;
pub const REG_KEY1: u16 = 0xFF4D;

pub struct Bus {
    pub cart: Cartridge, // 0x0000 to 0x7FFF ROM, 0xA000 - 0xBFFF External RAM
    pub ppu: Ppu,
    pub joypad: Joypad,
    pub timer: Timer,
    pub wram: [[u8; 0x2000]; 8], // 8KiB 0xC000 to DFFF
    pub iflag: u8,
    pub io: [u8; 0x80],   // 0xFF00 to 0xFF7F
    pub hram: [u8; 0x7f], // 0xFF80 to 0xFFFE
    pub ie: u8,           // 0xFFFF

    pub wram_bank: usize,
    pub oam_dma_cycles_left: u16,
    pub double_speed: bool,
}

impl Bus {
    pub fn new(cart: Cartridge) -> Self {
        Self {
            cart,
            joypad: Joypad::new(),
            ppu: Ppu::new(),
            timer: Timer::new(),
            wram: [[0; 0x2000]; 8],
            io: [0; 0x80],
            hram: [0; 0x7f],
            ie: 0,
            wram_bank: 1,
            oam_dma_cycles_left: 0,
            iflag: 0,
            double_speed: false,
        }
    }

    pub fn is_double_speed(&mut self) -> bool {
        false
    }

    pub fn step(&mut self, cycles: u8) {
        let effective_cycles = if self.is_double_speed() && cycles % 2 == 0 { cycles / 2 } else { cycles };
        self.timer.step(effective_cycles, &mut self.iflag);
        self.ppu.step(effective_cycles, &mut self.iflag);
        self.oam_dma_cycles_left = self.oam_dma_cycles_left.saturating_sub(effective_cycles as u16);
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
            ROM_START..=ROM_END => self.cart.read8(addr),
            VRAM_START..=VRAM_END => self.ppu.read8(addr),
            ERAM_START..=ERAM_END => self.cart.read8(addr),
            WRAM0_START..=WRAM0_END => Ok(self.wram[0][(addr - 0xC000) as usize]),
            WRAM1_START..=WRAM1_END => Ok(self.wram[self.wram_bank][(addr - 0xD000) as usize]),
            ECHO_START..=ECHO_END => self.read8(addr - 0x2000),
            OAM_START..=OAM_END => self.ppu.read8(addr),
            0xFF40..=0xFF4B => self.ppu.read8(addr),
            REG_JOYPAD => Ok(self.joypad.read(&mut self.iflag)),
            REG_SERIAL_DATA => Ok(0xFF),
            REG_DIV..=REG_TAC => Ok(self.timer.read(addr)),
            REG_IF => Ok(self.iflag | 0xE0),
            REG_IE => Ok(self.ie),
            REG_KEY1 => todo!(),
            HRAM_START..=HRAM_END => Ok(self.hram[(addr - 0xFF80) as usize]),
            IO_START..=IO_END => Ok(self.io[(addr - 0xFF00) as usize]),
            _ => Ok(0xFF),
        }
    }

    #[inline]
    pub fn read8(&mut self, addr: u16) -> Result<u8, String> {
        if self.oam_dma_cycles_left > 0 && !is_hram(addr) {
            return Ok(0xFF);
        }
        self.read8_unrestricted(addr)
    }

    #[inline]
    pub fn write8(&mut self, addr: u16, value: u8) -> Result<(), String> {
        if self.oam_dma_cycles_left > 0 && !is_hram(addr) {
            return Ok(());
        }

        match addr {
            ROM_START..=ROM_END => return self.cart.write8(addr, value),
            VRAM_START..=VRAM_END => return self.ppu.write8(addr, value),
            ERAM_START..=ERAM_END => return self.cart.write8(addr, value),
            WRAM0_START..=WRAM0_END => self.wram[0][(addr - WRAM0_START) as usize] = value,
            WRAM1_START..=WRAM1_END => self.wram[self.wram_bank][(addr - WRAM1_START) as usize] = value,
            ECHO_START..=ECHO_END => return self.write8(addr - (ECHO_START - WRAM0_START), value),
            OAM_START..=OAM_END => return self.ppu.write8(addr, value),
            REG_SERIAL_DATA => {
                print!("{}", value as char); // print to stdout
            }
            REG_SERIAL_CTRL => {}
            REG_OAM_DMA => self.oam_dma_start((value as u16) << 8),
            REG_DIV..=REG_TAC => self.timer.write(addr, value),
            0xFF40..=0xFF4B => return self.ppu.write8(addr, value),
            REG_JOYPAD => return self.joypad.write(value),
            REG_IF => self.iflag = value & 0x1F,
            REG_KEY1 => todo!(),
            REG_IE => self.ie = value,
            HRAM_START..=HRAM_END => self.hram[(addr - 0xFF80) as usize] = value,
            IO_START..=IO_END => self.io[(addr - 0xFF00) as usize] = value,
            _ => {}
        };
        Ok(())
    }
}

#[inline]
fn is_hram(addr: u16) -> bool {
    match addr {
        0xFF80..=0xFFFE => true,
        _ => false,
    }
}
