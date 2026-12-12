//! Shared types and rules of the Wameedh app, used by the interface (`wameedh-ui`),
//! the data layer (`wameedh-supa`) and, where it helps, the server functions.
//!
//! Nothing here touches the network or the screen.

pub mod date;
pub mod error;
pub mod id;
pub mod lang;

pub use error::ErrorCode;
pub use lang::{Dir, Lang};
