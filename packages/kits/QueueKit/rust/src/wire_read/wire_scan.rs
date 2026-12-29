// WireScan: where `scan` found each integer-written `-0` a reader visits.

use super::Member;

/// What `scan` found in a text it did not refuse: where each number written
/// `-0` that a reader visits sits, under the first of duplicate keys only, as
/// serde_json's first-wins readers here visit them. Only these exceptions are
/// kept; every other number reads as serde_json visits it.
///
/// Paths share their prefixes: `nodes` holds one entry per container member
/// on the way to a `-0`, made once per member however many `-0` sit under it,
/// so memory is linear in the text, never a copy of the path (or of a long
/// key) per number.
#[derive(Debug, Default)]
pub(crate) struct WireScan {
    /// Path nodes: the parent node (None at the root) and the member.
    pub(super) nodes: Vec<(Option<usize>, Member)>,
    /// The leaf node of each recorded `-0`, in document order.
    pub(super) integer_negative_zeros: Vec<usize>,
}
