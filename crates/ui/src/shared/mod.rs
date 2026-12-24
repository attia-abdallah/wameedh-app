//! What keeps coming back, written once: use these before writing another.
//!
//! - `load`: a list or page being read (`Load`), reading it (`Account::read`), the database
//!   to ask (`Account::server`) and the error with Try again (`load_error`).
//! - `undo`: what waits while its Undo shows, for 6 seconds.
//! - `drive`: a file on its way to the club's Drive, with its progress.
//! - `kept`: the copy a page keeps on the device, to show offline.
//! - `sheet`: a CSV, an Excel sheet or a .zip, read on the device.

pub mod drive;
pub mod kept;
pub mod load;
pub mod sheet;
pub mod undo;
