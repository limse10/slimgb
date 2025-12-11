pub trait Bus {
    fn read8(&mut self, addr: u16) -> Result<u8, String>;
    fn write8(&mut self, addr: u16, value: u8) -> Result<(), String>;
}
