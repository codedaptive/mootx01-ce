// context_synthesizer/drawer_row_meta.rs
//
// The `DrawerRowMeta` struct.

use serde::{Deserialize, Serialize};

/// Optional row-level metadata consumed alongside `DrawerRow`. It is supplied as a
/// parallel vector so the engine can be exercised without the full LocusKit type. Empty (or shorter than `rows`) means "treat as default
/// (active state, default wing/room)".
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DrawerRowMeta {
    /// Parent node id: the node-tree anchor the summary names. Drives
    /// `make_summary`'s "dominant node {id}".
    pub parent_node_id: String,
    /// Wing and room are metadata the summary does not read.
    pub wing: String,
    pub room: String,
    /// Whether the drawer is "currently believed" per the LocusKit
    /// adjective-state cluster. The caller supplies the pre-computed boolean.
    pub is_currently_believed: bool,
    /// Provenance bitmap raw value (`Drawer.provenance`). `make_key_insights` passes it to
    /// LocusKit's fail-closed sensitivity decode (`Sensitivity::from_provenance_fail_closed`).
    /// Default 0 classifies as admissible (normal, raw 0).
    pub provenance: i64,
}
