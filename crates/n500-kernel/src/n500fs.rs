use n500_drivers::flash::{FlashError, NorFlash};
use n500_drivers::gsm::GsmBand;
use n500_drivers::lcd::{FontScale, LedColor};

/// Exact GSMArena Samsung N500 quotas.
pub const MAX_CONTACTS: usize = 100;
pub const MAX_DIALED: usize = 10;
pub const MAX_RECEIVED: usize = 10;
pub const MAX_MISSED: usize = 10;
pub const MAX_SMS: usize = 30;

pub const TEMPLATES: [&str; 6] = [
    "Call me back.",
    "On my way!",
    "Running late.",
    "In a meeting.",
    "See you soon!",
    "OK, thanks.",
];

/// 4 built-in 16×16 1-bit monochrome Picture Messaging bitmaps.
pub const PICTURES: [[u16; 16]; 4] = [
    // 0: Heart
    [
        0x0000, 0x0C30, 0x1E78, 0x3FFC, 0x7FFE, 0x7FFE, 0x7FFE, 0x3FFC,
        0x1FF8, 0x0FF0, 0x07E0, 0x03C0, 0x0180, 0x0000, 0x0000, 0x0000,
    ],
    // 1: Smile
    [
        0x07E0, 0x1818, 0x2004, 0x4002, 0x4662, 0x8661, 0x8001, 0x8001,
        0x8421, 0x83C1, 0x4002, 0x4002, 0x2004, 0x1818, 0x07E0, 0x0000,
    ],
    // 2: Star
    [
        0x0180, 0x0180, 0x03C0, 0x03C0, 0xFFFF, 0x7FFE, 0x3FFC, 0x1FF8,
        0x1FF8, 0x3FFC, 0x3E7C, 0x781E, 0x6006, 0x0000, 0x0000, 0x0000,
    ],
    // 3: Phone
    [
        0x0000, 0x1FF8, 0x3FFC, 0x700E, 0x6006, 0x0180, 0x03C0, 0x07E0,
        0x0FF0, 0x1FF8, 0x1FF8, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
    ],
];

const FS_MAGIC: u32 = 0x4E35_3030; // "N500"

/// Samsung N500 official colors: Silver, Black, Dark Gray, Sky Blue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum CasingColor {
    Silver = 0,
    Black = 1,
    DarkGray = 2,
    SkyBlue = 3,
}

impl CasingColor {
    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Black,
            2 => Self::DarkGray,
            3 => Self::SkyBlue,
            _ => Self::Silver,
        }
    }

    pub const fn name(&self) -> &'static str {
        match self {
            Self::Silver => "Silver",
            Self::Black => "Black",
            Self::DarkGray => "Dark Gray",
            Self::SkyBlue => "Sky Blue",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Contact {
    pub used: bool,
    pub name: [u8; 16],
    pub name_len: u8,
    pub number: [u8; 16],
    pub num_len: u8,
    pub speed_dial: u8, // 0 = none, 1..=9
}

impl Contact {
    pub const fn empty() -> Self {
        Self { used: false, name: [0; 16], name_len: 0, number: [0; 16], num_len: 0, speed_dial: 0 }
    }

    pub fn name_str(&self) -> &str {
        core::str::from_utf8(&self.name[..self.name_len as usize]).unwrap_or("")
    }

    pub fn number_str(&self) -> &str {
        core::str::from_utf8(&self.number[..self.num_len as usize]).unwrap_or("")
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CallRecord {
    pub used: bool,
    pub number: [u8; 16],
    pub num_len: u8,
    pub duration_secs: u16,
}

impl CallRecord {
    pub const fn empty() -> Self {
        Self { used: false, number: [0; 16], num_len: 0, duration_secs: 0 }
    }

    pub fn number_str(&self) -> &str {
        core::str::from_utf8(&self.number[..self.num_len as usize]).unwrap_or("")
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SmsMessage {
    pub used: bool,
    pub sender: [u8; 16],
    pub sender_len: u8,
    pub body: [u8; 64],
    pub body_len: u8,
    pub picture_id: u8, // 0 = none, 1..=4
    pub unread: bool,
    pub outgoing: bool,
}

impl SmsMessage {
    pub const fn empty() -> Self {
        Self {
            used: false,
            sender: [0; 16],
            sender_len: 0,
            body: [0; 64],
            body_len: 0,
            picture_id: 0,
            unread: false,
            outgoing: false,
        }
    }

    pub fn body_str(&self) -> &str {
        core::str::from_utf8(&self.body[..self.body_len as usize]).unwrap_or("")
    }
}

pub struct N500Fs {
    pub contacts: [Contact; MAX_CONTACTS],
    pub dialed: [CallRecord; MAX_DIALED],
    pub received: [CallRecord; MAX_RECEIVED],
    pub missed: [CallRecord; MAX_MISSED],
    pub sms: [SmsMessage; MAX_SMS],
    pub ringtone_idx: u8,
    pub vibrate: bool,
    pub silent: bool,
    pub font_scale: FontScale,
    pub led_color: LedColor,
    pub casing_color: CasingColor,
    pub band: GsmBand,
    pub high_score: u16,
}

impl N500Fs {
    pub const fn new() -> Self {
        Self {
            contacts: [Contact::empty(); MAX_CONTACTS],
            dialed: [CallRecord::empty(); MAX_DIALED],
            received: [CallRecord::empty(); MAX_RECEIVED],
            missed: [CallRecord::empty(); MAX_MISSED],
            sms: [SmsMessage::empty(); MAX_SMS],
            ringtone_idx: 0,
            vibrate: true,
            silent: false,
            font_scale: FontScale::Normal,
            led_color: LedColor::Blue,
            casing_color: CasingColor::Silver,
            band: GsmBand::Gsm900,
            high_score: 0,
        }
    }

    pub fn seed_defaults(&mut self) {
        let _ = self.add_contact(b"Emergency", b"112", 1);
        let _ = self.add_contact(b"Samsung Care", b"+82222550114", 2);
        let _ = self.add_contact(b"Voicemail", b"121", 3);
        let _ = self.store_sms(b"SAMSUNG", b"Welcome to N500!", 1, true, false);
    }

    pub fn add_contact(&mut self, name: &[u8], number: &[u8], speed_dial: u8) -> bool {
        if name.is_empty() || number.is_empty() {
            return false;
        }
        let mut i = 0;
        while i < MAX_CONTACTS {
            if !self.contacts[i].used {
                let mut c = Contact::empty();
                c.used = true;
                let nl = name.len().min(16);
                c.name[..nl].copy_from_slice(&name[..nl]);
                c.name_len = nl as u8;
                let pl = number.len().min(16);
                c.number[..pl].copy_from_slice(&number[..pl]);
                c.num_len = pl as u8;
                c.speed_dial = if speed_dial <= 9 { speed_dial } else { 0 };
                self.contacts[i] = c;
                return true;
            }
            i += 1;
        }
        false
    }

    pub fn find_speed_dial(&self, digit: u8) -> Option<&Contact> {
        if !(1..=9).contains(&digit) {
            return None;
        }
        self.contacts.iter().find(|c| c.used && c.speed_dial == digit)
    }

    pub fn contact_count(&self) -> usize {
        self.contacts.iter().filter(|c| c.used).count()
    }

    fn push_call_record<const N: usize>(list: &mut [CallRecord; N], number: &[u8], duration_secs: u16) {
        let mut i = N - 1;
        while i > 0 {
            list[i] = list[i - 1];
            i -= 1;
        }
        let mut rec = CallRecord::empty();
        rec.used = true;
        let n = number.len().min(16);
        rec.number[..n].copy_from_slice(&number[..n]);
        rec.num_len = n as u8;
        rec.duration_secs = duration_secs;
        list[0] = rec;
    }

    pub fn log_dialed(&mut self, number: &[u8], duration_secs: u16) {
        Self::push_call_record(&mut self.dialed, number, duration_secs);
    }

    pub fn log_received(&mut self, number: &[u8], duration_secs: u16) {
        Self::push_call_record(&mut self.received, number, duration_secs);
    }

    pub fn log_missed(&mut self, number: &[u8]) {
        Self::push_call_record(&mut self.missed, number, 0);
    }

    pub fn store_sms(
        &mut self,
        sender: &[u8],
        body: &[u8],
        picture_id: u8,
        unread: bool,
        outgoing: bool,
    ) -> bool {
        let mut i = 0;
        while i < MAX_SMS {
            if !self.sms[i].used {
                let mut m = SmsMessage::empty();
                m.used = true;
                let sl = sender.len().min(16);
                m.sender[..sl].copy_from_slice(&sender[..sl]);
                m.sender_len = sl as u8;
                let bl = body.len().min(64);
                m.body[..bl].copy_from_slice(&body[..bl]);
                m.body_len = bl as u8;
                m.picture_id = if picture_id <= 4 { picture_id } else { 0 };
                m.unread = unread;
                m.outgoing = outgoing;
                self.sms[i] = m;
                return true;
            }
            i += 1;
        }
        false
    }

    pub fn sms_count(&self) -> usize {
        self.sms.iter().filter(|m| m.used).count()
    }

    pub fn unread_sms_count(&self) -> usize {
        self.sms.iter().filter(|m| m.used && m.unread).count()
    }

    pub fn crc32(data: &[u8]) -> u32 {
        let mut crc: u32 = 0xFFFF_FFFF;
        let mut i = 0;
        while i < data.len() {
            crc ^= data[i] as u32;
            let mut b = 0;
            while b < 8 {
                let mask = (crc & 1).wrapping_neg();
                crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
                b += 1;
            }
            i += 1;
        }
        !crc
    }

    pub fn save_to_flash(&self, flash: &mut impl NorFlash) -> Result<(), FlashError> {
        flash.erase_sector(0)?;
        let mut buf = [0u8; 16];
        buf[0..4].copy_from_slice(&FS_MAGIC.to_le_bytes());
        buf[4] = self.ringtone_idx;
        buf[5] = self.casing_color as u8;
        buf[6] = self.led_color as u8;
        buf[7] = if self.silent { 1 } else { 0 } | if self.vibrate { 2 } else { 0 };
        buf[8] = self.font_scale as u8;
        buf[9] = match self.band {
            GsmBand::Gsm900 => 0,
            GsmBand::Gsm1800 => 1,
        };
        buf[10..12].copy_from_slice(&self.high_score.to_le_bytes());
        let crc = Self::crc32(&buf[0..12]);
        buf[12..16].copy_from_slice(&crc.to_le_bytes());
        flash.write(0, &buf)
    }

    pub fn load_from_flash(&mut self, flash: &impl NorFlash) -> Result<bool, FlashError> {
        let mut buf = [0u8; 16];
        flash.read(0, &mut buf)?;
        if u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]) != FS_MAGIC {
            return Ok(false);
        }
        if Self::crc32(&buf[0..12]) != u32::from_le_bytes([buf[12], buf[13], buf[14], buf[15]]) {
            return Ok(false);
        }
        self.ringtone_idx = buf[4] % 6;
        self.casing_color = CasingColor::from_u8(buf[5]);
        self.led_color = LedColor::from_u8(buf[6]);
        self.silent = (buf[7] & 1) != 0;
        self.vibrate = (buf[7] & 2) != 0;
        self.font_scale = if buf[8] == 2 { FontScale::Large } else { FontScale::Normal };
        self.band = if buf[9] == 1 { GsmBand::Gsm1800 } else { GsmBand::Gsm900 };
        self.high_score = u16::from_le_bytes([buf[10], buf[11]]);
        Ok(true)
    }
}

impl Default for N500Fs {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use n500_drivers::flash::RamFlash;

    #[test]
    fn enforces_n500_quotas_and_crc32() {
        let mut fs = N500Fs::new();
        for i in 0..MAX_CONTACTS {
            assert!(fs.add_contact(b"User", &[b'0' + (i % 10) as u8], 0));
        }
        assert!(!fs.add_contact(b"Extra", b"999", 0));
        assert_eq!(fs.contact_count(), 100);

        for i in 0..12 {
            fs.log_dialed(&[b'0' + (i % 10)], i as u16);
            fs.log_received(&[b'0' + (i % 10)], i as u16);
            fs.log_missed(&[b'0' + (i % 10)]);
        }
        assert_eq!(fs.dialed.len(), 10);
        assert_eq!(fs.received.len(), 10);
        assert_eq!(fs.missed.len(), 10);

        let mut flash = RamFlash::new();
        fs.casing_color = CasingColor::SkyBlue;
        fs.led_color = LedColor::Violet;
        fs.high_score = 42;
        fs.save_to_flash(&mut flash).unwrap();

        let mut loaded = N500Fs::new();
        assert!(loaded.load_from_flash(&flash).unwrap());
        assert_eq!(loaded.casing_color, CasingColor::SkyBlue);
        assert_eq!(loaded.led_color, LedColor::Violet);
        assert_eq!(loaded.high_score, 42);
    }
}
