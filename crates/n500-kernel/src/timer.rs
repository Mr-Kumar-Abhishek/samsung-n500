#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ClockStyle {
    Digital = 0,
    Analog = 1,
}

/// 1 kHz system timer with real-time Clock (Digital & Analog) and Alarm.
#[derive(Debug, Clone, Copy)]
pub struct SysTimer {
    pub uptime_ms: u64,
    pub backlight_on: bool,
    pub backlight_idle_ms: u32,
    pub backlight_timeout_ms: u32,
    pub call_duration_ms: u32,
    pub sec_accum_ms: u32,
    pub hours: u8,
    pub minutes: u8,
    pub seconds: u8,
    pub clock_style: ClockStyle,
    pub alarm_enabled: bool,
    pub alarm_hour: u8,
    pub alarm_min: u8,
    pub alarm_ringing: bool,
}

impl SysTimer {
    pub const fn new() -> Self {
        Self {
            uptime_ms: 0,
            backlight_on: true,
            backlight_idle_ms: 0,
            backlight_timeout_ms: 15_000,
            call_duration_ms: 0,
            sec_accum_ms: 0,
            hours: 10,
            minutes: 10,
            seconds: 0,
            clock_style: ClockStyle::Analog,
            alarm_enabled: true,
            alarm_hour: 7,
            alarm_min: 0,
            alarm_ringing: false,
        }
    }

    pub fn wake_backlight(&mut self) {
        self.backlight_on = true;
        self.backlight_idle_ms = 0;
    }

    pub fn reset_call_timer(&mut self) {
        self.call_duration_ms = 0;
    }

    pub fn call_duration_secs(&self) -> u16 {
        (self.call_duration_ms / 1000) as u16
    }

    pub fn advance_secs(&mut self, mut secs: u32) {
        while secs > 0 {
            secs -= 1;
            self.seconds += 1;
            if self.seconds >= 60 {
                self.seconds = 0;
                self.minutes += 1;
                if self.minutes >= 60 {
                    self.minutes = 0;
                    self.hours = (self.hours + 1) % 24;
                }
                if self.alarm_enabled && self.hours == self.alarm_hour && self.minutes == self.alarm_min {
                    self.alarm_ringing = true;
                }
            }
        }
    }

    pub fn tick(&mut self, ms: u32, in_call: bool) -> u32 {
        self.uptime_ms = self.uptime_ms.saturating_add(ms as u64);
        if self.backlight_on {
            self.backlight_idle_ms = self.backlight_idle_ms.saturating_add(ms);
            if self.backlight_idle_ms >= self.backlight_timeout_ms {
                self.backlight_on = false;
            }
        }
        if in_call {
            self.call_duration_ms = self.call_duration_ms.saturating_add(ms);
        }
        self.sec_accum_ms = self.sec_accum_ms.saturating_add(ms);
        let secs = self.sec_accum_ms / 1000;
        self.sec_accum_ms %= 1000;
        if secs > 0 {
            self.advance_secs(secs);
        }
        secs
    }
}

impl Default for SysTimer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_rollover_and_alarm_trigger() {
        let mut t = SysTimer::new();
        t.hours = 6;
        t.minutes = 59;
        t.seconds = 58;
        t.alarm_enabled = true;
        t.alarm_hour = 7;
        t.alarm_min = 0;
        t.tick(2000, false);
        assert_eq!((t.hours, t.minutes, t.seconds), (7, 0, 0));
        assert!(t.alarm_ringing);
    }
}
