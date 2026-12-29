use n500_arch::mmio::ReadOnly;

const PMU_STATUS_REG: usize = 0x5000_5000;

/// Samsung N500 removable Li-Ion battery: 120 h standby, 3 h 30 min (210 min) talk time.
pub const LI_ION_MAH: u16 = 800;
pub const STANDBY_HOURS: u16 = 120;
pub const TALK_MINUTES: u16 = 210;

const STANDBY_SECS_FULL: u32 = (STANDBY_HOURS as u32) * 3600; // 432,000 s
const TALK_SECS_FULL: u32 = (TALK_MINUTES as u32) * 60; // 12,600 s

#[derive(Debug, Clone, Copy)]
pub struct BatteryState {
    pub charge_bp: u32,
    pub charging: bool,
    pub standby_secs: u32,
    pub talk_secs: u32,
}

impl BatteryState {
    pub const fn new() -> Self {
        Self {
            charge_bp: 10_000,
            charging: false,
            standby_secs: 0,
            talk_secs: 0,
        }
    }

    pub fn tick_secs(&mut self, secs: u32, in_call: bool) {
        if self.charging {
            self.charge_bp = (self.charge_bp + secs.saturating_mul(25)).min(10_000);
            return;
        }
        if in_call {
            self.talk_secs = self.talk_secs.saturating_add(secs);
            let drain = (secs.saturating_mul(10_000)) / TALK_SECS_FULL;
            self.charge_bp = self.charge_bp.saturating_sub(drain.max(1));
        } else {
            self.standby_secs = self.standby_secs.saturating_add(secs);
            let drain = (secs.saturating_mul(10_000)) / STANDBY_SECS_FULL;
            if drain > 0 {
                self.charge_bp = self.charge_bp.saturating_sub(drain);
            }
        }
    }

    pub fn level_pct(&self) -> u8 {
        ((self.charge_bp / 100).min(100)) as u8
    }

    pub fn millivolts(&self) -> u16 {
        3200 + ((self.charge_bp * 1000) / 10_000) as u16
    }

    pub fn bars(&self) -> u8 {
        match self.level_pct() {
            0..=9 => 0,
            10..=29 => 1,
            30..=54 => 2,
            55..=79 => 3,
            _ => 4,
        }
    }

    pub fn is_low(&self) -> bool {
        self.level_pct() <= 10 && !self.charging
    }
}

impl Default for BatteryState {
    fn default() -> Self {
        Self::new()
    }
}

pub struct PmuDriver;

impl PmuDriver {
    pub const fn new() -> Self {
        Self
    }

    pub unsafe fn is_charging(&self) -> bool {
        (unsafe { ReadOnly::<u32>::new(PMU_STATUS_REG).read() } & 0x1) != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn li_ion_120h_standby_and_210m_talk() {
        let mut bat = BatteryState::new();
        bat.tick_secs(60 * 3600, false); // 60h standby -> ~50%
        assert!((49..=51).contains(&bat.level_pct()));
        bat.tick_secs(105 * 60, true); // 1h45m talk -> ~0%
        assert!(bat.is_low());
    }
}
