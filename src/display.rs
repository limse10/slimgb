use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::Canvas;
use sdl2::ttf::{Font, Sdl2TtfContext};
use sdl2::video::Window;
use std::time::Duration;

pub struct Display<'a> {
    pub canvas: Canvas<Window>,
    pub font: Font<'a, 'a>,
}

impl<'a> Display<'a> {
    pub fn new(sdl_context: &sdl2::Sdl, ttf_context: &'a Sdl2TtfContext) -> Result<Display<'a>, String> {
        let video_subsystem = sdl_context.video()?;

        let window = video_subsystem.window("RGB Display", 800, 600).position_centered().borderless().build().unwrap();

        let canvas = window.into_canvas().build().unwrap();
        let font = ttf_context.load_font("fonts/monospace.ttf", 16)?;

        Ok(Display { canvas, font })
    }

    pub fn draw(&mut self) {
        self.canvas.set_draw_color(Color::RGB(0, 0, 0));
        self.canvas.clear();

        let text = String::from("hello\nworld");

        let texture_creator = self.canvas.texture_creator();
        let mut y_offset = 10;

        for line in text.lines() {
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
                    _ => {}
                },
                _ => {}
            }
        }
        false
    }

    /// Present canvas and sleep a bit
    pub fn present(&mut self) {
        self.canvas.present();
        std::thread::sleep(Duration::from_millis(16)); // ~60 FPS
    }
}
