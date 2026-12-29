//! palace_pump_mapping — builds the per-item MemPalace `add_drawer` arguments
//! from one `NoteIR` (`make_args`), and the call for each of the four nouns
//! from one `PalaceItem` (`call`).
//!
//! Derives wing + room + source_file PER ITEM, and folds the unmappable fields
//! into the content via [`crate::palace_payload_envelope`].
//!
//! The native arg surface (verified against the live tool, v3.3.3):
//! `add_drawer` requires `wing`, `room`, `content`; optional `source_file`,
//! `added_by`.

mod add_drawer_tool;
mod call;
mod create_tunnel_tool;
mod default_room;
mod default_wing;
mod diary_write_tool;
mod get_drawer_tool;
mod kg_add_tool;
mod make_args;
mod palace_call;
mod palace_drawer_args;
mod placement;
mod pump_actor;
mod sanitize;

pub use add_drawer_tool::ADD_DRAWER_TOOL;
pub use call::call;
pub use create_tunnel_tool::CREATE_TUNNEL_TOOL;
pub use default_room::DEFAULT_ROOM;
pub use default_wing::DEFAULT_WING;
pub use diary_write_tool::DIARY_WRITE_TOOL;
pub use get_drawer_tool::GET_DRAWER_TOOL;
pub use kg_add_tool::KG_ADD_TOOL;
pub use make_args::make_args;
pub use palace_call::PalaceCall;
pub use palace_drawer_args::PalaceDrawerArgs;
pub use placement::placement;
pub use pump_actor::PUMP_ACTOR;
pub use sanitize::sanitize;
