use substrate_types::hlc::HLC;
use substrate_types::merkle_root::MerkleRoot;
use uuid::Uuid;

/// A container node in the estate's containment tree.
///
/// Nodes represent the structural skeleton: estate root, wings, rooms, and
/// chests. Drawers reference their parent node, a room or a chest under one,
/// via `parent_node_id` on the drawers table (NT-L2). The `merkle_root` field is
/// populated by `rollup_merkle_roots` after drawer writes (NT-L3); new nodes
/// start with `None` until the first rollup runs.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Node {
    /// Stable UUID identifier for this node.
    pub id: Uuid,

    /// Parent node UUID. None only for the estate root (depth 0).
    pub parent_id: Option<Uuid>,

    /// Human-readable name preserving first-writer casing (§8).
    pub display_name: String,

    /// Normalized resolution key: NFC + casefold + whitespace-collapse (§8).
    /// All resolution, uniqueness enforcement, and index keys use this field.
    pub lookup_name: String,

    /// Tree depth: 0 = estate, 1 = wing, 2 = room, 3 = chest. Write-once, no reparent.
    pub depth: i32,

    /// Lifecycle state: 0 = active, 1 = tombstoned (§5).
    pub lifecycle: i32,

    /// HLC at node creation — temporal floor for as-of filter.
    pub created_hlc: HLC,

    /// HLC at tombstone transition; None while active (§5, §15).
    /// As-of test: created_hlc <= T AND (tombstoned_hlc.is_none() OR tombstoned_hlc > T).
    pub tombstoned_hlc: Option<HLC>,

    /// Wall-clock mirror of tombstoned_hlc (epoch milliseconds), for display only.
    /// Never used in temporal filtering — wall time is not HLC-comparable.
    pub tombstoned_at: Option<i64>,

    /// Per-node Merkle content-integrity root (§16). Stored as a 32-byte
    /// BLOB in SQLite. None until `rollup_merkle_roots` first populates it.
    pub merkle_root: Option<MerkleRoot>,

    /// Wall-clock creation timestamp (epoch milliseconds; ISO8601 TEXT in SQLite).
    pub created_at: i64,

    /// Wall-clock last-update timestamp (epoch milliseconds; ISO8601 TEXT in SQLite).
    pub updated_at: i64,

    /// Forward-compat JSON extension slot. Nothing in this crate sets it, so every node
    /// carries `None`.
    pub ext: Option<String>,
}
