//! What keeps coming back, written once: use these before writing another.
//!
//! - `load`: a list or page being read (`Load`), reading it (`Account::read`), the database
//!   to ask (`Account::server`) and the error with Try again (`load_error`).
//! - `camera`: the camera, and reading a QR in front of it.
//! - `undo`: what waits while its Undo shows, for 6 seconds.
//! - `drive`: a file on its way to the club's Drive, with its progress.
//! - `kept`: the copy a page keeps on the device, to show offline.

pub mod camera;
pub mod drive;
pub mod kept;
pub mod load;
pub mod undo;
