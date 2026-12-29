use engram_lib::morton_key::MortonKey;

/// One chest of a room, as `Estate::chests_in` reports it: the chest node,
/// the low placement key its name encodes, and its live drawer count. Never
/// persisted; a chest's name is its only stored fact (spec § 12).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChestRange {
    pub chest_node_id: String,
    pub low_key: MortonKey,
    pub count: usize,
}
