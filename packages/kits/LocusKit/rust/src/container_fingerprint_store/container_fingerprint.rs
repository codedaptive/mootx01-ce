/// Bitmap aggregates for one container (wing or room). Three OR fields are
/// an over-approximation of the active drawer set; one AND field is an
/// under-approximation of the active drawers' `operationalBitmap`. See
/// module-level doc for the soundness argument for each direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContainerFingerprint {
    /// Bitwise OR of every active drawer's adjectiveBitmap.
    pub adjective: i64,
    /// Bitwise OR of every active drawer's operationalBitmap.
    pub operational: i64,
    /// Bitwise OR of every active drawer's provenance.
    pub provenance: i64,
    /// Bitwise AND of every active drawer's operationalBitmap, a lower bound: a
    /// set bit claims every active drawer carries it. The default -1 (AND
    /// identity, every bit set) is the AND of an empty set. Captures and clears
    /// only lower it; only a rebuild (`rebuild_room`, `rebuild_all`) raises a bit.
    pub operational_and: i64,
}
