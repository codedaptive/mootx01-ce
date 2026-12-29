//! `IndexKind`: the advisory index kind tag.

/// Advisory index kind tag. Callers may use this to select an
/// implementation at startup.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IndexKind {
    /// Linear brute-force scan. Always correct; the float lane's exact
    /// production path and the reference oracle for other indexes.
    BruteForce,
    /// Multi-index hashing for 256-bit binary vectors.
    Mih,
}
