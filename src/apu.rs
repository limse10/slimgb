pub const REG_CH1_SWEEP: u16 = 0xFF10; // NR10
pub const REG_CH1_TIMER: u16 = 0xFF11; // NR11
pub const REG_CH1_VOL: u16 = 0xFF12; // NR12
pub const REG_CH1_LOW: u16 = 0xFF13; // NR13
pub const REG_CH1_CTL: u16 = 0xFF14; // NR14
pub const REG_CH2_TIMER: u16 = 0xFF16; // NR21
pub const REG_CH2_VOL: u16 = 0xFF17; // NR22
pub const REG_CH2_LOW: u16 = 0xFF18; // NR23
pub const REG_CH2_CTL: u16 = 0xFF19; // NR24
pub const REG_CH3_DAC: u16 = 0xFF1A; // NR30
pub const REG_CH3_TIMER: u16 = 0xFF1B; // NR31
pub const REG_CH3_VOL: u16 = 0xFF1C; // NR32
pub const REG_CH3_LOW: u16 = 0xFF1D; // NR33
pub const REG_CH3_CTL: u16 = 0xFF1E; // NR34
pub const REG_CH4_TIMER: u16 = 0xFF20; // NR41
pub const REG_CH4_VOL: u16 = 0xFF21; // NR42
pub const REG_CH4_FREQ: u16 = 0xFF22; // NR43
pub const REG_CH4_CTL: u16 = 0xFF23; // NR44
pub const REG_MASTER_VOL: u16 = 0xFF24; // NR50
pub const REG_PANNING: u16 = 0xFF25; // NR51
pub const REG_MASTER_ENABLE: u16 = 0xFF26; // NR52
pub const WAVE_RAM_START: u16 = 0xFF30;
pub const WAVE_RAM_END: u16 = 0xFF3F;

const DUTY_TABLE: [[u8; 8]; 4] = [
    [0, 1, 0, 0, 0, 0, 0, 0], // 12.5%
    [0, 1, 1, 0, 0, 0, 0, 0], // 25%
    [0, 1, 1, 1, 1, 0, 0, 0], // 50%
    [1, 0, 0, 1, 1, 1, 1, 1], // 75%
];

pub struct Apu {
    enabled: bool,

    ch1: SquareChannel,
    ch2: SquareChannel,
    ch3: WaveChannel,
    ch4: NoiseChannel,

    vol_left: u8,
    vol_right: u8,
    vin_left: bool,
    vin_right: bool,

    frame_seq_step: u8,
    frame_seq_timer: u16,
}

impl Apu {
    pub fn new() -> Self {
        Self {
            enabled: false,
            ch1: SquareChannel::new(true),
            ch2: SquareChannel::new(false),
            ch3: WaveChannel::new(),
            ch4: NoiseChannel::new(),
            vol_left: 0,
            vol_right: 0,
            vin_left: false,
            vin_right: false,
            frame_seq_step: 0,
            frame_seq_timer: 8192,
        }
    }
    pub fn step(&mut self, cycles: u8) {
        if !self.enabled {
            return;
        };

        self.ch1.step();
        self.ch2.step();
        self.frame_seq_timer -= cycles as u16;
        if self.frame_seq_timer == 0 {
            self.frame_seq_timer = 8192;
            self.clock_frame_sequencer();
        }
    }

    fn clock_frame_sequencer(&mut self) {
        match self.frame_seq_step {
            0 | 2 | 4 | 6 => {
                self.ch1.clock_length();
                self.ch2.clock_length();
            }
            7 => {
                self.ch1.clock_envelope();
                self.ch2.clock_envelope();
            }
            _ => {}
        }

        if self.frame_seq_step == 2 || self.frame_seq_step == 6 {
            self.ch1.clock_sweep();
        }

        self.frame_seq_step = (self.frame_seq_step + 1) & 7;
    }

    pub fn read(&mut self, addr: u16) -> u8 {
        match addr {
            REG_CH1_SWEEP..=REG_CH1_CTL => self.ch1.read(addr),
            REG_CH2_TIMER..=REG_CH2_CTL => self.ch2.read(addr),
            REG_CH3_DAC..=REG_CH3_CTL => self.ch3.read(addr),
            REG_CH4_TIMER..=REG_CH4_CTL => self.ch4.read(addr),
            REG_MASTER_VOL => {
                let vin_left = if self.vin_left { 1 << 7 } else { 0 };
                let vin_right = if self.vin_right { 1 << 3 } else { 0 };
                let vol_left = (self.vol_left & 0b111) << 4;
                let vol_right = self.vol_right & 0b111;
                vin_left | vol_left | vin_right | vol_right
            }
            REG_PANNING => {
                let ch4_left = if self.ch4.pan_left { 1 << 7 } else { 0 };
                let ch3_left = if self.ch3.pan_left { 1 << 6 } else { 0 };
                let ch2_left = if self.ch2.pan_left { 1 << 5 } else { 0 };
                let ch1_left = if self.ch1.pan_left { 1 << 4 } else { 0 };
                let ch4_right = if self.ch4.pan_right { 1 << 3 } else { 0 };
                let ch3_right = if self.ch3.pan_right { 1 << 2 } else { 0 };
                let ch2_right = if self.ch2.pan_right { 1 << 1 } else { 0 };
                let ch1_right = if self.ch1.pan_right { 1 << 0 } else { 0 };
                ch4_left | ch3_left | ch2_left | ch1_left | ch4_right | ch3_right | ch2_right | ch1_right
            }
            REG_MASTER_ENABLE => {
                let master_bit = if self.enabled { 1 << 7 } else { 0 };
                let ch4_on = if self.ch4.enabled { 1 << 3 } else { 0 };
                let ch3_on = if self.ch3.enabled { 1 << 2 } else { 0 };
                let ch2_on = if self.ch2.enabled { 1 << 1 } else { 0 };
                let ch1_on = if self.ch1.enabled { 1 << 0 } else { 0 };
                master_bit | ch4_on | ch3_on | ch2_on | ch1_on
            }
            WAVE_RAM_START..=WAVE_RAM_END => 0x00,
            _ => {
                println!("unknown apu read {:04x}", addr);
                0xFF
            }
        }
    }

    pub fn write(&mut self, addr: u16, value: u8) {
        match addr {
            REG_CH1_SWEEP..=REG_CH1_CTL => self.ch1.write(addr, value),
            REG_CH2_TIMER..=REG_CH2_CTL => self.ch2.write(addr, value),
            REG_CH3_DAC..=REG_CH3_CTL => self.ch3.write(addr, value),
            REG_CH4_TIMER..=REG_CH4_CTL => self.ch4.write(addr, value),
            REG_MASTER_VOL => {
                if get_bit(value, 1 << 7) {
                    self.vin_left = true;
                }
                if get_bit(value, 1 << 3) {
                    self.vin_right = true;
                }
                self.vol_left = (value >> 4) & 0b111;
                self.vol_right = value & 0b111;
            }
            REG_PANNING => {
                if get_bit(value, 1 << 7) {
                    self.ch4.pan_left = true;
                }
                if get_bit(value, 1 << 6) {
                    self.ch3.pan_left = true;
                }
                if get_bit(value, 1 << 5) {
                    self.ch2.pan_left = true;
                }
                if get_bit(value, 1 << 4) {
                    self.ch1.pan_left = true;
                }
                if get_bit(value, 1 << 3) {
                    self.ch4.pan_right = true;
                }
                if get_bit(value, 1 << 2) {
                    self.ch3.pan_right = true;
                }
                if get_bit(value, 1 << 1) {
                    self.ch2.pan_right = true;
                }
                if get_bit(value, 1 << 0) {
                    self.ch1.pan_right = true;
                }
            }
            REG_MASTER_ENABLE => self.enabled = get_bit(value, 1 << 7),
            WAVE_RAM_START..=WAVE_RAM_END => {}
            _ => {
                println!("unknown apu write {:04x} = {:02x}", addr, value);
            }
        }
    }

    pub fn mix(&mut self) -> (i16, i16) {
        let mut left = 0i16;
        let mut right = 0i16;

        if self.ch1.pan_left {
            left += self.ch1.output() as i16;
        }
        if self.ch2.pan_left {
            left += self.ch2.output() as i16;
        }
        if self.ch3.pan_left {
            left += self.ch3.output() as i16;
        }
        if self.ch4.pan_left {
            left += self.ch4.output() as i16;
        }

        if self.ch1.pan_right {
            right += self.ch1.output() as i16;
        }
        if self.ch2.pan_right {
            right += self.ch2.output() as i16;
        }
        if self.ch3.pan_right {
            right += self.ch3.output() as i16;
        }
        if self.ch4.pan_right {
            right += self.ch4.output() as i16;
        }

        left *= self.vol_left as i16;
        right *= self.vol_right as i16;

        (left, right)
    }
}

#[inline]
fn get_bit(v: u8, bit: u8) -> bool {
    v & bit != 0
}

pub struct Sweep {
    pace: u8,
    negate: bool,
    step: u8,
    timer: u8,
    shadow_freq: u16,
}

impl Sweep {
    pub fn new() -> Self {
        Self {
            pace: 0,
            negate: false,
            step: 0,
            timer: 0,
            shadow_freq: 0,
        }
    }

    fn calc_freq(&self) -> Option<u16> {
        if self.step == 0 {
            return Some(self.shadow_freq);
        }

        let delta = self.shadow_freq >> self.step;
        let new_freq = if self.negate {
            self.shadow_freq.wrapping_sub(delta)
        } else {
            self.shadow_freq.wrapping_add(delta)
        };

        if new_freq > 2047 { None } else { Some(new_freq) }
    }
}

struct Envelope {
    volume: u8,
    pace: u8,
    add: bool,
    timer: u8,
}

impl Envelope {
    pub fn new() -> Self {
        Self {
            volume: 0,
            pace: 0,
            add: false,
            timer: 0,
        }
    }

    fn clock(&mut self) {
        if self.pace == 0 {
            return;
        }

        if self.timer > 0 {
            self.timer -= 1;
            return;
        }

        self.timer = self.pace;

        if self.add {
            if self.volume < 15 {
                self.volume += 1;
            }
        } else {
            if self.volume > 0 {
                self.volume -= 1;
            }
        }
    }
}

pub struct SquareChannel {
    enabled: bool,
    duty: u8,
    duty_pos: u8,
    freq: u16,
    timer: u16,
    length: u8,
    length_enabled: bool,
    pan_left: bool,
    pan_right: bool,
    envelope: Envelope,
    sweep: Option<Sweep>,
}

impl SquareChannel {
    pub fn new(has_sweep: bool) -> Self {
        Self {
            enabled: false,
            duty: 0,
            duty_pos: 0,
            freq: 0,
            timer: 0,
            length: 0,
            length_enabled: false,
            envelope: Envelope::new(),
            sweep: if has_sweep { Some(Sweep::new()) } else { None },
            pan_left: true,
            pan_right: true,
        }
    }
    pub fn read(&mut self, addr: u16) -> u8 {
        match addr {
            REG_CH1_SWEEP => {
                if let Some(sweep) = &self.sweep {
                    let pace = (sweep.pace & 0b111) << 4;
                    let direction = if sweep.negate { 1 << 3 } else { 0 };
                    let step = sweep.step & 0b111;
                    pace | direction | step
                } else {
                    unreachable!()
                }
            }
            REG_CH1_TIMER | REG_CH2_TIMER => {
                let wave_duty = (self.duty & 0b11) << 6;
                let length = self.length & 0b111111;
                wave_duty | length
            }
            REG_CH1_VOL | REG_CH2_VOL => {
                let vol = (self.envelope.volume & 0b1111) << 4;
                let env_dir = if self.envelope.add { 1 << 3 } else { 0 };
                let pace = self.envelope.pace & 0b111;
                vol | env_dir | pace
            }
            REG_CH1_LOW | REG_CH2_LOW => 0x00,
            REG_CH1_CTL | REG_CH2_CTL => {
                if self.length_enabled {
                    0x40
                } else {
                    0x00
                }
            }
            _ => unreachable!(),
        }
    }
    pub fn write(&mut self, addr: u16, value: u8) {
        match addr {
            REG_CH1_SWEEP => {
                if let Some(sweep) = self.sweep.as_mut() {
                    sweep.pace = (value >> 4) & 0b111;
                    sweep.negate = get_bit(value, 1 << 3);
                    sweep.step = value & 0b111;
                } else {
                    unreachable!()
                }
            }
            REG_CH1_TIMER | REG_CH2_TIMER => {
                self.duty = (value >> 6) & 0b11;
                self.length = value & 0b111111;
            }
            REG_CH1_VOL | REG_CH2_VOL => {
                self.envelope.volume = (value >> 4) & 0b1111;
                self.envelope.add = get_bit(value, 1 << 3);
                self.envelope.pace = value & 0b111;
            }
            REG_CH1_LOW | REG_CH2_LOW => {
                self.freq = (self.freq & 0xFF00) | value as u16;
            }
            REG_CH1_CTL | REG_CH2_CTL => {
                if get_bit(value, 1 << 7) {
                    self.trigger();
                }

                self.length_enabled = get_bit(value, 1 << 6);
                self.freq = (self.freq & 0x00FF) | (((value & 0b111) as u16) << 8);
            }
            _ => unreachable!(),
        };
    }

    pub fn step(&mut self) {
        if !self.enabled {
            return;
        }

        if self.timer > 0 {
            self.timer -= 1;
        } else {
            self.timer = (2048 - self.freq) * 4;
            self.duty_pos = (self.duty_pos + 1) & 7;
        }
    }

    pub fn clock_envelope(&mut self) {
        self.envelope.clock()
    }

    pub fn clock_sweep(&mut self) {
        let Some(sweep) = &mut self.sweep else {
            return;
        };

        if sweep.pace == 0 {
            return;
        }

        if sweep.timer > 0 {
            sweep.timer -= 1;
            return;
        }

        sweep.timer = sweep.pace;

        if sweep.step == 0 {
            return;
        }

        if let Some(new_freq) = sweep.calc_freq() {
            sweep.shadow_freq = new_freq;
            self.freq = new_freq;

            // Second overflow check
            if sweep.calc_freq().is_none() {
                self.enabled = false;
            }
        } else {
            self.enabled = false;
        }
    }

    pub fn clock_length(&mut self) {
        if !self.length_enabled || !self.enabled {
            return;
        }

        if self.length > 0 {
            self.length -= 1;
            if self.length == 0 {
                self.enabled = false;
            }
        }
    }

    pub fn output(&self) -> u8 {
        if !self.enabled || self.envelope.volume == 0 {
            0
        } else {
            DUTY_TABLE[self.duty as usize][self.duty_pos as usize] * self.envelope.volume
        }
    }

    fn trigger(&mut self) {
        self.enabled = true;

        self.timer = (2048 - self.freq) * 4;
        self.duty_pos = 0;

        self.envelope.timer = self.envelope.pace;

        if let Some(sweep) = &mut self.sweep {
            sweep.shadow_freq = self.freq;
            sweep.timer = if sweep.pace == 0 { 8 } else { sweep.pace };

            if sweep.step != 0 && sweep.calc_freq().is_none() {
                self.enabled = false;
            }
        }
    }
}

pub struct WaveChannel {
    enabled: bool,
    pan_left: bool,
    pan_right: bool,
}

impl WaveChannel {
    pub fn new() -> Self {
        Self {
            enabled: false,
            pan_left: true,
            pan_right: true,
        }
    }
    pub fn read(&mut self, addr: u16) -> u8 {
        match addr {
            REG_CH3_DAC => {}
            REG_CH3_VOL => {}
            REG_CH3_LOW => {}
            REG_CH3_TIMER => {}
            REG_CH3_CTL => {}
            _ => unreachable!(),
        };
        0x00
    }
    pub fn write(&mut self, addr: u16, _value: u8) {
        match addr {
            REG_CH3_DAC => {}
            REG_CH3_TIMER => {}
            REG_CH3_VOL => {}
            REG_CH3_LOW => {}
            REG_CH3_CTL => {}
            _ => unreachable!(),
        };
    }

    pub fn output(&self) -> u8 {
        0
    }
}

pub struct NoiseChannel {
    enabled: bool,
    pan_left: bool,
    pan_right: bool,
}

impl NoiseChannel {
    pub fn new() -> Self {
        Self {
            enabled: false,
            pan_left: true,
            pan_right: true,
        }
    }

    pub fn read(&mut self, addr: u16) -> u8 {
        match addr {
            REG_CH4_TIMER => {}
            REG_CH4_VOL => {}
            REG_CH4_FREQ => {}
            REG_CH4_CTL => {}
            _ => unreachable!(),
        };
        0x00
    }
    pub fn write(&mut self, addr: u16, _value: u8) {
        match addr {
            REG_CH4_TIMER => {}
            REG_CH4_VOL => {}
            REG_CH4_FREQ => {}
            REG_CH4_CTL => {}
            _ => unreachable!(),
        };
    }

    pub fn output(&self) -> u8 {
        0
    }
}
