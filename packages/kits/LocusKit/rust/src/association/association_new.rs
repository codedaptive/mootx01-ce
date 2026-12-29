use super::Association;
use crate::estate_types::LatticeAnchor;

impl Association {
    /// Construct an association with all-zero bitmaps and no drawer ids. Rust has
    /// no argument defaults, so callers set the optional fields on the struct
    /// directly. The nine arguments are the required fields.
    /// `too_many_arguments` is allowed here: the constructor takes nine required arguments.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: String,
        source_wing: String,
        source_room: String,
        target_wing: String,
        target_room: String,
        label: String,
        lattice_anchor: LatticeAnchor,
        added_by: String,
        filed_at: i64,
    ) -> Self {
        Association {
            id,
            source_wing,
            source_room,
            source_drawer_id: None,
            target_wing,
            target_room,
            target_drawer_id: None,
            label,
            lattice_anchor,
            adjective_bitmap: 0,
            operational_bitmap: 0,
            provenance_bitmap: 0,
            added_by,
            filed_at,
            tombstoned_at: None,
            removed_by_batch: None,
        }
    }
}
