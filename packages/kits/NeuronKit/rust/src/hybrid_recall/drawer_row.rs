// hybrid_recall/drawer_row.rs
//
// The `DrawerRow` struct.

use serde::{Deserialize, Serialize};

/// Reduction of `LocusKit.Drawer` to the fields the reranking engine consumes.
/// Conformance is gated over shared vectors of this shape; the full
/// `LocusKit.Drawer` round-trip lives in LocusKit.
///
/// Adornment augmentation is off: the struct carries only the fields required
/// by the pure synthesis engine, and `make_key_insights` reads first-line content only.
#[derive(Clone, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct DrawerRow {
    pub id: String,
    pub content: String,
}
