use crate::{
    apu::Apu,
    cartridge::{Cartridge, GBMode},
    joypad::Joypad,
    ppu::{Ppu, REG_OAM_DMA, REG_OPRI, REG_VBK},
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
pub const APU_START: u16 = 0xFF10;
pub const APU_END: u16 = 0xFF3F;
pub const PPU_START: u16 = 0xFF40;
pub const PPU_END: u16 = 0xFF4B;
pub const CGB_PPU_START: u16 = 0xFF68;
pub const CGB_PPU_END: u16 = 0xFF6C;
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
pub const REG_SVBK: u16 = 0xFF70;
pub const REG_HDMA1: u16 = 0xFF51;
pub const REG_HDMA2: u16 = 0xFF52;
pub const REG_HDMA3: u16 = 0xFF53;
pub const REG_HDMA4: u16 = 0xFF54;
pub const REG_HDMA5: u16 = 0xFF55;

pub struct Bus {
    pub cart: Cartridge, // 0x0000 to 0x7FFF ROM, 0xA000 - 0xBFFF External RAM
    pub ppu: Ppu,
    pub joypad: Joypad,
    pub timer: Timer,
    pub apu: Apu,
    pub wram: [[u8; 0x2000]; 8], // 8KiB 0xC000 to DFFF
    pub iflag: u8,
    pub io: [u8; 0x80],   // 0xFF00 to 0xFF7F
    pub hram: [u8; 0x7f], // 0xFF80 to 0xFFFE
    pub ie: u8,           // 0xFFFF

    pub wram_bank: usize,
    pub oam_dma_cycles_left: u16,
    pub pending_speed: Speed,
    pub current_speed: Speed,
    pub prepare_speed_switch: bool,
}

#[derive(Clone, Copy, Debug)]
pub enum Speed {
    Normal,
    Double,
}

impl Bus {
    pub fn new(cart: Cartridge) -> Self {
        let is_cgb = matches!(cart.mode, GBMode::CGB);
        let opri = match cart.mode {
            GBMode::DMG => 1,
            GBMode::CGB => 0,
        };
        let mut bus = Self {
            cart,
            joypad: Joypad::new(),
            ppu: Ppu::new(is_cgb),
            timer: Timer::new(),
            apu: Apu::new(),
            wram: [[0; 0x2000]; 8],
            io: [0; 0x80],
            hram: [0; 0x7f],
            ie: 0,
            wram_bank: 1,
            oam_dma_cycles_left: 0,
            iflag: 0,
            pending_speed: Speed::Normal,
            current_speed: Speed::Normal,
            prepare_speed_switch: false,
        };

        let _ = bus.write8(REG_OPRI, opri);
        bus
    }

    pub fn step(&mut self, cycles: u8) {
        let effective_cycles = if self.is_double_speed() && cycles % 2 == 0 { cycles / 2 } else { cycles };
        self.timer.step(effective_cycles, &mut self.iflag);
        self.ppu.step(effective_cycles, &mut self.iflag);
        self.oam_dma_cycles_left = self.oam_dma_cycles_left.saturating_sub(effective_cycles as u16);
        self.apu.step(effective_cycles);
    }

    #[inline]
    pub fn is_cgb(&self) -> bool {
        matches!(self.cart.mode, GBMode::CGB)
    }

    #[inline]
    pub fn is_double_speed(&self) -> bool {
        matches!(self.current_speed, Speed::Double)
    }

    fn oam_dma_start(&mut self, addr: u16) {
        for i in 0..160usize {
            let byte = self.read8_unrestricted(addr + i as u16).unwrap();
            self.ppu.oam[i] = byte;
        }
        self.oam_dma_cycles_left = 200;
    }

    pub fn switch_speed(&mut self) {
        println!("switch?");
        if self.prepare_speed_switch {
            self.current_speed = self.pending_speed;
            println!("switch to {:?}", self.current_speed);
        }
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
    fn read_key1(&self) -> u8 {
        if !self.is_cgb() {
            return 0xFF;
        }

        let speed = match self.current_speed {
            Speed::Normal => 0x80,
            Speed::Double => 0x00,
        };

        let prepare_bit = if self.prepare_speed_switch { 1 } else { 0 };

        speed | 0x7E | prepare_bit
    }

    #[inline]
    fn write_key1(&mut self, value: u8) {
        if !self.is_cgb() {
            return;
        }

        self.prepare_speed_switch = value & 0x01 == 0x01;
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
            APU_START..=APU_END => Ok(self.apu.read(addr)),
            PPU_START..=PPU_END => self.ppu.read8(addr),
            REG_VBK => self.ppu.read8(addr),
            CGB_PPU_START..=CGB_PPU_END => self.ppu.read8(addr),
            REG_JOYPAD => Ok(self.joypad.read(&mut self.iflag)),
            REG_SERIAL_DATA => Ok(0xFF),
            REG_SERIAL_CTRL => Ok(0xFF),
            REG_DIV..=REG_TAC => Ok(self.timer.read(addr)),
            REG_IF => Ok(self.iflag | 0xE0),
            REG_IE => Ok(self.ie),
            REG_KEY1 => Ok(self.read_key1()),
            REG_SVBK => Ok(self.wram_bank as u8),
            HRAM_START..=HRAM_END => Ok(self.hram[(addr - HRAM_START) as usize]),
            IO_START..=IO_END => Ok(self.io[(addr - IO_START) as usize]),
            _ => {
                println!("unknown bus read: {:04x}", addr);
                Ok(0xFF)
            }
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
            APU_START..=APU_END => self.apu.write(addr, value),
            PPU_START..=PPU_END => return self.ppu.write8(addr, value),
            REG_VBK => return self.ppu.write8(addr, value),
            REG_HDMA1 | REG_HDMA2 | REG_HDMA3 | REG_HDMA4 | REG_HDMA5 => {
                println!("hdma");
            }
            CGB_PPU_START..=CGB_PPU_END => return self.ppu.write8(addr, value),
            REG_JOYPAD => return self.joypad.write(value),
            REG_IF => self.iflag = value & 0x1F,
            REG_KEY1 => self.write_key1(value),
            REG_SVBK => {
                if value == 0x00 {
                    self.wram_bank = 1
                } else {
                    self.wram_bank = value as usize
                }
            }
            REG_IE => self.ie = value,
            HRAM_START..=HRAM_END => self.hram[(addr - HRAM_START) as usize] = value,
            IO_START..=IO_END => self.io[(addr - IO_START) as usize] = value,
            _ => {
                println!("unknown bus write: {:04x} = {:02x}", addr, value)
            }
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
