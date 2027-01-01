//! What keeps coming back, written once: use these before writing another.
//!
//! - `load`: a list or page being read (`Load`), reading it (`Account::read`), the database
//!   to ask (`Account::server`) and the error with Try again (`load_error`).
//! - `camera`: the camera, and reading a QR in front of it.
//! - `undo`: what waits while its Undo shows, for 6 seconds.
//! - `direction`: which way a text somebody wrote is read.
//! - `drive`: a file on its way to the club's Drive, with its progress.
//! - `kept`: the copy a page keeps on the device, to show offline.
//! - `export`: the window a list exports from: which rows, what is said of each, PDF or CSV.
//! - `names`: what someone is called by, from their whole name; `PersonName`, a name that
//!   opens their profile.
//! - `leaving`: a window that asks before it closes, once something in it was changed.
//! - `own_field`: a field somebody adds: its kind, its value, and the button that adds one.
//! - `push`: this browser's notifications, and the system's in the Windows and Linux apps.
//! - `task_files`: the files of tickets, meetings and the fields admins fill in.
//! - `sheet`: a CSV, an Excel sheet or a .zip, read on the device.

pub mod camera;
pub mod direction;
pub mod drive;
pub mod export;
pub mod kept;
pub mod leaving;
pub mod load;
pub mod names;
pub mod own_field;
pub mod push;
pub mod sheet;
pub mod task_files;
pub mod undo;
