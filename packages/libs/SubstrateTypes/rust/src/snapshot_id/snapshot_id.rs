/// Unique identifier for a point-in-time snapshot of an estate.
///
/// SnapshotId is a UUID wrapper that prevents accidental
/// substitution of drawer, node, or estate identifiers where
/// a snapshot identifier is expected.
#[cfg_attr(feature = "serde-support", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SnapshotId {
    /// 16-byte UUID stored as big-endian bytes.
    pub(super) bytes: [u8; 16],
}
