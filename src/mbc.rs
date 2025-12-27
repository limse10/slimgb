use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub trait Mbc {
    fn read_rom(&mut self, addr: u16) -> u8;
    fn write_rom(&mut self, addr: u16, value: u8);

    fn read_ram(&mut self, addr: u16) -> u8;
    fn write_ram(&mut self, addr: u16, value: u8);
}

pub struct NoMbc {
    rom: Vec<u8>,
}

impl NoMbc {
    pub fn new(rom: Vec<u8>) -> Self {
        Self { rom }
    }
}

impl Mbc for NoMbc {
    fn read_rom(&mut self, addr: u16) -> u8 {
        self.rom[addr as usize]
    }

    fn write_rom(&mut self, _addr: u16, _value: u8) {}

    fn read_ram(&mut self, _addr: u16) -> u8 {
        0xFF
    }

    fn write_ram(&mut self, _addr: u16, _value: u8) {}
}

pub struct Mbc1 {
    rom: Vec<u8>,
    ram: Vec<u8>,

    rom_bank_low5: u8,  // bits 0–4
    rom_bank_high2: u8, // bits 5–6
    ram_bank: u8,
    ram_enabled: bool,
    banking_mode: u8, // 0 = ROM, 1 = RAM
}

impl Mbc1 {
    pub fn new(rom: Vec<u8>, ram_size: usize) -> Self {
        Self {
            rom,
            ram: vec![0xFF; ram_size],
            rom_bank_low5: 1,
            rom_bank_high2: 0,
            ram_bank: 0,
            ram_enabled: false,
            banking_mode: 0,
        }
    }

    fn rom_bank(&self) -> usize {
        let mut bank = self.rom_bank_low5 | (self.rom_bank_high2 << 5);
        if bank == 0 {
            bank = 1;
        }
        bank as usize
    }
}

impl Mbc for Mbc1 {
    fn read_rom(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x3FFF => {
                let bank = if self.banking_mode == 0 { 0 } else { (self.rom_bank_high2 << 5) as usize };
                self.rom[bank * 0x4000 + addr as usize]
            }
            0x4000..=0x7FFF => {
                let bank = self.rom_bank();
                self.rom[bank * 0x4000 + (addr as usize - 0x4000)]
            }
            _ => 0xFF,
        }
    }
    fn write_rom(&mut self, addr: u16, value: u8) {
        match addr {
            0x0000..=0x1FFF => {
                self.ram_enabled = (value & 0x0F) == 0x0A;
            }
            0x2000..=0x3FFF => {
                self.rom_bank_low5 = value & 0x1F;
                if self.rom_bank_low5 == 0 {
                    self.rom_bank_low5 = 1;
                }
            }
            0x4000..=0x5FFF => {
                self.rom_bank_high2 = value & 0x03;
                self.ram_bank = value & 0x03;
            }
            0x6000..=0x7FFF => {
                self.banking_mode = value & 0x01;
            }
            _ => {}
        }
    }
    fn read_ram(&mut self, addr: u16) -> u8 {
        if !self.ram_enabled || self.ram.is_empty() {
            return 0xFF;
        }

        let bank = if self.banking_mode == 0 { 0 } else { self.ram_bank as usize };

        self.ram[bank * 0x2000 + (addr as usize - 0xA000)]
    }

    fn write_ram(&mut self, addr: u16, value: u8) {
        if !self.ram_enabled || self.ram.is_empty() {
            return;
        }

        let bank = if self.banking_mode == 0 { 0 } else { self.ram_bank as usize };

        self.ram[bank * 0x2000 + (addr as usize - 0xA000)] = value;
    }
}

pub struct Mbc2 {
    rom: Vec<u8>,
    ram: [u8; 512],
    rom_bank: u8,
    ram_enabled: bool,
}

impl Mbc2 {
    pub fn new(rom: Vec<u8>) -> Self {
        Self {
            rom,
            ram: [0x0F; 512],
            rom_bank: 1,
            ram_enabled: false,
        }
    }
}

impl Mbc for Mbc2 {
    fn read_rom(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x3FFF => self.rom[addr as usize],
            0x4000..=0x7FFF => {
                let bank = self.rom_bank as usize;
                self.rom[bank * 0x4000 + (addr as usize - 0x4000)]
            }
            _ => 0xFF,
        }
    }

    fn write_rom(&mut self, addr: u16, value: u8) {
        if addr & 0x0100 == 0 {
            self.ram_enabled = (value & 0x0F) == 0x0A;
        } else {
            self.rom_bank = value & 0x0F;
            if self.rom_bank == 0 {
                self.rom_bank = 1;
            }
        }
    }

    fn read_ram(&mut self, addr: u16) -> u8 {
        if !self.ram_enabled {
            return 0xFF;
        }
        self.ram[(addr as usize - 0xA000) & 0x1FF] | 0xF0
    }

    fn write_ram(&mut self, addr: u16, value: u8) {
        if self.ram_enabled {
            self.ram[(addr as usize - 0xA000) & 0x1FF] = value & 0x0F;
        }
    }
}

#[derive(Clone)]
struct Rtc {
    // internal running clock
    seconds: u8,
    minutes: u8,
    hours: u8,
    days: u16, // 0–511

    halt: bool,
    overflow: bool,

    last_unix: u64,

    // latched copy
    latched: Option<RtcLatched>,
}

#[derive(Clone)]
struct RtcLatched {
    seconds: u8,
    minutes: u8,
    hours: u8,
    days: u16,
    halt: bool,
    overflow: bool,
}

impl Rtc {
    fn new() -> Self {
        let now = current_unix();
        Self {
            seconds: 0,
            minutes: 0,
            hours: 0,
            days: 0,
            halt: false,
            overflow: false,
            last_unix: now,
            latched: None,
        }
    }

    fn tick(&mut self) {
        if self.halt {
            self.last_unix = current_unix();
            return;
        }

        let now = current_unix();
        let elapsed = now.saturating_sub(self.last_unix);
        self.last_unix = now;

        self.add_seconds(elapsed);
    }

    fn add_seconds(&mut self, secs: u64) {
        if secs == 0 {
            return;
        }

        let total = self.seconds as u64 + self.minutes as u64 * 60 + self.hours as u64 * 3600 + self.days as u64 * 86400 + secs;

        let days = (total / 86400) % 512;
        let rem = total % 86400;

        self.days = days as u16;
        self.hours = (rem / 3600) as u8;
        self.minutes = ((rem % 3600) / 60) as u8;
        self.seconds = (rem % 60) as u8;

        if total / 86400 >= 512 {
            self.overflow = true;
        }
    }

    fn latch(&mut self) {
        self.tick();
        self.latched = Some(RtcLatched {
            seconds: self.seconds,
            minutes: self.minutes,
            hours: self.hours,
            days: self.days,
            halt: self.halt,
            overflow: self.overflow,
        });
    }
}

fn current_unix() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or(Duration::ZERO).as_secs()
}

pub struct Mbc3 {
    rom: Vec<u8>,
    ram: Vec<u8>,

    rom_bank: u8,   // 1–127
    ram_or_rtc: u8, // 0–3 RAM, 8–C RTC
    ram_enabled: bool,

    latch_pending: bool,

    rtc: Rtc,
}

impl Mbc3 {
    pub fn new(rom: Vec<u8>, ram_size: usize) -> Self {
        Self {
            rom,
            ram: vec![0xFF; ram_size],
            rom_bank: 1,
            ram_or_rtc: 0,
            ram_enabled: false,
            latch_pending: false,
            rtc: Rtc::new(),
        }
    }
}

impl Mbc for Mbc3 {
    fn read_rom(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x3FFF => self.rom[addr as usize],
            0x4000..=0x7FFF => {
                let bank = self.rom_bank as usize;
                let offset = bank * 0x4000 + (addr as usize - 0x4000);
                self.rom[offset]
            }
            _ => 0xFF,
        }
    }

    fn write_rom(&mut self, addr: u16, value: u8) {
        match addr {
            // RAM enable
            0x0000..=0x1FFF => {
                self.ram_enabled = (value & 0x0F) == 0x0A;
            }

            // ROM bank select
            0x2000..=0x3FFF => {
                let bank = value & 0x7F;
                self.rom_bank = if bank == 0 { 1 } else { bank };
            }

            // RAM bank or RTC select
            0x4000..=0x5FFF => {
                self.ram_or_rtc = value;
            }

            // RTC latch
            0x6000..=0x7FFF => {
                if self.latch_pending && value == 1 {
                    self.rtc.latch();
                }
                self.latch_pending = value == 0;
            }

            _ => {}
        }
    }

    fn read_ram(&mut self, addr: u16) -> u8 {
        if !self.ram_enabled {
            return 0xFF;
        }

        match self.ram_or_rtc {
            // RAM banks
            0x00..=0x03 => {
                if self.ram.is_empty() {
                    return 0xFF;
                }
                let bank = self.ram_or_rtc as usize;
                let offset = bank * 0x2000 + (addr as usize - 0xA000);
                self.ram[offset]
            }

            // RTC registers
            0x08 => {
                self.rtc.tick();
                self.rtc.latched.as_ref().map_or(0xFF, |r| r.seconds)
            }
            0x09 => {
                self.rtc.tick();
                self.rtc.latched.as_ref().map_or(0xFF, |r| r.minutes)
            }
            0x0A => {
                self.rtc.tick();
                self.rtc.latched.as_ref().map_or(0xFF, |r| r.hours)
            }
            0x0B => {
                self.rtc.tick();
                self.rtc.latched.as_ref().map_or(0xFF, |r| (r.days & 0xFF) as u8)
            }
            0x0C => {
                self.rtc.tick();
                self.rtc
                    .latched
                    .as_ref()
                    .map_or(0xFF, |r| ((r.days >> 8) as u8 & 1) | ((r.halt as u8) << 6) | ((r.overflow as u8) << 7))
            }

            _ => 0xFF,
        }
    }

    fn write_ram(&mut self, addr: u16, value: u8) {
        if !self.ram_enabled {
            return;
        }

        match self.ram_or_rtc {
            // RAM
            0x00..=0x03 => {
                if self.ram.is_empty() {
                    return;
                }
                let bank = self.ram_or_rtc as usize;
                let offset = bank * 0x2000 + (addr as usize - 0xA000);
                self.ram[offset] = value;
            }

            // RTC
            0x08 => self.rtc.seconds = value % 60,
            0x09 => self.rtc.minutes = value % 60,
            0x0A => self.rtc.hours = value % 24,
            0x0B => {
                self.rtc.days = (self.rtc.days & 0x100) | value as u16;
            }
            0x0C => {
                self.rtc.days = (self.rtc.days & 0xFF) | ((value as u16 & 1) << 8);
                self.rtc.halt = value & 0x40 != 0;
                if value & 0x80 == 0 {
                    self.rtc.overflow = false;
                }
            }

            _ => {}
        }
    }
}

pub struct Mbc5 {
    rom: Vec<u8>,
    ram: Vec<u8>,

    rom_bank: u16, // 9-bit, 0..=511
    ram_bank: u8,  // 0..=15
    ram_enabled: bool,
}

impl Mbc5 {
    pub fn new(rom: Vec<u8>, ram_size: usize) -> Self {
        Self {
            rom,
            ram: vec![0xFF; ram_size],
            rom_bank: 1,
            ram_bank: 0,
            ram_enabled: false,
        }
    }
}

impl Mbc for Mbc5 {
    fn read_rom(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x3FFF => self.rom[addr as usize],
            0x4000..=0x7FFF => {
                let bank = self.rom_bank as usize;
                let offset = bank * 0x4000 + (addr as usize - 0x4000);
                if offset < self.rom.len() { self.rom[offset] } else { 0xFF }
            }
            _ => 0xFF,
        }
    }

    fn write_rom(&mut self, addr: u16, value: u8) {
        match addr {
            // RAM enable
            0x0000..=0x1FFF => {
                self.ram_enabled = (value & 0x0F) == 0x0A;
            }

            // ROM bank lower 8 bits
            0x2000..=0x2FFF => {
                self.rom_bank = (self.rom_bank & 0x100) | (value as u16);
                if self.rom_bank == 0 {
                    self.rom_bank = 1;
                }
            }

            // ROM bank 9th bit
            0x3000..=0x3FFF => {
                self.rom_bank = (self.rom_bank & 0xFF) | (((value as u16) & 1) << 8);
                if self.rom_bank == 0 {
                    self.rom_bank = 1;
                }
            }

            // RAM bank select
            0x4000..=0x5FFF => {
                self.ram_bank = value & 0x0F;
            }

            _ => {}
        }
    }

    fn read_ram(&mut self, addr: u16) -> u8 {
        if !self.ram_enabled || self.ram.is_empty() {
            return 0xFF;
        }
        let bank = self.ram_bank as usize;
        let offset = bank * 0x2000 + (addr as usize - 0xA000);
        if offset < self.ram.len() { self.ram[offset] } else { 0xFF }
    }

    fn write_ram(&mut self, addr: u16, value: u8) {
        if !self.ram_enabled || self.ram.is_empty() {
            return;
        }
        let bank = self.ram_bank as usize;
        let offset = bank * 0x2000 + (addr as usize - 0xA000);
        if offset < self.ram.len() {
            self.ram[offset] = value;
        }
    }
}
