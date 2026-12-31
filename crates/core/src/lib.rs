//! Shared types and rules of the Wameedh app, used by the interface (`wameedh-ui`),
//! the data layer (`wameedh-supa`) and, where it helps, the server functions.
//!
//! Nothing here touches the network or the screen.

pub mod error;
pub mod id;
pub mod machine;

pub use error::ErrorCode;
// Shared with the server functions, which can only see their own folder (server/words).
pub use wameedh_words::{Dir, Lang, date, lang};
