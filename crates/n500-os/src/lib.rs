#![cfg_attr(not(test), no_std)]

pub mod at;
pub mod games;
pub mod servers;
pub mod t9;
pub mod ui;

pub use servers::N500System;
pub use ui::N500Os;
