// MARK: Phase 3 — resume check

/// A record of the seed that the estate already holds, unchanged: the drawer
/// id the earlier import minted, the node that holds it (the tunnel pass
/// resolves wing/room names from it), and whether the seed carries a subject
/// the stored row still lacks (an earlier import that stopped between the row
/// write and the subject write).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PresentRecord {
    pub drawer_id: String,
    pub parent_node_id: String,
    pub subject_missing: bool,
}
