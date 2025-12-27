use crate::{
    display::DMG_COLORS,
    interrupts::{InterruptType, request_interrupt},
};

const LCDC_REG: u16 = 0xFF40;
const STAT_REG: u16 = 0xFF41;
const SCY_REG: u16 = 0xFF42;
const SCX_REG: u16 = 0xFF43;
const LY_REG: u16 = 0xFF44;
const LYC_REG: u16 = 0xFF45;
const WY_REG: u16 = 0xFF4A;
const WX_REG: u16 = 0xFF4B;
const BGP_REG: u16 = 0xFF47;
const OBP0_REG: u16 = 0xFF48;
const OBP1_REG: u16 = 0xFF49;
pub const REG_OAM_DMA: u16 = 0xFF46;
pub const REG_VBK: u16 = 0xFF4F;
pub const REG_BCPS: u16 = 0xFF68;
pub const REG_BCPD: u16 = 0xFF69;
pub const REG_OCPS: u16 = 0xFF6A;
pub const REG_OCPD: u16 = 0xFF6B;
pub const REG_OPRI: u16 = 0xFF6C;

const LCDC_LCD_ENABLE: u8 = 1 << 7;
const LCDC_WINDOW_TILEMAP: u8 = 1 << 6;
const LCDC_WINDOW_ENABLE: u8 = 1 << 5;
const LCDC_BG_TILE_DATA: u8 = 1 << 4;
const LCDC_BG_TILEMAP: u8 = 1 << 3;
const LCDC_OBJ_SIZE: u8 = 1 << 2;
const LCDC_OBJ_ENABLE: u8 = 1 << 1;
const LCDC_BG_ENABLE: u8 = 1 << 0;

const STAT_LYC_INT: u8 = 1 << 6;
const STAT_OAM_INT: u8 = 1 << 5;
const STAT_VBLANK_INT: u8 = 1 << 4;
const STAT_HBLANK_INT: u8 = 1 << 3;
const STAT_LYC_FLAG: u8 = 1 << 2;

#[derive(Copy, Clone)]
struct Sprite {
    y: u8,
    x: u8,
    tile: u8,
    attr: u8,
    oam_index: u8,
}

#[inline]
fn set_bit(v: &mut u8, bit: u8, on: bool) {
    if on {
        *v |= bit;
    } else {
        *v &= !bit;
    }
}

#[inline]
fn get_bit(v: u8, bit: u8) -> bool {
    v & bit != 0
}

pub struct Ppu {
    pub vram: [[u8; 0x2000]; 2],
    pub vram_bank: usize,
    pub oam: [u8; 0x100],
    pub lcdc: u8,
    pub stat: u8,
    pub scy: u8,
    pub scx: u8,
    pub ly: u8,
    pub lyc: u8,
    pub wy: u8,
    pub wx: u8,
    pub bgp: u8,
    pub obp0: u8,
    pub obp1: u8,
    pub mode: PpuMode,
    pub cycles: u16,
    pub frame_buf: [[[u8; 3]; 160]; 144],
    vblank_int: bool,
    stat_int: bool,
    window_line: u8,
    prev_mode: PpuMode,
    prev_ly_eq_lyc: bool,

    // CGB palettes
    pub bg_palettes: [[u16; 4]; 8],  // 8 BG palettes, 4 colors each
    pub obj_palettes: [[u16; 4]; 8], // 8 OBJ palettes, 4 colors each
    pub cgb_mode: bool,
    pub bgp_index: u8,
    pub obp_index: u8,
    pub bg_priority: [[bool; 160]; 144],     // true if BG pixel has priority
    pub bg_transparency: [[bool; 160]; 144], // true if BG pixel is color 0
    pub opri: u8,
}

#[derive(PartialEq, Clone, Debug)]
pub enum PpuMode {
    HBlank,
    VBlank,
    OamScan,
    DrawingPixels,
}

impl Ppu {
    pub fn new(is_cgb: bool) -> Self {
        Self {
            vram: [[0; 0x2000]; 2],
            vram_bank: 0,
            oam: [0; 0x100],
            lcdc: 0x91,
            stat: 0,
            scy: 0,
            scx: 0,
            ly: 0,
            lyc: 0,
            wy: 0,
            wx: 0,
            bgp: 0xFC,
            obp0: 0xFF,
            obp1: 0xFF,
            mode: PpuMode::HBlank,
            cycles: 0,
            frame_buf: [[[0; 3]; 160]; 144],
            vblank_int: false,
            stat_int: false,
            window_line: 0,
            prev_mode: PpuMode::HBlank,
            prev_ly_eq_lyc: false,
            bg_palettes: [[0xFFFF; 4]; 8],
            obj_palettes: [[0xFFFF; 4]; 8],
            cgb_mode: is_cgb,
            bgp_index: 0,
            obp_index: 0,
            bg_priority: [[false; 160]; 144],
            bg_transparency: [[false; 160]; 144],
            opri: 0x01,
        }
    }

    pub fn step(&mut self, cpu_cycles: u8, iflag: &mut u8) {
        self.cycles += cpu_cycles as u16;
        if self.ly == 0 {
            self.window_line = 0;
        }

        match self.mode {
            PpuMode::OamScan => {
                if self.cycles >= 80 {
                    self.cycles -= 80;
                    self.set_mode(PpuMode::DrawingPixels);
                }
            }
            PpuMode::DrawingPixels => {
                if self.cycles >= 172 {
                    self.cycles -= 172;
                    self.draw_scanline();
                    self.set_mode(PpuMode::HBlank);
                }
            }
            PpuMode::HBlank => {
                if self.cycles >= 204 {
                    self.cycles -= 204;
                    self.next_line();
                }
            }
            PpuMode::VBlank => {
                if self.cycles >= 456 {
                    self.cycles -= 456;

                    self.ly += 1;
                    if self.ly > 154 {
                        self.ly = 0;
                        self.set_mode(PpuMode::OamScan);
                    }
                }
            }
        };

        if self.vblank_int {
            self.vblank_int = false;
            request_interrupt(iflag, InterruptType::VBlank);
        }

        self.check_stat_interrupt();
        if self.stat_int {
            self.stat_int = false;
            request_interrupt(iflag, InterruptType::Stat);
        }
    }

    fn draw_bg_scanline(&mut self) {
        if self.ly >= 144 {
            return;
        }
        if !self.cgb_mode && !self.bg_enabled() {
            return;
        }

        let bg_tile_map = self.bg_tilemap_base();
        let tile_data_base = self.tile_data_base();
        let y = self.ly.wrapping_add(self.scy);

        let tile_y = (y / 8) as u16;
        let line_y = (y % 8) as u16;
        for x in 0..160 {
            let x = x as u8;
            let px = x.wrapping_add(self.scx);
            let tile_x = (px / 8) as u16;
            let line_x = px % 8;

            let map_addr = (bg_tile_map + tile_y * 32 + tile_x) as usize;

            let attr = if self.cgb_mode { self.vram[1][map_addr] } else { 0 };
            let bank = if self.cgb_mode && (attr & 0x08 != 0) { 1 } else { 0 };

            let tile_index = self.vram[0][map_addr];

            let hflip = attr & 0x20 != 0;
            let vflip = attr & 0x40 != 0;

            let line_y_flipped = if vflip { 7 - line_y } else { line_y };

            let tile_addr = match tile_data_base {
                0x0000 => tile_data_base + tile_index as u16 * 16 + line_y_flipped * 2,
                0x0800 => {
                    let result = 0x1000 as i16 + (tile_index as i8 as i16) * 16 + line_y_flipped as i16 * 2;
                    result as u16
                }
                _ => unreachable!(),
            };

            let low = self.vram[bank][tile_addr as usize];
            let high = self.vram[bank][tile_addr as usize + 1];

            let bit = if hflip { line_x } else { 7 - line_x };
            let color = ((high >> bit) & 1) << 1 | ((low >> bit) & 1);

            let rgb = self.map_bg_pixel(color, attr);

            self.frame_buf[self.ly as usize][x as usize] = rgb;

            let priority = if self.cgb_mode { attr & 0x80 != 0 } else { false };
            self.bg_transparency[self.ly as usize][x as usize] = color == 0;
            self.bg_priority[self.ly as usize][x as usize] = color != 0 && priority;
        }
    }

    fn draw_scanline(&mut self) {
        let y = self.ly as usize;
        for x in 0..160 {
            self.bg_priority[y][x] = false;
            self.bg_transparency[y][x] = true;
        }

        self.draw_bg_scanline();
        self.draw_window_scanline();
        self.draw_sprites_scanline();
    }

    fn draw_window_scanline(&mut self) {
        if self.ly < self.wy {
            return;
        }

        if !self.window_enabled() {
            return;
        }

        let wx = self.wx.saturating_sub(7);

        if wx >= 160 {
            return;
        }
        let window_tile_map = self.window_tilemap_base();
        let tile_data_base = self.tile_data_base();

        let tile_y = (self.window_line / 8) as u16;
        let line_y = (self.window_line % 8) as u16;

        let mut drew_window = false;
        for screen_x in wx..160 {
            let window_x = screen_x.wrapping_sub(wx);
            let tile_x = (window_x / 8) as u16;
            if tile_x >= 32 {
                continue;
            };
            let line_x = window_x % 8;

            let map_addr = (window_tile_map + tile_y * 32 + tile_x) as usize;

            let attr = if self.cgb_mode { self.vram[1][map_addr] } else { 0 };
            let bank = if self.cgb_mode && (attr & 0x08 != 0) { 1 } else { 0 };

            let hflip = attr & 0x20 != 0;
            let vflip = attr & 0x40 != 0;

            let line_y_flipped = if vflip { 7 - line_y } else { line_y };
            let tile_index = self.vram[0][map_addr];

            let tile_addr = match tile_data_base {
                0x0000 => tile_data_base + tile_index as u16 * 16 + line_y_flipped * 2,
                0x0800 => {
                    let result = 0x1000 as i16 + (tile_index as i8 as i16) * 16 + line_y_flipped as i16 * 2;
                    result as u16
                }
                _ => unreachable!(),
            };

            let low = self.vram[bank][tile_addr as usize];
            let high = self.vram[bank][tile_addr as usize + 1];

            let bit = if hflip { line_x } else { 7 - line_x };
            let color = ((high >> bit) & 1) << 1 | ((low >> bit) & 1);

            let rgb = self.map_bg_pixel(color, attr);
            self.frame_buf[self.ly as usize][screen_x as usize] = rgb;

            let priority = if self.cgb_mode { attr & 0x80 != 0 } else { false };
            self.bg_transparency[self.ly as usize][screen_x as usize] = color == 0;
            self.bg_priority[self.ly as usize][screen_x as usize] = color != 0 && priority;
            drew_window = true;
        }

        if drew_window {
            self.window_line = self.window_line.wrapping_add(1);
        }
    }

    #[inline]
    pub fn map_bg_pixel(&self, color: u8, attr: u8) -> [u8; 3] {
        if self.cgb_mode {
            let palette = attr & 0x07;
            map_cgb_bg(color, palette, &self.bg_palettes)
        } else {
            map_dmg_bg(color, self.bgp)
        }
    }

    #[inline]
    pub fn map_obj_pixel(&self, color: u8, attr: u8) -> [u8; 3] {
        if self.cgb_mode {
            let palette = attr & 0x07;
            map_cgb_obj(color, palette, &self.obj_palettes)
        } else {
            let palette = if attr & 0x10 != 0 { self.obp1 } else { self.obp0 };
            map_dmg_obj(color, palette)
        }
    }

    fn next_line(&mut self) {
        self.ly += 1;
        self.update_lyc();
        if self.ly == 144 {
            self.set_mode(PpuMode::VBlank);
            self.vblank_int = true;
        } else {
            self.set_mode(PpuMode::OamScan);
        }
    }

    #[inline]
    pub fn lcd_enabled(&self) -> bool {
        get_bit(self.lcdc, LCDC_LCD_ENABLE)
    }

    #[inline]
    pub fn bg_enabled(&self) -> bool {
        get_bit(self.lcdc, LCDC_BG_ENABLE)
    }

    #[inline]
    pub fn obj_enabled(&self) -> bool {
        get_bit(self.lcdc, LCDC_OBJ_ENABLE)
    }

    #[inline]
    pub fn window_enabled(&self) -> bool {
        get_bit(self.lcdc, LCDC_WINDOW_ENABLE)
    }

    #[inline]
    pub fn stat_lyc_int_enabled(&self) -> bool {
        get_bit(self.stat, STAT_LYC_INT)
    }

    #[inline]
    pub fn stat_vblank_int_enabled(&self) -> bool {
        get_bit(self.stat, STAT_VBLANK_INT)
    }

    #[inline]
    pub fn stat_hblank_int_enabled(&self) -> bool {
        get_bit(self.stat, STAT_HBLANK_INT)
    }

    #[inline]
    pub fn stat_oam_int_enabled(&self) -> bool {
        get_bit(self.stat, STAT_OAM_INT)
    }

    #[inline]
    pub fn bg_tilemap_base(&self) -> u16 {
        if get_bit(self.lcdc, LCDC_BG_TILEMAP) { 0x9C00 - 0x8000 } else { 0x9800 - 0x8000 }
    }

    #[inline]
    pub fn sprite_size(&self) -> u8 {
        if get_bit(self.lcdc, LCDC_OBJ_SIZE) { 16 } else { 8 }
    }

    #[inline]
    pub fn window_tilemap_base(&self) -> u16 {
        if get_bit(self.lcdc, LCDC_WINDOW_TILEMAP) { 0x9C00 - 0x8000 } else { 0x9800 - 0x8000 }
    }

    #[inline]
    pub fn tile_data_base(&self) -> u16 {
        if get_bit(self.lcdc, LCDC_BG_TILE_DATA) { 0x8000 - 0x8000 } else { 0x8800 - 0x8000 }
    }

    pub fn write_stat(&mut self, val: u8) {
        self.stat = (self.stat & 0b0000_0111) | (val & 0b1111_1000);
    }

    pub fn set_mode(&mut self, mode: PpuMode) {
        let mode_id = match mode {
            PpuMode::HBlank => 0,
            PpuMode::VBlank => 1,
            PpuMode::OamScan => 2,
            PpuMode::DrawingPixels => 3,
        };
        self.stat = (self.stat & !0b11) | (mode_id & 0b11);
        self.mode = mode;
    }

    fn check_stat_interrupt(&mut self) {
        let mut irq = false;

        if self.mode != self.prev_mode {
            match self.mode {
                PpuMode::HBlank if self.stat_hblank_int_enabled() => irq = true,
                PpuMode::VBlank if self.stat_vblank_int_enabled() => irq = true,
                PpuMode::OamScan if self.stat_oam_int_enabled() => irq = true,
                _ => {}
            }
        }

        let ly_eq = self.ly == self.lyc;
        if ly_eq && !self.prev_ly_eq_lyc && self.stat_lyc_int_enabled() {
            irq = true;
        }

        self.prev_mode = self.mode.clone();
        self.prev_ly_eq_lyc = ly_eq;

        if irq {
            self.stat_int = true;
        }
    }

    pub fn write_lcdc(&mut self, val: u8) {
        let was_enabled = self.lcd_enabled();
        self.lcdc = val;

        if was_enabled && !self.lcd_enabled() {
            self.ly = 0;
            self.cycles = 0;
            self.set_mode(PpuMode::HBlank);
            self.bg_priority = [[false; 160]; 144];
        }
    }
    pub fn update_lyc(&mut self) -> bool {
        let equal = self.ly == self.lyc;
        set_bit(&mut self.stat, STAT_LYC_FLAG, equal);
        equal
    }

    fn sprites_on_scanline(&self, ly: u8) -> Vec<Sprite> {
        let sprite_height = if self.lcdc & 0x04 != 0 { 16 } else { 8 };
        let mut sprites = Vec::new();

        for i in 0..40 {
            let base = i * 4;
            let y = self.oam[base].wrapping_sub(16);
            let x = self.oam[base + 1].wrapping_sub(8);
            let tile = self.oam[base + 2];
            let attr = self.oam[base + 3];

            let line = ly.wrapping_sub(y);
            if line < sprite_height {
                sprites.push(Sprite { y, x, tile, attr, oam_index: i as u8 });
                if sprites.len() == 10 {
                    break;
                }
            }
        }

        sprites
    }

    #[inline]
    fn obj_x_priority(&mut self) -> bool {
        self.opri & 0x01 == 0x01
    }

    fn draw_sprites_scanline(&mut self) {
        if self.ly >= 144 || !self.obj_enabled() {
            return;
        }

        let sprite_height = self.sprite_size();
        let mut sprites = self.sprites_on_scanline(self.ly);

        if self.obj_x_priority() {
            sprites.sort_by(|a, b| match a.x.cmp(&b.x) {
                std::cmp::Ordering::Equal => a.oam_index.cmp(&b.oam_index),
                other => other,
            });
        }

        for sprite in sprites.iter().rev() {
            let mut line = self.ly.wrapping_sub(sprite.y);

            if sprite.attr & 0x40 != 0 {
                line = sprite_height - 1 - line;
            }

            let mut tile = sprite.tile;

            if sprite_height == 16 {
                tile &= 0xFE;
                if line >= 8 {
                    tile += 1;
                    line -= 8;
                }
            }

            let bank = if self.cgb_mode && (sprite.attr & 0x08 != 0) { 1 } else { 0 };

            let tile_addr = tile as u16 * 16 + line as u16 * 2;
            let low = self.vram[bank][tile_addr as usize];
            let high = self.vram[bank][tile_addr as usize + 1];

            for px in 0..8 {
                let bit = if sprite.attr & 0x20 != 0 { px } else { 7 - px };
                let color = ((high >> bit) & 1) << 1 | ((low >> bit) & 1);

                if color == 0 {
                    continue;
                }

                let x = sprite.x.wrapping_add(px);
                if x >= 160 {
                    continue;
                }

                let bg_priority = self.bg_priority[self.ly as usize][x as usize];
                let bg_transparency = self.bg_transparency[self.ly as usize][x as usize];
                let obj_to_bg_priority = sprite.attr & 0x80 != 0;
                if obj_to_bg_priority && !bg_transparency {
                    continue;
                }
                if bg_priority {
                    continue;
                }

                let rgb = self.map_obj_pixel(color, sprite.attr);

                self.frame_buf[self.ly as usize][x as usize] = rgb;
            }
        }
    }

    pub fn read8(&mut self, addr: u16) -> Result<u8, String> {
        let vram_accessible = match self.mode {
            PpuMode::HBlank => true,
            PpuMode::VBlank => true,
            PpuMode::OamScan => true,
            PpuMode::DrawingPixels => self.cgb_mode,
        };

        let oam_accessible = match self.mode {
            PpuMode::HBlank => true,
            PpuMode::VBlank => true,
            PpuMode::OamScan => false,
            PpuMode::DrawingPixels => false,
        };

        let palettes_accessible = vram_accessible;

        match addr {
            0x8000..=0x9FFF if vram_accessible => Ok(self.vram[self.vram_bank][(addr - 0x8000) as usize]),
            0xFE00..=0xFE9F if oam_accessible => Ok(self.oam[(addr - 0xFE00) as usize]),
            LCDC_REG => Ok(self.lcdc),
            STAT_REG => Ok(self.stat),
            SCY_REG => Ok(self.scy),
            SCX_REG => Ok(self.scx),
            LY_REG => Ok(self.ly),
            LYC_REG => Ok(self.lyc),
            WY_REG => Ok(self.wy),
            WX_REG => Ok(self.wx),
            BGP_REG => Ok(self.bgp),
            OBP0_REG => Ok(self.obp0),
            OBP1_REG => Ok(self.obp1),
            REG_VBK => Ok(self.vram_bank as u8),
            REG_BCPS if self.cgb_mode => Ok(self.bgp_index | 0x40),
            REG_BCPD if self.cgb_mode && palettes_accessible => Ok(read_palette_byte(&self.bg_palettes, self.bgp_index)),
            REG_OCPS if self.cgb_mode => Ok(self.obp_index | 0x40),
            REG_OCPD if self.cgb_mode && palettes_accessible => Ok(read_palette_byte(&self.obj_palettes, self.obp_index)),
            REG_OPRI if self.cgb_mode => Ok(self.opri & 0x01),
            _ => {
                println!("unknown ppu read {:04x}", addr);
                Ok(0xFF)
            }
        }
    }

    pub fn write8(&mut self, addr: u16, value: u8) -> Result<(), String> {
        let vram_accessible = !self.lcd_enabled()
            || match self.mode {
                PpuMode::HBlank => true,
                PpuMode::VBlank => true,
                PpuMode::OamScan => true,
                PpuMode::DrawingPixels => true,
            };

        let oam_accessible = !self.lcd_enabled()
            || match self.mode {
                PpuMode::HBlank => true,
                PpuMode::VBlank => true,
                PpuMode::OamScan => false,
                PpuMode::DrawingPixels => false,
            };

        let palettes_accessible = vram_accessible;

        match addr {
            0x8000..=0x9FFF if vram_accessible => self.vram[self.vram_bank][(addr - 0x8000) as usize] = value,
            0xFE00..=0xFE9F if oam_accessible => self.oam[(addr - 0xFE00) as usize] = value,
            LCDC_REG => self.write_lcdc(value),
            STAT_REG => self.write_stat(value),
            SCY_REG => self.scy = value,
            SCX_REG => self.scx = value,
            LY_REG => {} // read only
            LYC_REG => {
                self.lyc = value;
                self.update_lyc();
            }
            WY_REG => self.wy = value,
            WX_REG => self.wx = value,
            BGP_REG => self.bgp = value,
            OBP0_REG => self.obp0 = value,
            OBP1_REG => self.obp1 = value,
            REG_VBK => self.vram_bank = (value & 0x01) as usize,
            REG_BCPS if self.cgb_mode => self.bgp_index = value & 0xBF,
            REG_BCPD if self.cgb_mode && palettes_accessible => {
                write_palette_byte(&mut self.bg_palettes, self.bgp_index, value);
                if self.bgp_index & 0x80 != 0 {
                    self.bgp_index = (self.bgp_index & 0x80) | ((self.bgp_index + 1) & 0x3F);
                }
            }
            REG_OCPS if self.cgb_mode => self.obp_index = value & 0xBF,
            REG_OCPD if self.cgb_mode && palettes_accessible => {
                write_palette_byte(&mut self.obj_palettes, self.obp_index, value);
                if self.obp_index & 0x80 != 0 {
                    self.obp_index = (self.obp_index & 0x80) | ((self.obp_index + 1) & 0x3F);
                }
            }
            REG_OPRI if self.cgb_mode => self.opri = value & 0x01,

            _ => {
                println!("unknown ppu write {:04x} = {:02x}", addr, value);
            }
        };
        Ok(())
    }
}

#[inline]
fn rgb555_to_rgb888(c: u16) -> [u8; 3] {
    let r = ((c >> 0) & 0x1F) as u8;
    let g = ((c >> 5) & 0x1F) as u8;
    let b = ((c >> 10) & 0x1F) as u8;

    [(r << 3) | (r >> 2), (g << 3) | (g >> 2), (b << 3) | (b >> 2)]
}

#[inline]
fn map_dmg_bg(color: u8, bgp: u8) -> [u8; 3] {
    let shade = (bgp >> (color * 2)) & 0b11;
    DMG_COLORS[shade as usize]
}

#[inline]
fn map_dmg_obj(color: u8, palette: u8) -> [u8; 3] {
    let shade = (palette >> (color * 2)) & 0b11;
    DMG_COLORS[shade as usize]
}

#[inline]
fn map_cgb_bg(color: u8, palette: u8, bg_palettes: &[[u16; 4]; 8]) -> [u8; 3] {
    let rgb555 = bg_palettes[palette as usize][color as usize];
    rgb555_to_rgb888(rgb555)
}

#[inline]
fn map_cgb_obj(color: u8, palette: u8, obj_palettes: &[[u16; 4]; 8]) -> [u8; 3] {
    let rgb555 = obj_palettes[palette as usize][color as usize];
    rgb555_to_rgb888(rgb555)
}
#[inline]
fn write_palette_byte(palettes: &mut [[u16; 4]; 8], index: u8, value: u8) {
    let idx = index & 0x3F;

    let palette = (idx / 8) as usize;
    let color = ((idx / 2) % 4) as usize;
    let byte = idx & 1;

    let entry = &mut palettes[palette][color];

    if byte == 0 {
        *entry = (*entry & 0xFF00) | value as u16;
    } else {
        *entry = (*entry & 0x00FF) | ((value as u16) << 8);
    }
}
#[inline]
fn read_palette_byte(palettes: &[[u16; 4]; 8], index: u8) -> u8 {
    let idx = index & 0x3F;

    let palette = (idx / 8) as usize;
    let color = ((idx / 2) % 4) as usize;
    let byte = idx & 1;

    let entry = palettes[palette][color];

    if byte == 0 { (entry & 0xFF) as u8 } else { (entry >> 8) as u8 }
}
