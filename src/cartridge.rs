use crate::bus::Bus;
use std::fs::File;
use std::io::Read;

pub struct Cartridge {
    pub rom: Vec<u8>,
    pub ram: Vec<u8>,

    pub rom_bank: usize,
    pub ram_bank: usize,
    pub ram_enabled: bool,
}

impl Cartridge {
    pub fn new(path: &str) -> Result<Self, String> {
        let mut file = File::open(path).map_err(|e| format!("Failed to open ROM {}: {}", path, e))?;
        let mut rom = Vec::new();
        file.read_to_end(&mut rom).map_err(|e| format!("Failed to read ROM {}: {}", path, e))?;

        let _nintendo_logo = &rom[0x104..=0x133];
        let _cgb_flag = rom[0x143];
        let _sgb_flag = rom[0x146];
        let _cartridge_type = rom[0x147];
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
            rom_bank: 1,
            ram_bank: 0,
            ram_enabled: false,
        })
    }

    pub fn title(&self) -> String {
        let title_bytes = &self.rom[0x134..=0x143].split(|b| *b == 0x00).next().unwrap();
        String::from_utf8_lossy(title_bytes).to_string()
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
        println!("rom write?? {:x}, {:x}", addr, value);
        match addr {
            0x0000..=0x3FFF => self.rom[addr as usize] = value,
            0x4000..=0x7FFF => {
                let mapped_addr = addr as usize - 0x4000 + self.rom_bank * 0x4000;
                self.rom[mapped_addr] = value;
            }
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
