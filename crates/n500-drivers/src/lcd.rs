use n500_arch::mmio::WriteOnly;

pub const LCD_WIDTH: usize = 128;
pub const LCD_HEIGHT: usize = 64;
pub const FB_BYTES: usize = (LCD_WIDTH * LCD_HEIGHT) / 8; // 1024 bytes

const LCD_BASE: usize = 0x5000_0000;
const LCD_BL_REG: usize = LCD_BASE + 0x04;
const LCD_LED_REG: usize = LCD_BASE + 0x08;
const LCD_FB_BASE: usize = LCD_BASE + 0x10;

/// Samsung N500 dynamic font size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontScale {
    Normal = 1,
    Large = 2,
}

/// Samsung N500 5-color status LED (+ Off).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum LedColor {
    Off = 0,
    Green = 1,
    Blue = 2,
    Red = 3,
    Amber = 4,
    Violet = 5,
}

impl LedColor {
    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Green,
            2 => Self::Blue,
            3 => Self::Red,
            4 => Self::Amber,
            5 => Self::Violet,
            _ => Self::Off,
        }
    }

    pub const fn name(&self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Green => "Green",
            Self::Blue => "Blue",
            Self::Red => "Red",
            Self::Amber => "Amber",
            Self::Violet => "Violet",
        }
    }
}

/// 128×64 1-bit monochrome graphic framebuffer (1024 bytes) with blue backlighting & 5-color LED.
pub struct MonoFramebuffer {
    pub pixels: [u8; FB_BYTES],
    pub blue_backlight: bool,
    pub led: LedColor,
}

impl MonoFramebuffer {
    pub const fn new() -> Self {
        Self {
            pixels: [0; FB_BYTES],
            blue_backlight: true,
            led: LedColor::Blue,
        }
    }

    pub fn clear(&mut self) {
        self.pixels = [0; FB_BYTES];
    }

    pub fn set_pixel(&mut self, x: usize, y: usize, on: bool) {
        if x >= LCD_WIDTH || y >= LCD_HEIGHT {
            return;
        }
        let bit_idx = y * LCD_WIDTH + x;
        let byte_idx = bit_idx >> 3;
        let mask = 1u8 << (7 - (bit_idx & 7));
        if on {
            self.pixels[byte_idx] |= mask;
        } else {
            self.pixels[byte_idx] &= !mask;
        }
    }

    pub fn get_pixel(&self, x: usize, y: usize) -> bool {
        if x >= LCD_WIDTH || y >= LCD_HEIGHT {
            return false;
        }
        let bit_idx = y * LCD_WIDTH + x;
        let byte_idx = bit_idx >> 3;
        let mask = 1u8 << (7 - (bit_idx & 7));
        (self.pixels[byte_idx] & mask) != 0
    }

    pub fn fill_rect(&mut self, x: usize, y: usize, w: usize, h: usize, on: bool) {
        let mut dy = 0;
        while dy < h {
            let mut dx = 0;
            while dx < w {
                self.set_pixel(x + dx, y + dy, on);
                dx += 1;
            }
            dy += 1;
        }
    }

    pub fn draw_rect(&mut self, x: usize, y: usize, w: usize, h: usize, on: bool) {
        if w == 0 || h == 0 {
            return;
        }
        let mut i = 0;
        while i < w {
            self.set_pixel(x + i, y, on);
            self.set_pixel(x + i, y + h - 1, on);
            i += 1;
        }
        let mut j = 0;
        while j < h {
            self.set_pixel(x, y + j, on);
            self.set_pixel(x + w - 1, y + j, on);
            j += 1;
        }
    }

    /// Bresenham line drawing (used for Analog Clock hands).
    pub fn draw_line(&mut self, mut x0: i32, mut y0: i32, x1: i32, y1: i32, on: bool) {
        let dx = (x1 - x0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let dy = -(y1 - y0).abs();
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        loop {
            if x0 >= 0 && y0 >= 0 {
                self.set_pixel(x0 as usize, y0 as usize, on);
            }
            if x0 == x1 && y0 == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x0 += sx;
            }
            if e2 <= dx {
                err += dx;
                y0 += sy;
            }
        }
    }

    /// Midpoint circle drawing (used for Analog Clock dial).
    pub fn draw_circle(&mut self, cx: i32, cy: i32, r: i32, on: bool) {
        let mut x = r;
        let mut y = 0;
        let mut err = 1 - x;
        while x >= y {
            for (px, py) in [
                (cx + x, cy + y),
                (cx + y, cy + x),
                (cx - y, cy + x),
                (cx - x, cy + y),
                (cx - x, cy - y),
                (cx - y, cy - x),
                (cx + y, cy - x),
                (cx + x, cy - y),
            ] {
                if px >= 0 && py >= 0 {
                    self.set_pixel(px as usize, py as usize, on);
                }
            }
            y += 1;
            if err < 0 {
                err += 2 * y + 1;
            } else {
                x -= 1;
                err += 2 * (y - x) + 1;
            }
        }
    }

    pub fn draw_bitmap_16x16(&mut self, x: usize, y: usize, rows: &[u16; 16]) {
        let mut r = 0;
        while r < 16 {
            let bits = rows[r];
            let mut c = 0;
            while c < 16 {
                if (bits & (0x8000 >> c)) != 0 {
                    self.set_pixel(x + c, y + r, true);
                }
                c += 1;
            }
            r += 1;
        }
    }

    pub fn draw_char(&mut self, x: usize, y: usize, ch: u8, scale: FontScale, on: bool) {
        let glyph = glyph_5x7(ch);
        let s = scale as usize;
        let mut col = 0;
        while col < 5 {
            let bits = glyph[col];
            let mut row = 0;
            while row < 7 {
                if (bits & (1 << row)) != 0 {
                    self.fill_rect(x + col * s, y + row * s, s, s, on);
                }
                row += 1;
            }
            col += 1;
        }
    }

    pub fn draw_str(&mut self, x: usize, y: usize, text: &str, scale: FontScale, on: bool) {
        let step = 6 * (scale as usize);
        let mut cx = x;
        for &b in text.as_bytes() {
            if cx + 5 * (scale as usize) > LCD_WIDTH {
                break;
            }
            self.draw_char(cx, y, b, scale, on);
            cx += step;
        }
    }

    pub fn as_bytes(&self) -> &[u8; FB_BYTES] {
        &self.pixels
    }
}

impl Default for MonoFramebuffer {
    fn default() -> Self {
        Self::new()
    }
}

/// Compact 5×7 ASCII bitmap font (columns LSB-top).
fn glyph_5x7(ch: u8) -> [u8; 5] {
    match ch {
        b' ' => [0x00, 0x00, 0x00, 0x00, 0x00],
        b'!' => [0x00, 0x00, 0x5F, 0x00, 0x00],
        b'#' => [0x14, 0x7F, 0x14, 0x7F, 0x14],
        b'*' => [0x14, 0x08, 0x3E, 0x08, 0x14],
        b'+' => [0x08, 0x08, 0x3E, 0x08, 0x08],
        b'-' => [0x08, 0x08, 0x08, 0x08, 0x08],
        b'.' => [0x00, 0x60, 0x60, 0x00, 0x00],
        b'/' => [0x20, 0x10, 0x08, 0x04, 0x02],
        b':' => [0x00, 0x36, 0x36, 0x00, 0x00],
        b'<' => [0x08, 0x14, 0x22, 0x41, 0x00],
        b'>' => [0x41, 0x22, 0x14, 0x08, 0x00],
        b'?' => [0x02, 0x01, 0x51, 0x09, 0x06],
        b'0' => [0x3E, 0x51, 0x49, 0x45, 0x3E],
        b'1' => [0x00, 0x42, 0x7F, 0x40, 0x00],
        b'2' => [0x42, 0x61, 0x51, 0x49, 0x46],
        b'3' => [0x21, 0x41, 0x45, 0x4B, 0x31],
        b'4' => [0x18, 0x14, 0x12, 0x7F, 0x10],
        b'5' => [0x27, 0x45, 0x45, 0x45, 0x39],
        b'6' => [0x3C, 0x4A, 0x49, 0x49, 0x30],
        b'7' => [0x01, 0x71, 0x09, 0x05, 0x03],
        b'8' => [0x36, 0x49, 0x49, 0x49, 0x36],
        b'9' => [0x06, 0x49, 0x49, 0x29, 0x1E],
        b'A' | b'a' => [0x7E, 0x11, 0x11, 0x11, 0x7E],
        b'B' | b'b' => [0x7F, 0x49, 0x49, 0x49, 0x36],
        b'C' | b'c' => [0x3E, 0x41, 0x41, 0x41, 0x22],
        b'D' | b'd' => [0x7F, 0x41, 0x41, 0x22, 0x1C],
        b'E' | b'e' => [0x7F, 0x49, 0x49, 0x49, 0x41],
        b'F' | b'f' => [0x7F, 0x09, 0x09, 0x09, 0x01],
        b'G' | b'g' => [0x3E, 0x41, 0x49, 0x49, 0x7A],
        b'H' | b'h' => [0x7F, 0x08, 0x08, 0x08, 0x7F],
        b'I' | b'i' => [0x00, 0x41, 0x7F, 0x41, 0x00],
        b'J' | b'j' => [0x20, 0x40, 0x41, 0x3F, 0x01],
        b'K' | b'k' => [0x7F, 0x08, 0x14, 0x22, 0x41],
        b'L' | b'l' => [0x7F, 0x40, 0x40, 0x40, 0x40],
        b'M' | b'm' => [0x7F, 0x02, 0x0C, 0x02, 0x7F],
        b'N' | b'n' => [0x7F, 0x04, 0x08, 0x10, 0x7F],
        b'O' | b'o' => [0x3E, 0x41, 0x41, 0x41, 0x3E],
        b'P' | b'p' => [0x7F, 0x09, 0x09, 0x09, 0x06],
        b'Q' | b'q' => [0x3E, 0x41, 0x51, 0x21, 0x5E],
        b'R' | b'r' => [0x7F, 0x09, 0x19, 0x29, 0x46],
        b'S' | b's' => [0x46, 0x49, 0x49, 0x49, 0x31],
        b'T' | b't' => [0x01, 0x01, 0x7F, 0x01, 0x01],
        b'U' | b'u' => [0x3F, 0x40, 0x40, 0x40, 0x3F],
        b'V' | b'v' => [0x1F, 0x20, 0x40, 0x20, 0x1F],
        b'W' | b'w' => [0x3F, 0x40, 0x38, 0x40, 0x3F],
        b'X' | b'x' => [0x63, 0x14, 0x08, 0x14, 0x63],
        b'Y' | b'y' => [0x07, 0x08, 0x70, 0x08, 0x07],
        b'Z' | b'z' => [0x61, 0x51, 0x49, 0x45, 0x43],
        _ => [0x7F, 0x41, 0x41, 0x41, 0x7F],
    }
}

pub struct LcdController;

impl LcdController {
    pub const fn new() -> Self {
        Self
    }

    pub unsafe fn init(&self) {
        unsafe { WriteOnly::<u32>::new(LCD_BASE).write(0x0001) };
    }

    pub unsafe fn set_backlight(&self, on: bool) {
        unsafe { WriteOnly::<u32>::new(LCD_BL_REG).write(u32::from(on)) };
    }

    pub unsafe fn set_led(&self, led: LedColor) {
        unsafe { WriteOnly::<u32>::new(LCD_LED_REG).write(led as u32) };
    }

    pub unsafe fn flush(&self, fb: &MonoFramebuffer) {
        let mut i = 0;
        while i < FB_BYTES {
            unsafe { WriteOnly::<u8>::new(LCD_FB_BASE + i).write(fb.pixels[i]) };
            i += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fb_128x64_and_dynamic_fonts() {
        let mut fb = MonoFramebuffer::new();
        fb.draw_circle(64, 32, 16, true);
        fb.draw_line(64, 32, 64, 20, true);
        assert!(fb.get_pixel(64, 16));
        assert!(fb.get_pixel(64, 24));

        fb.clear();
        fb.draw_str(0, 0, "N500", FontScale::Large, true);
        assert!(fb.as_bytes().iter().any(|&b| b != 0));
    }
}
