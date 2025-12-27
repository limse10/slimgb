pub const VBLANK_INTERRUPT_BIT: u8 = 1 << 0;
pub const VBLANK_INTERRUPT_VEC: u16 = 0x40;
pub const STAT_INTERRUPT_BIT: u8 = 1 << 1;
pub const STAT_INTERRUPT_VEC: u16 = 0x48;
pub const TIMER_INTERRUPT_BIT: u8 = 1 << 2;
pub const TIMER_INTERRUPT_VEC: u16 = 0x50;
pub const SERIAL_INTERRUPT_BIT: u8 = 1 << 3;
pub const SERIAL_INTERRUPT_VEC: u16 = 0x58;
pub const JOYPAD_INTERRUPT_BIT: u8 = 1 << 4;
pub const JOYPAD_INTERRUPT_VEC: u16 = 0x60;

pub enum InterruptType {
    VBlank,
    Stat,
    Timer,
    // Serial,
    Joypad,
}

pub fn request_interrupt(iflag: &mut u8, interrupt_type: InterruptType) {
    match interrupt_type {
        InterruptType::VBlank => *iflag |= VBLANK_INTERRUPT_BIT,
        InterruptType::Stat => *iflag |= STAT_INTERRUPT_BIT,
        InterruptType::Timer => *iflag |= TIMER_INTERRUPT_BIT,
        // InterruptType::Serial => *iflag |= SERIAL_INTERRUPT_BIT,
        InterruptType::Joypad => *iflag |= JOYPAD_INTERRUPT_BIT,
    };
}
