//! Shared controls, built from the Figma components on page `1 Components`
//! (file 3uarixcxdouE5SGY4vUOf7). Each file names its component set and node id;
//! every variant in Figma is a state here, styled in `styles/controls.css`.

mod button;
mod checkbox;
mod choice;
mod code_field;
mod icon_button;
mod list_row;
mod logo;
mod palette;
mod search_field;
mod section_header;
mod select;
mod sheet;
mod sidebar;
mod skeleton;
mod spinner;
mod state_block;
mod status_tag;
mod switch;
mod tab_bar;
mod text_field;
mod top_bar;
mod trace;

pub use button::{Button, ButtonKind};
pub use checkbox::Checkbox;
pub use choice::{ChoiceGroup, ChoiceOption};
pub use code_field::{CODE_LENGTH, CodeField};
pub use icon_button::IconButton;
pub use list_row::{ListCard, ListRow, RowEnd};
pub use logo::{Lockup, SmallMark};
pub use palette::{CommandPalette, PaletteGroup, PaletteItem, use_ctrl_k};
pub use search_field::SearchField;
pub use section_header::SectionHeader;
pub use select::{Select, SelectOption};
pub use sheet::Sheet;
pub use sidebar::{NavItem, Sidebar};
pub use skeleton::{SkeletonCard, SkeletonRow};
pub use spinner::Spinner;
pub use state_block::StateBlock;
pub use status_tag::{StatusTag, Tone};
pub use switch::Switch;
pub use tab_bar::{Tab, TabBar};
pub use text_field::{TextArea, TextField};
pub use top_bar::TopBar;
pub use trace::ColdJoint;
