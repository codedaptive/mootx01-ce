//! Wing and room aggregate summary types.
//!
//! `WingSummary` and `RoomSummary` are computed projections built by
//! counting drawers grouped by `parent_node_id`, mirroring
//! MemPalace's `tool_list_wings` behavior. Their counts reflect
//! whatever is in the store at query time. Wings and rooms are node
//! rows in the `nodes` table; drawers reference their parent node, a room
//! or a chest under one, via `parent_node_id`.

mod room_summary;
mod room_summary_new;
#[cfg(test)]
mod tests;
mod wing_summary;
mod wing_summary_new;

pub use self::room_summary::RoomSummary;
pub use self::wing_summary::WingSummary;
