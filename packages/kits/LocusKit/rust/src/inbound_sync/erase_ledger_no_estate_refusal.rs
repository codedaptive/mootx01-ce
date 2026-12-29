/// The detail of the `StorageError::ConstraintViolation` a peer's erase is
/// refused with when it must be ledgered and the estate has no readable
/// `estate_uuid`: the estate clock, which stamps the `erasure_ledger` entry, is
/// keyed on it, and an erase is never applied unledgered (ruling R-7). Returned
/// for an inbound erase marker (`insert_sync`, `upsert_sync`) and for a
/// `delete_sync` on `drawers` that matches a row already gone here; nothing is
/// written. The engine logs a refused record's table and key only, never this
/// text.
pub const ERASE_LEDGER_NO_ESTATE_REFUSAL: &str =
    "R-7: a peer's erase cannot be ledgered: the estate has no readable estate_uuid";
