use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::Canvas;
use sdl2::ttf::{Font, Sdl2TtfContext};
use sdl2::video::Window;

use crate::cpu::{Cpu, CpuState};
use crate::ppu::{Ppu, PpuMode};

pub enum DebuggerMode {
    Step,
    Run,
}

pub struct Debugger<'a> {
    pub canvas: Canvas<Window>,
    pub font: Font<'a, 'a>,
    pub mode: DebuggerMode,
    pub step_requested: bool,
}

impl<'a> Debugger<'a> {
    pub fn new(sdl_context: &sdl2::Sdl, ttf_context: &'a Sdl2TtfContext) -> Result<Debugger<'a>, String> {
        let video_subsystem = sdl_context.video()?;

        let window = video_subsystem.window("RGB Debugger", 800, 600).position_centered().build().unwrap();

        let canvas = window.into_canvas().build().unwrap();
        let font = ttf_context.load_font("fonts/monospace.ttf", 16)?;

        Ok(Debugger {
            canvas,
            font,
            mode: DebuggerMode::Step,
            step_requested: false,
        })
    }

    /// Draw CPU registers and flags
    pub fn draw_cpu_state(&mut self, cpu: &Cpu) {
        self.canvas.set_draw_color(Color::RGB(0, 0, 0));

        let reg_text = format!(
            "A:{:02X} F:{:02X}\nB:{:02X} C:{:02X}\nD:{:02X} E:{:02X}\nH:{:02X} L:{:02X}\nPC:{:04X} SP:{:04X}\nFlags: Z{} N{} H{} C{}\nIME {:?}\n{}",
            cpu.a,
            cpu.f,
            cpu.b,
            cpu.c,
            cpu.d,
            cpu.e,
            cpu.h,
            cpu.l,
            cpu.pc,
            cpu.sp,
            cpu.flag_z() as u8,
            cpu.flag_n() as u8,
            cpu.flag_h() as u8,
            cpu.flag_c() as u8,
            cpu.ime,
            match cpu.state {
                CpuState::Running => "Running",
                CpuState::Halted => "Halted",
            }
        );

        let texture_creator = self.canvas.texture_creator();
        let mut y_offset = 10;

        for line in reg_text.lines() {
            let surface = self.font.render(line).blended(Color::RGB(255, 255, 255)).unwrap();
            let texture = texture_creator.create_texture_from_surface(&surface).unwrap();

            let width = surface.width();
            let height = surface.height();
            self.canvas.copy(&texture, None, Some(Rect::new(10, y_offset, width, height))).unwrap();

            y_offset += height as i32;
        }
    }

    /// Draw PPU registers and flags
    pub fn draw_ppu_state(&mut self, ppu: &Ppu, oam_cycles_left: u16) {
        self.canvas.set_draw_color(Color::RGB(0, 0, 0));

        let reg_text = format!(
            "LCDC:{:02X}\nSTAT:{:02X}\nSCY:{:02X} SCX:{:02X}\nLY:{:02X} LYC:{:02X}\nWY:{:02X} WX:{:02X}\nBGP:{:02X}\nOBP0:{:02X} OBP1:{:02X}\nOAM_DMA:{}\n{}",
            ppu.lcdc,
            ppu.stat,
            ppu.scy,
            ppu.scx,
            ppu.ly,
            ppu.lyc,
            ppu.wy,
            ppu.wx,
            ppu.bgp,
            ppu.obp0,
            ppu.obp1,
            oam_cycles_left,
            match ppu.mode {
                PpuMode::HBlank => "HBlank",
                PpuMode::VBlank => "VBlank",
                PpuMode::OamScan => "OAM Scan",
                PpuMode::DrawingPixels => "Draw",
            },
        );

        let texture_creator = self.canvas.texture_creator();
        let mut y_offset = 280;

        for line in reg_text.lines() {
            let surface = self.font.render(line).blended(Color::RGB(255, 255, 255)).unwrap();
            let texture = texture_creator.create_texture_from_surface(&surface).unwrap();

            let width = surface.width();
            let height = surface.height();
            self.canvas.copy(&texture, None, Some(Rect::new(10, y_offset, width, height))).unwrap();

            y_offset += height as i32;
        }
    }

    pub fn handle_events(&mut self, event_pump: &mut sdl2::EventPump) -> bool {
        for event in event_pump.poll_iter() {
            match event {
                sdl2::event::Event::Quit { .. } => return true,
                sdl2::event::Event::KeyDown { keycode: Some(k), .. } => match k {
                    Keycode::Escape => return true,
                    Keycode::Space => {
                        self.mode = DebuggerMode::Step;
                        self.step_requested = true; // request a single step
                    }
                    Keycode::R => {
                        self.mode = DebuggerMode::Run;
                    }
                    Keycode::P => {
                        self.mode = DebuggerMode::Step; // optional pause key
                    }
                    _ => {}
                },
                _ => {}
            }
        }
        false
    }

    pub fn is_run_mode(&self) -> bool {
        matches!(self.mode, DebuggerMode::Run)
    }

    pub fn is_step_mode(&self) -> bool {
        matches!(self.mode, DebuggerMode::Step)
    }

    /// Present canvas and sleep a bit
    pub fn present(&mut self) {
        self.canvas.present();
    }

    pub fn draw_memory_region(&mut self, label: &str, mem: &[(u16, u8)], start_x: i32, start_y: i32) {
        let texture_creator = self.canvas.texture_creator();
        let mut y_offset = start_y;

        let mut lines = Vec::new();
        let mut line = String::new();

        for (i, (addr, value)) in mem.iter().enumerate() {
            if i % 8 == 0 {
                if !line.is_empty() {
                    lines.push(line.clone());
                }
                line = format!("{:04X}: {:02X} ", addr, value);
            } else {
                line.push_str(&format!("{:02X} ", value));
            }
        }
        if !line.is_empty() {
            lines.push(line);
        }

        // Draw label
        let surface = self.font.render(label).blended(sdl2::pixels::Color::RGB(255, 255, 0)).unwrap();
        let texture = texture_creator.create_texture_from_surface(&surface).unwrap();
        self.canvas.copy(&texture, None, Some(Rect::new(start_x, y_offset, surface.width(), surface.height()))).unwrap();
        y_offset += surface.height() as i32 + 2;

        for line in lines {
            let surface = self.font.render(&line).blended(sdl2::pixels::Color::RGB(255, 255, 255)).unwrap();
            let texture = texture_creator.create_texture_from_surface(&surface).unwrap();
            self.canvas.copy(&texture, None, Some(Rect::new(start_x, y_offset, surface.width(), surface.height()))).unwrap();
            y_offset += surface.height() as i32 + 1;
        }
    }
}
