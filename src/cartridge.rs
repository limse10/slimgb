use std::fs::File;
use std::io::Read;

use crate::mbc::{Mbc, Mbc1, Mbc2, Mbc3, Mbc5, NoMbc};

#[derive(Clone, Debug)]
pub enum GBMode {
    DMG,
    CGB,
}

pub struct Cartridge {
    pub mbc: Box<dyn Mbc>,
    pub title: String,
    pub mode: GBMode,
}

impl Cartridge {
    pub fn new(path: &str) -> Result<Self, String> {
        let mut file = File::open(path).map_err(|e| format!("Failed to open ROM {}: {}", path, e))?;
        let mut rom = Vec::new();
        file.read_to_end(&mut rom).map_err(|e| format!("Failed to read ROM {}: {}", path, e))?;

        let _nintendo_logo = &rom[0x104..=0x133];
        let cgb_flag = rom[0x143];
        let mode = match cgb_flag {
            0x00 => GBMode::DMG,
            0x80 => GBMode::CGB,
            0xC0 => GBMode::CGB,
            _ => {
                unreachable!()
            }
        };

        let _sgb_flag = rom[0x146];

        let mbc_type = rom[0x147];
        let ram_size = match rom[0x149] {
            0x00 => 0,
            0x01 => 2 * 1024,
            0x02 => 8 * 1024,
            0x03 => 32 * 1024,
            _ => return Err(format!("Invalid RAM size: {:x}", rom[0x149])),
        };
        let _rom_size = match rom[0x148] {
            0x00 => 32 * 1024,
            0x01 => 64 * 1024,
            0x02 => 128 * 1024,
            0x03 => 256 * 1024,
            0x04 => 512 * 1024,
            0x05 => 1024 * 1024,
            0x06 => 2 * 1024 * 1024,
            0x07 => 4 * 1024 * 1024,
            0x52 => 1152 * 1024,
            0x53 => 1280 * 1024 * 1024,
            0x54 => 1536 * 1024 * 1024,
            _ => return Err(format!("Invalid ROM size: {:x}", rom[0x148])),
        };

        // verify header checksum
        let expected = rom[0x14D];
        let mut x: u8 = 0;
        for byte in &rom[0x134..=0x14C] {
            x = x.wrapping_sub(*byte).wrapping_sub(1);
        }
        if x != expected {
            return Err(String::from("Header checksum failed"));
        };

        let title_bytes = &rom[0x134..=0x143].split(|b| *b == 0x00).next().unwrap();
        let title = String::from_utf8_lossy(title_bytes).to_string();

        let mbc: Box<dyn Mbc> = match mbc_type {
            0x00 => Box::new(NoMbc::new(rom)),
            0x01 | 0x02 | 0x03 => Box::new(Mbc1::new(rom, ram_size)),
            0x05 | 0x06 => Box::new(Mbc2::new(rom)),
            0x0F | 0x10 | 0x11 | 0x12 | 0x13 => Box::new(Mbc3::new(rom, ram_size)),
            0x15 | 0x16 | 0x17 => {
                unimplemented!()
            }
            0x19 | 0x1A | 0x1B | 0x1C | 0x1D | 0x1E => Box::new(Mbc5::new(rom, ram_size)),
            _ => unimplemented!(),
        };

        Ok(Cartridge { mbc, title, mode })
    }

    pub fn read8(&mut self, addr: u16) -> Result<u8, String> {
        match addr {
            0x0000..=0x7FFF => Ok(self.mbc.read_rom(addr)),
            0xA000..=0xBFFF => Ok(self.mbc.read_ram(addr)),
            _ => Ok(0xFF), // Err(String::from("Invalid cartridge memory read")),
        }
    }

    pub fn write8(&mut self, addr: u16, value: u8) -> Result<(), String> {
        match addr {
            0x0000..=0x7FFF => self.mbc.write_rom(addr, value),
            0xA000..=0xBFFF => self.mbc.write_ram(addr, value),
            _ => {} // return Err(String::from("Invalid cartridge memory write")),
        };
        Ok(())
    }
}
