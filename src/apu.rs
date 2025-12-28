pub struct Apu {}

impl Apu {
    pub fn new() -> Self {
        Self {}
    }
    pub fn step(&mut self, _cycles: u8) {}

    pub fn read(&mut self, _addr: u16) -> u8 {
        0xFF
    }
    pub fn write(&mut self, _addr: u16, _value: u8) {}

    pub fn mix(&mut self) -> (i16, i16) {
        (0, 0)
    }
}
