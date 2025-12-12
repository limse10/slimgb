use crate::bus::Bus;
use std::fs::File;
use std::io::Read;

pub struct Cartridge {
    pub rom: Vec<u8>,
    pub ram: Vec<u8>,

    pub mbc: Mbc,
    pub rom_bank: usize,
    pub ram_bank: usize,
    pub ram_enabled: bool,
}

pub enum Mbc {
    None,
    Mbc1,
    Mbc2,
    Mbc3,
    Mbc4,
    Mbc5,
    Unknown,
}

impl Cartridge {
    pub fn new(path: &str) -> Result<Self, String> {
        let mut file = File::open(path).map_err(|e| format!("Failed to open ROM {}: {}", path, e))?;
        let mut rom = Vec::new();
        file.read_to_end(&mut rom).map_err(|e| format!("Failed to read ROM {}: {}", path, e))?;

        let _nintendo_logo = &rom[0x104..=0x133];
        let _cgb_flag = rom[0x143];
        let _sgb_flag = rom[0x146];
        let mbc = match rom[0x147] {
            0x00 => Mbc::None,
            0x01 | 0x02 | 0x03 => Mbc::Mbc1,
            0x05 | 0x06 => Mbc::Mbc2,
            0x0F | 0x10 | 0x11 | 0x12 | 0x13 => Mbc::Mbc3,
            0x15 | 0x16 | 0x17 => Mbc::Mbc4,
            0x19 | 0x1A | 0x1B | 0x1C | 0x1D | 0x1E => Mbc::Mbc5,
            _ => Mbc::Unknown,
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
        let ram_size = match rom[0x149] {
            0x00 => 0,
            0x01 => 2 * 1024,
            0x02 => 8 * 1024,
            0x03 => 32 * 1024,
            _ => return Err(format!("Invalid RAM size: {:x}", rom[0x149])),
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

        Ok(Cartridge {
            rom,
            ram: vec![0; ram_size],
            mbc,
            rom_bank: 1,
            ram_bank: 0,
            ram_enabled: false,
        })
    }

    pub fn title(&self) -> String {
        let title_bytes = &self.rom[0x134..=0x143].split(|b| *b == 0x00).next().unwrap();
        String::from_utf8_lossy(title_bytes).to_string()
    }
    fn mbc1_write(&mut self, addr: u16, value: u8) -> Result<(), String> {
        match addr {
            0x0000..=0x1FFF => {
                self.ram_enabled = (value & 0x0F) == 0x0A;
            }
            0x2000..=0x3FFF => {
                let mut bank = value as usize & 0x1F;
                if bank == 0 {
                    bank = 1;
                }
                self.rom_bank = (self.rom_bank & 0x60) | bank;
            }
            0x4000..=0x5FFF => {
                self.ram_bank = (value & 0x03) as usize;
            }
            _ => {}
        }
        Ok(())
    }
}

impl Bus for Cartridge {
    fn read8(&mut self, addr: u16) -> Result<u8, String> {
        match addr {
            0x0000..=0x3FFF => Ok(self.rom[addr as usize]),
            0x4000..=0x7FFF => {
                let mapped_addr = addr as usize - 0x4000 + self.rom_bank * 0x4000;
                Ok(self.rom[mapped_addr])
            }
            0xA000..=0xBFFF => {
                if !self.ram_enabled || self.ram.is_empty() {
                    return Ok(0); //Err(String::from("Cartridge RAM read when not enabled"));
                }
                let mapped_addr = addr as usize - 0xA000 + self.ram_bank * 0x2000;
                Ok(self.ram[mapped_addr])
            }
            _ => Err(String::from("Invalid cartridge memory read")),
        }
    }

    fn write8(&mut self, addr: u16, value: u8) -> Result<(), String> {
        match addr {
            0x0000..=0x7FFF => match self.mbc {
                Mbc::None => {}
                Mbc::Mbc1 => self.mbc1_write(addr, value).unwrap(),
                Mbc::Mbc2 => todo!(),
                Mbc::Mbc3 => todo!(),
                Mbc::Mbc4 => todo!(),
                Mbc::Mbc5 => todo!(),
                _ => {}
            },
            0xA000..=0xBFFF => {
                if !self.ram_enabled || self.ram.is_empty() {
                    return Ok(()); //Err(String::from("Cartridge RAM write when not enabled"));
                }
                let mapped_addr = addr as usize - 0xA000 + self.ram_bank * 0x2000;
                self.ram[mapped_addr] = value;
            }
            _ => return Err(String::from("Invalid cartridge memory write")),
        };
        Ok(())
    }
}
