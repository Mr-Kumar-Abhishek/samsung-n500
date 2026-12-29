#![cfg_attr(not(test), no_std)]

pub mod cap;
pub mod ipc;
pub mod irq;
pub mod mem;
pub mod n500fs;
pub mod task;
pub mod timer;

pub use cap::{CapError, CapSet};
pub use ipc::{IpcEndpoint, IpcError, Message};
pub use irq::{IrqError, IrqRing, IrqSource};
pub use mem::{MemError, SramBudget, FLASH_LIMIT, SRAM_LIMIT};
pub use n500fs::{CasingColor, N500Fs, MAX_CONTACTS, MAX_DIALED, MAX_MISSED, MAX_RECEIVED, MAX_SMS};
pub use task::{SchedError, Scheduler, TaskControlBlock, TaskState};
pub use timer::{ClockStyle, SysTimer};
