use n500_drivers::flash::{FlashError, NorFlash};
use n500_drivers::gsm::CallState;
use n500_drivers::keypad::KeyEvent;
use n500_kernel::{
    CapError, CapSet, IpcEndpoint, IrqRing, IrqSource, Message, Scheduler, SramBudget,
    TaskControlBlock,
};

use crate::ui::{N500Os, Screen};

pub const TASK_DISPLAY_UI: u8 = 1;
pub const TASK_TELEPHONY: u8 = 2;
pub const TASK_MESSAGING_WAP: u8 = 3;
pub const TASK_ORGANIZER_GAMES: u8 = 4;
pub const TASK_POWER_STORAGE: u8 = 5;

pub const OPCODE_INCOMING_CALL: u16 = 0x01;
pub const OPCODE_ALARM_IRQ: u16 = 0x02;
pub const OPCODE_INCOMING_SMS: u16 = 0x03;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameTitle {
    SpaceDodger,
    MoleWhack,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameStatus {
    Idle,
    Running(GameTitle),
    PausedForCall(GameTitle),
}

/// Isolated capability micro-kernel + 5 user-space servers for the 2002 Samsung N500.
pub struct N500System {
    pub scheduler: Scheduler<8>,
    pub ipc_ui: IpcEndpoint<16>,
    pub ipc_telephony: IpcEndpoint<16>,
    pub irq_ring: IrqRing<16>,
    pub sram: SramBudget,
    pub os: N500Os,
    pub game_status: GameStatus,

    pub ui_caps: CapSet,
    pub telephony_caps: CapSet,
    pub messaging_wap_caps: CapSet,
    pub organizer_games_caps: CapSet,
    pub power_storage_caps: CapSet,
}

impl Default for N500System {
    fn default() -> Self {
        Self::new()
    }
}

impl N500System {
    pub const fn new() -> Self {
        Self {
            scheduler: Scheduler::new(),
            ipc_ui: IpcEndpoint::new(),
            ipc_telephony: IpcEndpoint::new(),
            irq_ring: IrqRing::new(),
            sram: SramBudget::new(),
            os: N500Os::new(),
            game_status: GameStatus::Idle,

            ui_caps: CapSet::DISPLAY.union(CapSet::KEYPAD),
            telephony_caps: CapSet::MODEM.union(CapSet::AUDIO).union(CapSet::FS),
            messaging_wap_caps: CapSet::MODEM.union(CapSet::FS),
            organizer_games_caps: CapSet::DISPLAY.union(CapSet::AUDIO).union(CapSet::FS),
            power_storage_caps: CapSet::PMU.union(CapSet::FLASH).union(CapSet::SERIAL).union(CapSet::FS),
        }
    }

    pub fn boot(&mut self) {
        let _ = self.sram.alloc(16 * 1024);
        let _ = self.scheduler.spawn(TaskControlBlock::new(
            TASK_TELEPHONY,
            "telephony_gsm",
            40,
            self.telephony_caps,
        ));
        let _ = self.scheduler.spawn(TaskControlBlock::new(
            TASK_DISPLAY_UI,
            "display_128x64",
            30,
            self.ui_caps,
        ));
        let _ = self.scheduler.spawn(TaskControlBlock::new(
            TASK_MESSAGING_WAP,
            "sms_wap_csd",
            25,
            self.messaging_wap_caps,
        ));
        let _ = self.scheduler.spawn(TaskControlBlock::new(
            TASK_ORGANIZER_GAMES,
            "organizer_games",
            20,
            self.organizer_games_caps,
        ));
        let _ = self.scheduler.spawn(TaskControlBlock::new(
            TASK_POWER_STORAGE,
            "pmu_n500fs",
            15,
            self.power_storage_caps,
        ));
        self.os.boot();
    }

    pub fn tick(&mut self, ms: u32) {
        while let Some(irq) = self.irq_ring.poll() {
            match irq {
                IrqSource::Modem => {
                    let _ = self.ipc_ui.send(Message::new(TASK_TELEPHONY, OPCODE_INCOMING_CALL, 0, 0));
                }
                IrqSource::Alarm => {
                    let _ = self.ipc_ui.send(Message::new(TASK_ORGANIZER_GAMES, OPCODE_ALARM_IRQ, 0, 0));
                }
                IrqSource::ServiceUart => {
                    let _ = self.ipc_telephony.send(Message::new(TASK_POWER_STORAGE, OPCODE_INCOMING_SMS, 0, 0));
                }
                IrqSource::TimerTick | IrqSource::Keypad | IrqSource::Pmu => {}
            }
        }
        self.os.handle_tick(ms);
        self.os.render();
    }

    pub fn send_key_from_server(&mut self, caller: CapSet, ke: KeyEvent) -> Result<(), CapError> {
        caller.require(CapSet::KEYPAD)?;
        let _ = self.irq_ring.raise(IrqSource::Keypad);
        self.os.handle_key(ke);
        self.os.render();
        Ok(())
    }

    pub fn start_game(&mut self, caller: CapSet, game: GameTitle) -> Result<(), CapError> {
        caller.require(CapSet::DISPLAY)?;
        self.game_status = GameStatus::Running(game);
        self.os.screen = match game {
            GameTitle::SpaceDodger => Screen::GameSpaceDodger,
            GameTitle::MoleWhack => Screen::GameMoleWhack,
        };
        Ok(())
    }

    pub fn trigger_incoming_call(&mut self, number: &[u8]) {
        if let GameStatus::Running(g) = self.game_status {
            self.game_status = GameStatus::PausedForCall(g);
        }
        let n = number.len().min(16);
        self.os.modem.active_number[..n].copy_from_slice(&number[..n]);
        self.os.modem.active_num_len = n as u8;
        self.os.modem.call_state = CallState::Ringing;
        self.os.timer.wake_backlight();
        self.os.audio.play_ringtone(self.os.fs.ringtone_idx);
        self.os.screen = Screen::IncomingCall;
        let _ = self.irq_ring.raise(IrqSource::Modem);
    }

    pub fn end_call_from_server(&mut self, caller: CapSet) -> Result<(), CapError> {
        caller.require(CapSet::MODEM)?;
        self.os.modem.hangup();
        self.os.audio.stop();
        if let GameStatus::PausedForCall(g) = self.game_status {
            self.game_status = GameStatus::Running(g);
            self.os.screen = match g {
                GameTitle::SpaceDodger => Screen::GameSpaceDodger,
                GameTitle::MoleWhack => Screen::GameMoleWhack,
            };
        } else {
            self.os.screen = Screen::Standby;
        }
        Ok(())
    }

    pub fn flush_flash_from_server(
        &mut self,
        caller: CapSet,
        flash: &mut impl NorFlash,
    ) -> Result<Result<(), FlashError>, CapError> {
        caller.require(CapSet::FLASH.union(CapSet::FS))?;
        Ok(self.os.fs.save_to_flash(flash))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use n500_drivers::flash::RamFlash;

    #[test]
    fn microkernel_enforces_caps_ipc_and_game_pause_resume() {
        let mut sys = N500System::new();
        sys.boot();
        assert_eq!(sys.scheduler.count(), 5);
        assert_eq!(sys.scheduler.schedule_next().unwrap().id, TASK_TELEPHONY);

        // Least-privilege enforcement
        let mut flash = RamFlash::new();
        assert_eq!(
            sys.flush_flash_from_server(sys.messaging_wap_caps, &mut flash),
            Err(CapError::PermissionDenied)
        );
        assert_eq!(sys.end_call_from_server(sys.ui_caps), Err(CapError::PermissionDenied));

        // Start SpaceDodger, interrupt with incoming call, then resume after call ends
        sys.start_game(sys.organizer_games_caps, GameTitle::SpaceDodger).unwrap();
        assert_eq!(sys.game_status, GameStatus::Running(GameTitle::SpaceDodger));

        sys.trigger_incoming_call(b"112");
        assert_eq!(sys.game_status, GameStatus::PausedForCall(GameTitle::SpaceDodger));
        sys.tick(10);
        assert_eq!(sys.ipc_ui.recv().unwrap().opcode, OPCODE_INCOMING_CALL);

        sys.end_call_from_server(sys.telephony_caps).unwrap();
        assert_eq!(sys.game_status, GameStatus::Running(GameTitle::SpaceDodger));
        assert_eq!(sys.os.screen, Screen::GameSpaceDodger);
    }
}
