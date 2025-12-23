use sdl2::pixels::PixelFormatEnum;
use sdl2::render::Canvas;
use sdl2::render::Texture;
use sdl2::video::Window;

const DMG_COLORS: [[u8; 3]; 4] = [
    [224, 248, 208], // white
    [136, 192, 112], // light gray
    [52, 104, 86],   // dark gray
    [8, 24, 32],     // black
];

pub struct Display {
    pub canvas: Canvas<Window>,
    texture: Texture<'static>,
    pixels: [u8; 160 * 144 * 3],
}

impl Display {
    pub fn new(sdl_context: &sdl2::Sdl) -> Result<Display, String> {
        let video_subsystem = sdl_context.video()?;
        let window = video_subsystem.window("RGB Display", 160 * 4, 144 * 4).position_centered().borderless().build().unwrap();

        let canvas = window.into_canvas().present_vsync().build().unwrap();
        let texture_creator = canvas.texture_creator();
        let texture = texture_creator.create_texture_streaming(PixelFormatEnum::RGB24, 160, 144).map_err(|e| e.to_string())?;

        let texture = unsafe { std::mem::transmute::<Texture<'_>, Texture<'static>>(texture) };

        Ok(Self {
            canvas,
            texture,
            pixels: [0; 160 * 144 * 3],
        })
    }

    pub fn draw(&mut self, frame_buf: &[[u8; 160]; 144]) {
        for (y, row) in frame_buf.iter().enumerate() {
            let base = y * 160 * 3;
            for (x, &color_idx) in row.iter().enumerate() {
                let offset = base + x * 3;
                let color = DMG_COLORS[color_idx as usize];
                self.pixels[offset] = color[0];
                self.pixels[offset + 1] = color[1];
                self.pixels[offset + 2] = color[2];
            }
        }

        self.texture.update(None, &self.pixels, 160 * 3).unwrap();

        self.canvas.clear();
        self.canvas.copy(&self.texture, None, None).unwrap();
        self.canvas.present();
    }
}
