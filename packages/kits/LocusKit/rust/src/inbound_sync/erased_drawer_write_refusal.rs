/// The detail of the `StorageError::ConstraintViolation` the seam returns when
/// a sync-tagged write (`insert_sync`, `upsert_sync`) reaches a drawer this
/// device erased: its id, in either letter case, is in `erasure_ledger`, or a
/// local drawers row with that id is tombstoned (ruling R-7; module doc). The
/// engine logs a refused record's table and key only, never this text.
pub const ERASED_DRAWER_WRITE_REFUSAL: &str = "R-7: a write to an erased drawer is refused";
