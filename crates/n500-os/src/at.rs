use n500_drivers::gsm::GsmModem;
use n500_drivers::pmu::BatteryState;

pub struct AtParser {
    line: [u8; 64],
    len: usize,
}

impl AtParser {
    pub const fn new() -> Self {
        Self { line: [0; 64], len: 0 }
    }

    pub fn feed_byte(&mut self, b: u8, modem: &GsmModem, battery: &BatteryState) -> Option<&'static str> {
        if b == b'\r' || b == b'\n' {
            if self.len == 0 {
                return None;
            }
            let cmd = core::str::from_utf8(&self.line[..self.len]).unwrap_or("");
            let resp = Self::eval(cmd, modem, battery);
            self.len = 0;
            return Some(resp);
        }
        if self.len < self.line.len() {
            self.line[self.len] = b;
            self.len += 1;
        }
        None
    }

    pub fn eval(cmd: &str, modem: &GsmModem, battery: &BatteryState) -> &'static str {
        if cmd.eq_ignore_ascii_case("AT") {
            "OK\r\n"
        } else if cmd.eq_ignore_ascii_case("ATI") {
            "Samsung N500 Rust OS\r\nOK\r\n"
        } else if cmd.eq_ignore_ascii_case("AT+CGMM") {
            "SGH-N500\r\nOK\r\n"
        } else if cmd.eq_ignore_ascii_case("AT+CPBR=?") {
            "+CPBR: (1-100),16,16\r\nOK\r\n"
        } else if cmd.eq_ignore_ascii_case("AT+CSQ") {
            if modem.rssi >= 20 { "+CSQ: 25,0\r\nOK\r\n" } else { "+CSQ: 10,0\r\nOK\r\n" }
        } else if cmd.eq_ignore_ascii_case("AT+CBC") {
            if battery.is_low() { "+CBC: 0,10\r\nOK\r\n" } else { "+CBC: 0,100\r\nOK\r\n" }
        } else {
            "ERROR\r\n"
        }
    }
}

impl Default for AtParser {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn at_returns_n500_identity() {
        let mut at = AtParser::new();
        let m = GsmModem::new();
        let b = BatteryState::new();
        let mut out = None;
        for &c in b"AT+CGMM\r" {
            out = at.feed_byte(c, &m, &b);
        }
        assert_eq!(out, Some("SGH-N500\r\nOK\r\n"));
        assert_eq!(AtParser::eval("AT+CPBR=?", &m, &b), "+CPBR: (1-100),16,16\r\nOK\r\n");
    }
}
