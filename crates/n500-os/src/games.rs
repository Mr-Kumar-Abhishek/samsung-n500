use n500_drivers::keypad::Key;
use n500_drivers::lcd::{FontScale, MonoFramebuffer};

/// Built-in Space Dodger game for the 128×64 monochrome LCD.
pub struct SpaceDodger {
    pub ship_y: usize,
    pub obs_x: usize,
    pub obs_y: usize,
    pub score: u16,
    pub game_over: bool,
}

impl SpaceDodger {
    pub const fn new() -> Self {
        Self { ship_y: 32, obs_x: 118, obs_y: 32, score: 0, game_over: false }
    }

    pub fn reset(&mut self) {
        *self = Self::new();
    }

    pub fn on_key(&mut self, key: Key) {
        if self.game_over {
            if key == Key::SoftLeft || key == Key::Num5 {
                self.reset();
            }
            return;
        }
        match key {
            Key::Up | Key::Num2 => self.ship_y = self.ship_y.saturating_sub(6).max(12),
            Key::Down | Key::Num8 => self.ship_y = (self.ship_y + 6).min(54),
            _ => {}
        }
    }

    pub fn tick(&mut self) {
        if self.game_over {
            return;
        }
        if self.obs_x <= 6 {
            self.obs_x = 120;
            self.obs_y = 14 + (((self.score as usize) * 13 + 7) % 40);
            self.score = self.score.saturating_add(1);
        } else {
            self.obs_x -= 4;
        }
        if self.obs_x <= 18 && self.obs_x >= 10 && (self.ship_y as i32 - self.obs_y as i32).abs() < 6 {
            self.game_over = true;
        }
    }

    pub fn render(&self, fb: &mut MonoFramebuffer) {
        fb.draw_str(2, 2, "SPACE DODGER", FontScale::Normal, true);
        if self.game_over {
            fb.draw_str(24, 26, "GAME OVER", FontScale::Normal, true);
            fb.draw_str(16, 40, "OK TO RETRY", FontScale::Normal, true);
            return;
        }
        fb.fill_rect(12, self.ship_y, 8, 5, true);
        fb.fill_rect(self.obs_x, self.obs_y, 5, 5, true);
        fb.draw_rect(0, 10, 128, 53, true);
    }
}

/// Built-in 3×3 Mole Whack game (`1..=9` keypad).
pub struct MoleWhack {
    pub mole_cell: u8,
    pub score: u16,
    pub ticks: u16,
}

impl MoleWhack {
    pub const fn new() -> Self {
        Self { mole_cell: 4, score: 0, ticks: 0 }
    }

    pub fn reset(&mut self) {
        *self = Self::new();
    }

    pub fn on_key(&mut self, key: Key) {
        let cell = match key {
            Key::Num1 => Some(0),
            Key::Num2 => Some(1),
            Key::Num3 => Some(2),
            Key::Num4 => Some(3),
            Key::Num5 => Some(4),
            Key::Num6 => Some(5),
            Key::Num7 => Some(6),
            Key::Num8 => Some(7),
            Key::Num9 => Some(8),
            _ => None,
        };
        if let Some(c) = cell {
            if c == self.mole_cell {
                self.score = self.score.saturating_add(1);
                self.mole_cell = ((self.mole_cell as u16 * 5 + self.score + 3) % 9) as u8;
            }
        }
    }

    pub fn tick(&mut self) {
        self.ticks = self.ticks.saturating_add(1);
        if self.ticks % 4 == 0 {
            self.mole_cell = (self.mole_cell + 2) % 9;
        }
    }

    pub fn render(&self, fb: &mut MonoFramebuffer) {
        fb.draw_str(2, 2, "MOLE WHACK", FontScale::Normal, true);
        let mut idx = 0u8;
        while idx < 9 {
            let gx = 34 + (idx as usize % 3) * 20;
            let gy = 14 + (idx as usize / 3) * 16;
            fb.draw_rect(gx, gy, 14, 12, true);
            if idx == self.mole_cell {
                fb.fill_rect(gx + 3, gy + 3, 8, 6, true);
            }
            idx += 1;
        }
    }
}
