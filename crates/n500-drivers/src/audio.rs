use n500_arch::mmio::WriteOnly;

const AUDIO_FREQ_REG: usize = 0x5000_4000;
const AUDIO_CTRL_REG: usize = 0x5000_4004;

pub const RINGTONE_COUNT: usize = 6;
pub const RINGTONE_NAMES: [&str; RINGTONE_COUNT] = [
    "Samsung 1",
    "Blue Sky",
    "Classic",
    "Chime",
    "Techno",
    "User Tone",
];

/// Monophonic buzzer + vibration motor (no loudspeaker, no 3.5mm jack).
#[derive(Debug, Clone, Copy)]
pub struct MonoAudio {
    pub ringtone_idx: u8,
    pub vibrate: bool,
    pub silent: bool,
    pub playing: bool,
    pub current_hz: u16,
}

impl MonoAudio {
    pub const fn new() -> Self {
        Self {
            ringtone_idx: 0,
            vibrate: true,
            silent: false,
            playing: false,
            current_hz: 0,
        }
    }

    pub fn play_ringtone(&mut self, idx: u8) {
        self.ringtone_idx = idx % (RINGTONE_COUNT as u8);
        if self.silent {
            self.stop();
            return;
        }
        self.playing = true;
        self.current_hz = match self.ringtone_idx {
            0 => 880,
            1 => 987,
            2 => 1046,
            3 => 1174,
            4 => 1318,
            _ => 784,
        };
    }

    pub fn beep_key(&mut self) {
        if !self.silent {
            self.current_hz = 2000;
        }
    }

    pub fn stop(&mut self) {
        self.playing = false;
        self.current_hz = 0;
    }

    pub unsafe fn flush_to_hardware(audio: &Self) {
        let ctrl = if audio.playing && !audio.silent { 1 } else { 0 }
            | if audio.playing && audio.vibrate { 2 } else { 0 };
        unsafe {
            WriteOnly::<u32>::new(AUDIO_FREQ_REG).write(audio.current_hz as u32);
            WriteOnly::<u32>::new(AUDIO_CTRL_REG).write(ctrl);
        }
    }
}

impl Default for MonoAudio {
    fn default() -> Self {
        Self::new()
    }
}
