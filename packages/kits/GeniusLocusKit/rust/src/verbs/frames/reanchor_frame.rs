// reanchor_frame.rs: the reanchor verb's frame.

use super::{LatticeAnchor, RoomId, RowId};

/// Reanchor frame. Supports room and lattice targets only. Wing moves
/// (`to_wing`) are not yet wired at this Rust boundary. At least one of
/// `to_room` or `to_lattice` must be present; an empty frame raises
/// `VerbError::EmptyReanchor`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReanchorFrame {
    pub row_id: RowId,
    pub to_room: Option<RoomId>,
    pub to_lattice: Option<LatticeAnchor>,
}
