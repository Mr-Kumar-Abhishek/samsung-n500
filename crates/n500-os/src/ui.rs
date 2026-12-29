use n500_drivers::audio::{MonoAudio, RINGTONE_COUNT, RINGTONE_NAMES};
use n500_drivers::gsm::{CallState, GsmBand, GsmModem};
use n500_drivers::keypad::{Key, KeyEvent};
use n500_drivers::lcd::{FontScale, LedColor, MonoFramebuffer, LCD_WIDTH};
use n500_drivers::pmu::BatteryState;
use n500_kernel::irq::{EventQueue, KernelEvent};
use n500_kernel::n500fs::{
    CasingColor, N500Fs, MAX_CONTACTS, MAX_DIALED, MAX_MISSED, MAX_RECEIVED, MAX_SMS, PICTURES,
    TEMPLATES,
};
use n500_kernel::timer::{ClockStyle, SysTimer};

use crate::at::AtParser;
use crate::games::{MoleWhack, SpaceDodger};
use crate::t9::T9Input;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallLogKind {
    Dialed,
    Received,
    Missed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Standby,
    Dialing,
    IncomingCall,
    InCall,
    AlarmRinging,
    MainMenu,
    Phonebook,
    SmsMenu,
    SmsInbox,
    SmsTemplates,
    SmsCompose,
    CallLogMenu,
    CallLogView(CallLogKind),
    WapBrowser,
    Organizer,
    GamesMenu,
    GameSpaceDodger,
    GameMoleWhack,
    SettingsMenu,
}

const MENU_ITEMS: [&str; 7] = [
    "1.Phonebook",
    "2.Messages",
    "3.Call Logs",
    "4.WAP",
    "5.Organizer",
    "6.Games",
    "7.Settings",
];

/// Top-level Samsung N500 OS state machine.
pub struct N500Os {
    pub fb: MonoFramebuffer,
    pub modem: GsmModem,
    pub audio: MonoAudio,
    pub battery: BatteryState,
    pub events: EventQueue<32>,
    pub timer: SysTimer,
    pub fs: N500Fs,
    pub at: AtParser,
    pub t9: T9Input,
    pub space_dodger: SpaceDodger,
    pub mole_whack: MoleWhack,
    pub screen: Screen,
    pub locked: bool,
    pub menu_idx: usize,
    pub sub_idx: usize,
    pub dial_buf: [u8; 16],
    pub dial_len: usize,
    pub wap_page: usize,
    pub calc_a: i32,
}

impl N500Os {
    pub const fn new() -> Self {
        Self {
            fb: MonoFramebuffer::new(),
            modem: GsmModem::new(),
            audio: MonoAudio::new(),
            battery: BatteryState::new(),
            events: EventQueue::new(),
            timer: SysTimer::new(),
            fs: N500Fs::new(),
            at: AtParser::new(),
            t9: T9Input::new(),
            space_dodger: SpaceDodger::new(),
            mole_whack: MoleWhack::new(),
            screen: Screen::Standby,
            locked: false,
            menu_idx: 0,
            sub_idx: 0,
            dial_buf: [0; 16],
            dial_len: 0,
            wap_page: 0,
            calc_a: 0,
        }
    }

    pub fn boot(&mut self) {
        if self.fs.contact_count() == 0 {
            self.fs.seed_defaults();
        }
        self.modem.band = self.fs.band;
        self.audio.ringtone_idx = self.fs.ringtone_idx;
        self.audio.vibrate = self.fs.vibrate;
        self.audio.silent = self.fs.silent;
        self.fb.led = self.fs.led_color;
        self.render();
    }

    pub fn dispatch_event(&mut self, ev: KernelEvent) {
        match ev {
            KernelEvent::Key(ke) => self.handle_key(ke),
            KernelEvent::Tick(ms) => self.handle_tick(ms),
            KernelEvent::IncomingCall(num, len) => {
                let n = (len as usize).min(16);
                self.modem.active_number[..n].copy_from_slice(&num[..n]);
                self.modem.active_num_len = n as u8;
                self.modem.call_state = CallState::Ringing;
                self.timer.wake_backlight();
                self.audio.play_ringtone(self.fs.ringtone_idx);
                self.screen = Screen::IncomingCall;
            }
            KernelEvent::IncomingSms => {
                let _ = self.fs.store_sms(b"NETWORK", b"N500 SMS", 2, true, false);
                self.timer.wake_backlight();
            }
            KernelEvent::AlarmTriggered => {
                self.audio.play_ringtone(self.fs.ringtone_idx);
                self.screen = Screen::AlarmRinging;
            }
            KernelEvent::BatteryLow => {
                self.audio.beep_key();
            }
        }
    }

    pub fn handle_tick(&mut self, ms: u32) {
        let in_call = self.modem.call_state == CallState::Active;
        let secs = self.timer.tick(ms, in_call);
        if secs > 0 {
            self.battery.tick_secs(secs, in_call);
            if self.timer.alarm_ringing && self.screen != Screen::AlarmRinging {
                self.audio.play_ringtone(self.fs.ringtone_idx);
                self.screen = Screen::AlarmRinging;
            }
            match self.screen {
                Screen::GameSpaceDodger => {
                    self.space_dodger.tick();
                    if self.space_dodger.score > self.fs.high_score {
                        self.fs.high_score = self.space_dodger.score;
                    }
                }
                Screen::GameMoleWhack => self.mole_whack.tick(),
                _ => {}
            }
        }
    }

    pub fn handle_key(&mut self, ke: KeyEvent) {
        self.timer.wake_backlight();
        self.audio.beep_key();

        if self.locked {
            if ke.key == Key::Hash && ke.long_press {
                self.locked = false;
            }
            return;
        }

        if self.screen == Screen::Standby && ke.key == Key::Hash && ke.long_press {
            self.locked = true;
            return;
        }

        match self.screen {
            Screen::Standby => self.on_standby_key(ke),
            Screen::Dialing => self.on_dialing_key(ke.key),
            Screen::IncomingCall => self.on_incoming_key(ke.key),
            Screen::InCall => {
                if ke.key == Key::End || ke.key == Key::SoftRight {
                    self.modem.hangup();
                    self.audio.stop();
                    self.dial_len = 0;
                    self.screen = Screen::Standby;
                }
            }
            Screen::AlarmRinging => {
                self.timer.alarm_ringing = false;
                self.audio.stop();
                self.screen = Screen::Standby;
            }
            Screen::MainMenu => self.on_main_menu_key(ke.key),
            Screen::Phonebook => self.on_phonebook_key(ke.key),
            Screen::SmsMenu => self.on_sms_menu_key(ke.key),
            Screen::SmsInbox => self.on_sms_inbox_key(ke.key),
            Screen::SmsTemplates => self.on_sms_templates_key(ke.key),
            Screen::SmsCompose => self.on_sms_compose_key(ke.key),
            Screen::CallLogMenu => self.on_call_log_menu_key(ke.key),
            Screen::CallLogView(kind) => self.on_call_log_view_key(ke.key, kind),
            Screen::WapBrowser => self.on_wap_key(ke.key),
            Screen::Organizer => self.on_organizer_key(ke.key),
            Screen::GamesMenu => self.on_games_menu_key(ke.key),
            Screen::GameSpaceDodger => {
                if ke.key == Key::End || ke.key == Key::SoftRight {
                    self.screen = Screen::GamesMenu;
                } else {
                    self.space_dodger.on_key(ke.key);
                }
            }
            Screen::GameMoleWhack => {
                if ke.key == Key::End || ke.key == Key::SoftRight {
                    self.screen = Screen::GamesMenu;
                } else {
                    self.mole_whack.on_key(ke.key);
                }
            }
            Screen::SettingsMenu => self.on_settings_key(ke.key),
        }
    }

    fn on_standby_key(&mut self, ke: KeyEvent) {
        if ke.long_press {
            if let Some(d) = ke.key.digit_char().filter(|&b| (b'1'..=b'9').contains(&b)) {
                if let Some(c) = self.fs.find_speed_dial(d - b'0').copied() {
                    let nl = c.num_len as usize;
                    if self.modem.dial(&c.number[..nl]) {
                        self.modem.answer();
                        self.timer.reset_call_timer();
                        self.fs.log_dialed(&c.number[..nl], 0);
                        self.screen = Screen::InCall;
                        return;
                    }
                }
            }
        }
        if let Some(ch) = ke.key.digit_char() {
            self.dial_buf[0] = ch;
            self.dial_len = 1;
            self.screen = Screen::Dialing;
            return;
        }
        match ke.key {
            Key::SoftLeft => {
                self.menu_idx = 0;
                self.screen = Screen::MainMenu;
            }
            Key::SoftRight => {
                self.sub_idx = 0;
                self.screen = Screen::Phonebook;
            }
            Key::Wap => {
                self.modem.csd_active = true;
                self.wap_page = 0;
                self.screen = Screen::WapBrowser;
            }
            Key::Call => {
                self.sub_idx = 0;
                self.screen = Screen::CallLogView(CallLogKind::Dialed);
            }
            Key::Up | Key::Down => {
                self.timer.clock_style = match self.timer.clock_style {
                    ClockStyle::Analog => ClockStyle::Digital,
                    ClockStyle::Digital => ClockStyle::Analog,
                };
            }
            _ => {}
        }
    }

    fn on_dialing_key(&mut self, key: Key) {
        if let Some(ch) = key.digit_char() {
            if self.dial_len < self.dial_buf.len() {
                self.dial_buf[self.dial_len] = ch;
                self.dial_len += 1;
            }
            return;
        }
        match key {
            Key::Call | Key::SoftLeft => {
                if self.dial_len > 0 {
                    let num = &self.dial_buf[..self.dial_len];
                    if self.modem.dial(num) {
                        self.modem.answer();
                        self.timer.reset_call_timer();
                        self.fs.log_dialed(num, 0);
                        self.screen = Screen::InCall;
                    }
                }
            }
            Key::Clear | Key::SoftRight => {
                if self.dial_len > 0 {
                    self.dial_len -= 1;
                }
                if self.dial_len == 0 {
                    self.screen = Screen::Standby;
                }
            }
            Key::End => {
                self.dial_len = 0;
                self.screen = Screen::Standby;
            }
            _ => {}
        }
    }

    fn on_incoming_key(&mut self, key: Key) {
        match key {
            Key::Call | Key::SoftLeft => {
                self.audio.stop();
                self.modem.answer();
                self.timer.reset_call_timer();
                let mut num = [0u8; 16];
                let n = self.modem.active_num_len as usize;
                num[..n].copy_from_slice(&self.modem.active_number[..n]);
                self.fs.log_received(&num[..n], 0);
                self.screen = Screen::InCall;
            }
            Key::End | Key::SoftRight => {
                self.audio.stop();
                let mut num = [0u8; 16];
                let n = self.modem.active_num_len as usize;
                num[..n].copy_from_slice(&self.modem.active_number[..n]);
                self.fs.log_missed(&num[..n]);
                self.modem.hangup();
                self.screen = Screen::Standby;
            }
            _ => {}
        }
    }

    fn open_menu_index(&mut self, idx: usize) {
        self.sub_idx = 0;
        self.screen = match idx {
            0 => Screen::Phonebook,
            1 => Screen::SmsMenu,
            2 => Screen::CallLogMenu,
            3 => {
                self.modem.csd_active = true;
                Screen::WapBrowser
            }
            4 => Screen::Organizer,
            5 => Screen::GamesMenu,
            _ => Screen::SettingsMenu,
        };
    }

    fn on_main_menu_key(&mut self, key: Key) {
        match key {
            Key::Num1 => self.open_menu_index(0),
            Key::Num2 => self.open_menu_index(1),
            Key::Num3 => self.open_menu_index(2),
            Key::Num4 => self.open_menu_index(3),
            Key::Num5 => self.open_menu_index(4),
            Key::Num6 => self.open_menu_index(5),
            Key::Num7 => self.open_menu_index(6),
            Key::Up => self.menu_idx = (self.menu_idx + 6) % 7,
            Key::Down => self.menu_idx = (self.menu_idx + 1) % 7,
            Key::SoftLeft => self.open_menu_index(self.menu_idx),
            Key::SoftRight | Key::End => self.screen = Screen::Standby,
            _ => {}
        }
    }

    fn on_phonebook_key(&mut self, key: Key) {
        let count = self.fs.contact_count();
        match key {
            Key::Up if count > 0 => self.sub_idx = (self.sub_idx + count - 1) % count,
            Key::Down if count > 0 => self.sub_idx = (self.sub_idx + 1) % count,
            Key::Call | Key::SoftLeft => {
                if let Some(c) = self.nth_used_contact(self.sub_idx).copied() {
                    let nl = c.num_len as usize;
                    if self.modem.dial(&c.number[..nl]) {
                        self.modem.answer();
                        self.timer.reset_call_timer();
                        self.fs.log_dialed(&c.number[..nl], 0);
                        self.screen = Screen::InCall;
                    }
                }
            }
            Key::SoftRight => self.screen = Screen::MainMenu,
            Key::End => self.screen = Screen::Standby,
            _ => {}
        }
    }

    fn on_sms_menu_key(&mut self, key: Key) {
        match key {
            Key::Up => self.sub_idx = (self.sub_idx + 2) % 3,
            Key::Down => self.sub_idx = (self.sub_idx + 1) % 3,
            Key::SoftLeft => match self.sub_idx {
                0 => {
                    self.sub_idx = 0;
                    self.screen = Screen::SmsInbox;
                }
                1 => {
                    self.t9.clear();
                    self.screen = Screen::SmsCompose;
                }
                _ => {
                    self.sub_idx = 0;
                    self.screen = Screen::SmsTemplates;
                }
            },
            Key::SoftRight => self.screen = Screen::MainMenu,
            Key::End => self.screen = Screen::Standby,
            _ => {}
        }
    }

    fn on_sms_inbox_key(&mut self, key: Key) {
        let count = self.fs.sms_count();
        match key {
            Key::Up if count > 0 => self.sub_idx = (self.sub_idx + count - 1) % count,
            Key::Down if count > 0 => self.sub_idx = (self.sub_idx + 1) % count,
            Key::SoftRight => {
                self.sub_idx = 0;
                self.screen = Screen::SmsMenu;
            }
            Key::End => self.screen = Screen::Standby,
            _ => {}
        }
    }

    fn on_sms_templates_key(&mut self, key: Key) {
        match key {
            Key::Up => self.sub_idx = (self.sub_idx + TEMPLATES.len() - 1) % TEMPLATES.len(),
            Key::Down => self.sub_idx = (self.sub_idx + 1) % TEMPLATES.len(),
            Key::SoftLeft => {
                let tpl = TEMPLATES[self.sub_idx % TEMPLATES.len()].as_bytes();
                let _ = self.fs.store_sms(b"ME", tpl, 1, false, true);
                self.sub_idx = 0;
                self.screen = Screen::SmsMenu;
            }
            Key::SoftRight => {
                self.sub_idx = 2;
                self.screen = Screen::SmsMenu;
            }
            Key::End => self.screen = Screen::Standby,
            _ => {}
        }
    }

    fn on_sms_compose_key(&mut self, key: Key) {
        match key {
            Key::SoftLeft => {
                self.t9.commit_word();
                if !self.t9.full_text().is_empty() {
                    let body = self.t9.full_text().as_bytes();
                    let _ = self.fs.store_sms(b"ME", body, 0, false, true);
                    self.t9.clear();
                    self.screen = Screen::SmsMenu;
                }
            }
            Key::SoftRight => {
                self.sub_idx = 1;
                self.screen = Screen::SmsMenu;
            }
            Key::End => self.screen = Screen::Standby,
            _ => self.t9.press(key),
        }
    }

    fn on_call_log_menu_key(&mut self, key: Key) {
        match key {
            Key::Up => self.sub_idx = (self.sub_idx + 2) % 3,
            Key::Down => self.sub_idx = (self.sub_idx + 1) % 3,
            Key::SoftLeft => {
                let kind = match self.sub_idx {
                    0 => CallLogKind::Dialed,
                    1 => CallLogKind::Received,
                    _ => CallLogKind::Missed,
                };
                self.sub_idx = 0;
                self.screen = Screen::CallLogView(kind);
            }
            Key::SoftRight => self.screen = Screen::MainMenu,
            Key::End => self.screen = Screen::Standby,
            _ => {}
        }
    }

    fn on_call_log_view_key(&mut self, key: Key, kind: CallLogKind) {
        let cap = match kind {
            CallLogKind::Dialed => MAX_DIALED,
            CallLogKind::Received => MAX_RECEIVED,
            CallLogKind::Missed => MAX_MISSED,
        };
        match key {
            Key::Up => self.sub_idx = (self.sub_idx + cap - 1) % cap,
            Key::Down => self.sub_idx = (self.sub_idx + 1) % cap,
            Key::SoftRight => {
                self.sub_idx = 0;
                self.screen = Screen::CallLogMenu;
            }
            Key::End => self.screen = Screen::Standby,
            _ => {}
        }
    }

    fn on_wap_key(&mut self, key: Key) {
        match key {
            Key::Up => self.wap_page = (self.wap_page + 2) % 3,
            Key::Down | Key::SoftLeft => self.wap_page = (self.wap_page + 1) % 3,
            Key::SoftRight => {
                self.modem.csd_active = false;
                self.screen = Screen::MainMenu;
            }
            Key::End => {
                self.modem.csd_active = false;
                self.screen = Screen::Standby;
            }
            _ => {}
        }
    }

    fn on_organizer_key(&mut self, key: Key) {
        match key {
            Key::SoftLeft => self.timer.alarm_enabled = !self.timer.alarm_enabled,
            Key::Up => self.timer.alarm_hour = (self.timer.alarm_hour + 1) % 24,
            Key::Down => self.timer.alarm_min = (self.timer.alarm_min + 15) % 60,
            Key::Num1
            | Key::Num2
            | Key::Num3
            | Key::Num4
            | Key::Num5
            | Key::Num6
            | Key::Num7
            | Key::Num8
            | Key::Num9 => {
                if let Some(d) = key.digit_char() {
                    self.calc_a = self.calc_a.saturating_add((d - b'0') as i32);
                }
            }
            Key::Clear => self.calc_a = 0,
            Key::SoftRight => self.screen = Screen::MainMenu,
            Key::End => self.screen = Screen::Standby,
            _ => {}
        }
    }

    fn on_games_menu_key(&mut self, key: Key) {
        match key {
            Key::Up | Key::Down => self.sub_idx = (self.sub_idx + 1) % 2,
            Key::SoftLeft => {
                if self.sub_idx == 0 {
                    self.space_dodger.reset();
                    self.screen = Screen::GameSpaceDodger;
                } else {
                    self.mole_whack.reset();
                    self.screen = Screen::GameMoleWhack;
                }
            }
            Key::SoftRight => self.screen = Screen::MainMenu,
            Key::End => self.screen = Screen::Standby,
            _ => {}
        }
    }

    fn on_settings_key(&mut self, key: Key) {
        match key {
            Key::Up => self.sub_idx = (self.sub_idx + 5) % 6,
            Key::Down => self.sub_idx = (self.sub_idx + 1) % 6,
            Key::SoftLeft => match self.sub_idx {
                0 => {
                    self.timer.clock_style = match self.timer.clock_style {
                        ClockStyle::Analog => ClockStyle::Digital,
                        ClockStyle::Digital => ClockStyle::Analog,
                    };
                }
                1 => {
                    self.fs.font_scale = match self.fs.font_scale {
                        FontScale::Normal => FontScale::Large,
                        FontScale::Large => FontScale::Normal,
                    };
                }
                2 => {
                    let next = ((self.fs.led_color as u8) + 1) % 6;
                    self.fs.led_color = LedColor::from_u8(next);
                }
                3 => {
                    self.fs.ringtone_idx = (self.fs.ringtone_idx + 1) % (RINGTONE_COUNT as u8);
                    self.audio.play_ringtone(self.fs.ringtone_idx);
                }
                4 => {
                    self.fs.band = match self.fs.band {
                        GsmBand::Gsm900 => GsmBand::Gsm1800,
                        GsmBand::Gsm1800 => GsmBand::Gsm900,
                    };
                    self.modem.band = self.fs.band;
                }
                _ => {
                    let next = ((self.fs.casing_color as u8) + 1) % 4;
                    self.fs.casing_color = CasingColor::from_u8(next);
                }
            },
            Key::SoftRight => {
                self.audio.stop();
                self.screen = Screen::MainMenu;
            }
            Key::End => {
                self.audio.stop();
                self.screen = Screen::Standby;
            }
            _ => {}
        }
    }

    fn nth_used_contact(&self, n: usize) -> Option<&n500_kernel::n500fs::Contact> {
        let count = self.fs.contact_count();
        if count == 0 {
            return None;
        }
        let target = n % count;
        let mut seen = 0;
        let mut i = 0;
        while i < MAX_CONTACTS {
            if self.fs.contacts[i].used {
                if seen == target {
                    return Some(&self.fs.contacts[i]);
                }
                seen += 1;
            }
            i += 1;
        }
        None
    }

    fn nth_used_sms(&self, n: usize) -> Option<&n500_kernel::n500fs::SmsMessage> {
        let count = self.fs.sms_count();
        if count == 0 {
            return None;
        }
        let target = n % count;
        let mut seen = 0;
        let mut i = 0;
        while i < MAX_SMS {
            if self.fs.sms[i].used {
                if seen == target {
                    return Some(&self.fs.sms[i]);
                }
                seen += 1;
            }
            i += 1;
        }
        None
    }

    fn draw_status_bar(&mut self) {
        let sig = self.modem.signal_bars();
        let mut i = 0;
        while i < sig as usize {
            self.fb.fill_rect(2 + i * 3, 6 - i, 2, 2 + i, true);
            i += 1;
        }
        if self.fs.unread_sms_count() > 0 {
            self.fb.draw_rect(20, 2, 8, 5, true);
        }
        if self.timer.alarm_enabled {
            self.fb.draw_str(34, 1, "AL", FontScale::Normal, true);
        }
        if self.modem.csd_active {
            self.fb.draw_str(50, 1, "WAP", FontScale::Normal, true);
        }
        let bat = self.battery.bars();
        self.fb.draw_rect(112, 2, 13, 6, true);
        self.fb.fill_rect(114, 4, (bat as usize) * 2 + 1, 2, true);
    }

    fn draw_softkeys(&mut self, left: &str, right: &str) {
        self.fb.draw_line(0, 54, 127, 54, true);
        self.fb.draw_str(2, 56, left, FontScale::Normal, true);
        let rx = LCD_WIDTH.saturating_sub(right.len() * 6 + 2);
        self.fb.draw_str(rx, 56, right, FontScale::Normal, true);
    }

    fn draw_analog_clock(&mut self, cx: i32, cy: i32) {
        self.fb.draw_circle(cx, cy, 16, true);
        // 12, 3, 6, 9 tick marks
        self.fb.set_pixel(cx as usize, (cy - 14) as usize, true);
        self.fb.set_pixel((cx + 14) as usize, cy as usize, true);
        self.fb.set_pixel(cx as usize, (cy + 14) as usize, true);
        self.fb.set_pixel((cx - 14) as usize, cy as usize, true);
        // Hour & minute hand approximations (12-sector lookup)
        let h_idx = (self.timer.hours % 12) as usize;
        let m_idx = (self.timer.minutes / 5) as usize;
        const DX: [i32; 12] = [0, 5, 9, 10, 9, 5, 0, -5, -9, -10, -9, -5];
        const DY: [i32; 12] = [-10, -9, -5, 0, 5, 9, 10, 9, 5, 0, -5, -9];
        self.fb.draw_line(cx, cy, cx + DX[h_idx] / 2, cy + DY[h_idx] / 2, true);
        self.fb.draw_line(cx, cy, cx + DX[m_idx], cy + DY[m_idx], true);
    }

    fn fmt_hhmm(&self) -> [u8; 5] {
        [
            b'0' + (self.timer.hours / 10),
            b'0' + (self.timer.hours % 10),
            b':',
            b'0' + (self.timer.minutes / 10),
            b'0' + (self.timer.minutes % 10),
        ]
    }

    pub fn render(&mut self) {
        self.fb.clear();
        self.fb.blue_backlight = self.timer.backlight_on;
        self.fb.led = if self.timer.alarm_ringing {
            LedColor::Red
        } else if self.fs.unread_sms_count() > 0 {
            LedColor::Amber
        } else {
            self.fs.led_color
        };

        if self.locked {
            self.draw_status_bar();
            self.fb.draw_str(18, 22, "KEYS LOCKED", FontScale::Normal, true);
            self.fb.draw_str(30, 34, "HOLD #", FontScale::Normal, true);
            return;
        }

        match self.screen {
            Screen::Standby => {
                self.draw_status_bar();
                self.fb.draw_str(4, 12, "SAMSUNG", FontScale::Normal, true);
                match self.timer.clock_style {
                    ClockStyle::Analog => {
                        self.draw_analog_clock(96, 32);
                        let t = self.fmt_hhmm();
                        let ts = core::str::from_utf8(&t).unwrap_or("10:10");
                        self.fb.draw_str(6, 26, ts, self.fs.font_scale, true);
                    }
                    ClockStyle::Digital => {
                        let t = self.fmt_hhmm();
                        let ts = core::str::from_utf8(&t).unwrap_or("10:10");
                        self.fb.draw_str(28, 24, ts, FontScale::Large, true);
                    }
                }
                self.draw_softkeys("Menu", "Names");
            }
            Screen::Dialing => {
                self.draw_status_bar();
                let num = core::str::from_utf8(&self.dial_buf[..self.dial_len]).unwrap_or("");
                self.fb.draw_str(4, 20, num, FontScale::Large, true);
                self.draw_softkeys("Call", "Clear");
            }
            Screen::IncomingCall => {
                self.fb.draw_str(16, 14, "INCOMING CALL", FontScale::Normal, true);
                self.fb.draw_str(16, 28, self.modem.active_number_str(), FontScale::Normal, true);
                self.draw_softkeys("Answer", "Reject");
            }
            Screen::InCall => {
                self.draw_status_bar();
                self.fb.draw_str(8, 18, self.modem.active_number_str(), FontScale::Normal, true);
                self.fb.draw_str(8, 32, "IN CALL", FontScale::Normal, true);
                self.draw_softkeys("", "End");
            }
            Screen::AlarmRinging => {
                self.fb.draw_str(20, 22, "ALARM!", FontScale::Large, true);
                self.draw_softkeys("Stop", "Stop");
            }
            Screen::MainMenu => {
                self.draw_status_bar();
                self.fb.draw_str(30, 12, "MAIN MENU", FontScale::Normal, true);
                self.fb.draw_str(10, 28, MENU_ITEMS[self.menu_idx % 7], self.fs.font_scale, true);
                self.draw_softkeys("OK", "Back");
            }
            Screen::Phonebook => {
                self.fb.draw_str(2, 2, "PHONEBOOK (100)", FontScale::Normal, true);
                if let Some(c) = self.nth_used_contact(self.sub_idx).copied() {
                    self.fb.draw_str(4, 20, c.name_str(), FontScale::Normal, true);
                    self.fb.draw_str(4, 32, c.number_str(), FontScale::Normal, true);
                }
                self.draw_softkeys("Call", "Back");
            }
            Screen::SmsMenu => {
                self.fb.draw_str(2, 2, "MESSAGES", FontScale::Normal, true);
                let label = match self.sub_idx {
                    0 => "1.Inbox",
                    1 => "2.Write T9",
                    _ => "3.Templates",
                };
                self.fb.draw_str(8, 26, label, FontScale::Normal, true);
                self.draw_softkeys("OK", "Back");
            }
            Screen::SmsInbox => {
                self.fb.draw_str(2, 2, "INBOX", FontScale::Normal, true);
                if let Some(m) = self.nth_used_sms(self.sub_idx).copied() {
                    if m.picture_id > 0 && (m.picture_id as usize) <= PICTURES.len() {
                        self.fb.draw_bitmap_16x16(4, 16, &PICTURES[(m.picture_id as usize) - 1]);
                        self.fb.draw_str(24, 20, m.body_str(), FontScale::Normal, true);
                    } else {
                        self.fb.draw_str(4, 20, m.body_str(), FontScale::Normal, true);
                    }
                }
                self.draw_softkeys("", "Back");
            }
            Screen::SmsTemplates => {
                self.fb.draw_str(2, 2, "TEMPLATES", FontScale::Normal, true);
                self.fb.draw_str(4, 24, TEMPLATES[self.sub_idx % TEMPLATES.len()], FontScale::Normal, true);
                self.draw_softkeys("Send", "Back");
            }
            Screen::SmsCompose => {
                self.fb.draw_str(2, 2, "T9 SMS", FontScale::Normal, true);
                self.fb.draw_str(4, 18, self.t9.full_text(), FontScale::Normal, true);
                self.fb.draw_str(4, 32, self.t9.current_word(), FontScale::Normal, true);
                self.draw_softkeys("Send", "Back");
            }
            Screen::CallLogMenu => {
                self.fb.draw_str(2, 2, "CALL LOGS", FontScale::Normal, true);
                let label = match self.sub_idx {
                    0 => "1.Dialed (10)",
                    1 => "2.Received (10)",
                    _ => "3.Missed (10)",
                };
                self.fb.draw_str(8, 26, label, FontScale::Normal, true);
                self.draw_softkeys("OK", "Back");
            }
            Screen::CallLogView(kind) => {
                let (title, list): (&str, &[n500_kernel::n500fs::CallRecord]) = match kind {
                    CallLogKind::Dialed => ("DIALED", &self.fs.dialed),
                    CallLogKind::Received => ("RECEIVED", &self.fs.received),
                    CallLogKind::Missed => ("MISSED", &self.fs.missed),
                };
                self.fb.draw_str(2, 2, title, FontScale::Normal, true);
                let rec = list[self.sub_idx % list.len()];
                self.fb.draw_str(4, 24, if rec.used { rec.number_str() } else { "Empty" }, FontScale::Normal, true);
                self.draw_softkeys("", "Back");
            }
            Screen::WapBrowser => {
                self.draw_status_bar();
                self.fb.draw_str(2, 12, "WAP 1.1 CSD", FontScale::Normal, true);
                let body = match self.wap_page {
                    0 => "wap.samsung.com",
                    1 => "News: N500 Ready",
                    _ => "Ringtones & Pics",
                };
                self.fb.draw_str(4, 28, body, FontScale::Normal, true);
                self.draw_softkeys("Next", "Back");
            }
            Screen::Organizer => {
                self.fb.draw_str(2, 2, "ORGANIZER", FontScale::Normal, true);
                self.fb.draw_str(4, 18, if self.timer.alarm_enabled { "ALARM: ON" } else { "ALARM: OFF" }, FontScale::Normal, true);
                self.fb.draw_str(4, 32, "CALC READY", FontScale::Normal, true);
                self.draw_softkeys("Toggle", "Back");
            }
            Screen::GamesMenu => {
                self.fb.draw_str(2, 2, "GAMES", FontScale::Normal, true);
                self.fb.draw_str(8, 24, if self.sub_idx == 0 { "1.Space Dodger" } else { "2.Mole Whack" }, FontScale::Normal, true);
                self.draw_softkeys("Play", "Back");
            }
            Screen::GameSpaceDodger => self.space_dodger.render(&mut self.fb),
            Screen::GameMoleWhack => self.mole_whack.render(&mut self.fb),
            Screen::SettingsMenu => {
                self.fb.draw_str(2, 2, "SETTINGS", FontScale::Normal, true);
                let item = match self.sub_idx {
                    0 => match self.timer.clock_style {
                        ClockStyle::Analog => "Clock: Analog",
                        ClockStyle::Digital => "Clock: Digital",
                    },
                    1 => match self.fs.font_scale {
                        FontScale::Normal => "Font: Normal",
                        FontScale::Large => "Font: Large",
                    },
                    2 => self.fs.led_color.name(),
                    3 => RINGTONE_NAMES[self.fs.ringtone_idx as usize % RINGTONE_COUNT],
                    4 => match self.fs.band {
                        GsmBand::Gsm900 => "Band: GSM 900",
                        GsmBand::Gsm1800 => "Band: GSM 1800",
                    },
                    _ => self.fs.casing_color.name(),
                };
                self.fb.draw_str(8, 26, item, FontScale::Normal, true);
                self.draw_softkeys("Change", "Back");
            }
        }
    }
}

impl Default for N500Os {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boot_shortcuts_speed_dial_and_games() {
        let mut os = N500Os::new();
        os.boot();
        assert!(os.fb.as_bytes().iter().any(|&b| b != 0));

        // Long-press 1 -> Speed dial Emergency (112)
        os.handle_key(KeyEvent::long_press(Key::Num1));
        assert_eq!(os.screen, Screen::InCall);
        assert_eq!(os.fs.dialed[0].number_str(), "112");
        os.handle_key(KeyEvent::press(Key::End));
        assert_eq!(os.screen, Screen::Standby);

        // Main menu shortcut 6 -> Games
        os.handle_key(KeyEvent::press(Key::SoftLeft));
        os.handle_key(KeyEvent::press(Key::Num6));
        assert_eq!(os.screen, Screen::GamesMenu);
    }
}
