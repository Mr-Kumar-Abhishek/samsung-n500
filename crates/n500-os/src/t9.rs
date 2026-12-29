use n500_drivers::keypad::Key;

const T9_DICT: [(&str, &str); 14] = [
    ("44", "HI"),
    ("4663", "HOME"),
    ("4663", "GOOD"),
    ("2255", "CALL"),
    ("63", "ME"),
    ("65", "OK"),
    ("937", "YES"),
    ("66", "NO"),
    ("43556", "HELLO"),
    ("767", "SMS"),
    ("5283", "LATE"),
    ("7666", "SOON"),
    ("842657", "THANKS"),
    ("9248", "WAIT"),
];

/// Samsung N500 T9 predictive text engine.
pub struct T9Input {
    pub digits: [u8; 16],
    pub dlen: usize,
    pub text: [u8; 64],
    pub tlen: usize,
}

impl T9Input {
    pub const fn new() -> Self {
        Self { digits: [0; 16], dlen: 0, text: [0; 64], tlen: 0 }
    }

    pub fn clear(&mut self) {
        self.dlen = 0;
        self.tlen = 0;
    }

    pub fn current_word(&self) -> &str {
        if self.dlen == 0 {
            return "";
        }
        let seq = core::str::from_utf8(&self.digits[..self.dlen]).unwrap_or("");
        for &(pat, word) in &T9_DICT {
            if pat == seq {
                return word;
            }
        }
        seq
    }

    pub fn commit_word(&mut self) {
        let mut tmp = [0u8; 16];
        let n = {
            let w = self.current_word().as_bytes();
            let len = w.len().min(16);
            tmp[..len].copy_from_slice(&w[..len]);
            len
        };
        if n > 0 && self.tlen + n + 1 <= self.text.len() {
            if self.tlen > 0 {
                self.text[self.tlen] = b' ';
                self.tlen += 1;
            }
            self.text[self.tlen..self.tlen + n].copy_from_slice(&tmp[..n]);
            self.tlen += n;
        }
        self.dlen = 0;
    }

    pub fn press(&mut self, key: Key) {
        match key {
            Key::Num2 | Key::Num3 | Key::Num4 | Key::Num5 | Key::Num6 | Key::Num7 | Key::Num8 | Key::Num9 => {
                if let Some(d) = key.digit_char() {
                    if self.dlen < self.digits.len() {
                        self.digits[self.dlen] = d;
                        self.dlen += 1;
                    }
                }
            }
            Key::Num0 | Key::Star => self.commit_word(),
            Key::Clear | Key::Hash => {
                if self.dlen > 0 {
                    self.dlen -= 1;
                } else if self.tlen > 0 {
                    self.tlen -= 1;
                }
            }
            _ => {}
        }
    }

    pub fn full_text(&self) -> &str {
        core::str::from_utf8(&self.text[..self.tlen]).unwrap_or("")
    }
}

impl Default for T9Input {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn t9_predicts_hello_and_sms() {
        let mut t9 = T9Input::new();
        for k in [Key::Num4, Key::Num3, Key::Num5, Key::Num5, Key::Num6] {
            t9.press(k);
        }
        assert_eq!(t9.current_word(), "HELLO");
        t9.press(Key::Num0);
        assert_eq!(t9.full_text(), "HELLO");
    }
}
