/// The detail of the `StorageError::ConstraintViolation` the seam returns when
/// a peer's tombstone or expunge reaches a drawer this device knows was ever
/// accepted (LOCUSKIT_SPEC § S-3). The engine logs a refused
/// record's table and key only, never this text.
pub const EVER_ACCEPTED_ERASE_REFUSAL: &str = "S-3: a peer's erase of a drawer that was ever accepted is refused";
