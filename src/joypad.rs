use crate::interrupts::{InterruptType, request_interrupt};

#[derive(Debug)]
pub struct Joypad {
    select_buttons: bool,
    select_directions: bool,
    right: bool,
    left: bool,
    up: bool,
    down: bool,
    a: bool,
    b: bool,
    start: bool,
    select: bool,
    last_state: u8,
}

pub enum Button {
    Left,
    Right,
    Up,
    Down,
    Start,
    Select,
    A,
    B,
}

impl Joypad {
    pub fn new() -> Self {
        Self {
            select_buttons: false,
            select_directions: false,
            right: false,
            left: false,
            up: false,
            down: false,
            a: false,
            b: false,
            start: false,
            select: false,
            last_state: 0xff,
        }
    }

    pub fn write(&mut self, value: u8) -> Result<(), String> {
        self.select_buttons = (value & 0x20) == 0;
        self.select_directions = (value & 0x10) == 0;
        Ok(())
    }

    pub fn read(&mut self, iflag: &mut u8) -> u8 {
        let mut result = 0xC0;

        // selection bits (1 = not selected)
        if !self.select_buttons {
            result |= 0x20;
        }
        if !self.select_directions {
            result |= 0x10;
        }

        let mut buttons = 0x0F;

        if self.select_directions {
            if self.right {
                buttons &= !0x01;
            }
            if self.left {
                buttons &= !0x02;
            }
            if self.up {
                buttons &= !0x04;
            }
            if self.down {
                buttons &= !0x08;
            }
        }

        if self.select_buttons {
            if self.a {
                buttons &= !0x01;
            }
            if self.b {
                buttons &= !0x02;
            }
            if self.select {
                buttons &= !0x04;
            }
            if self.start {
                buttons &= !0x08;
            }
        }

        let state = buttons;

        if (self.last_state & !state) != 0 {
            request_interrupt(iflag, InterruptType::Joypad);
        }

        self.last_state = state;
        result | buttons
    }
    pub fn set_button(&mut self, button: Button, pressed: bool) {
        match button {
            Button::A => self.a = pressed,
            Button::B => self.b = pressed,
            Button::Select => self.select = pressed,
            Button::Start => self.start = pressed,
            Button::Right => self.right = pressed,
            Button::Left => self.left = pressed,
            Button::Up => self.up = pressed,
            Button::Down => self.down = pressed,
        }
    }
}
