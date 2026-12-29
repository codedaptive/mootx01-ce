use uuid::Uuid;

/// Stable lineage identifier — the UUID identifying a content lineage.
/// All versions of the same content share one `LineageID` per spec § 5.10.
pub type LineageID = Uuid;
