//! `BULK_WINDOW`: rows per bulk `capture_batch` transaction, with its bound test.

/// Rows per bulk `capture_batch` transaction (NOT user-controlled).
/// `PalaceBridge` and `JsonImportBridge` submit frames in windows of this size,
/// one transaction per window, so no single transaction holds the SQLite write
/// bracket for long. `VaultBridge` does not window: a source at or below
/// `STREAM_THRESHOLD` is one transaction (see `use_bulk`). Every other writer on
/// the estate connection (the encode drain, the import tail's lexicon builds, a
/// following import part) waits for the open bracket, so the window is sized by
/// hold time, not by memory: a window's hold time grows linearly with its rows
/// (rows, bitmap field writes and audit events per drawer), so 2,000 rows keep a
/// transaction to a few seconds. A windowed source of n rows splits into
/// ceil(n / 2_000) sequential transactions. Atomicity is per WINDOW: a failure
/// rolls back the current window only (earlier windows stay committed —
/// acceptable for import, which is lineage-idempotent and re-runnable).
pub const BULK_WINDOW: usize = 2_000;

#[cfg(test)]
mod tests {
    use super::*;

    /// The bulk window is positive and at most 4,000 rows. Twin: Swift
    /// `ImportPolicyTests.bulkWindowIsBounded`.
    #[test]
    fn bulk_window_is_bounded() {
        // The window is sized by how long one transaction holds the SQLite write
        // bracket, not by memory: hold time grows linearly with rows (10,000 rows
        // held the bracket for 10 to 18 s in a debug build), and every other writer
        // on the estate connection waits behind it. The 4,000-row ceiling is a
        // contract, not a tuning value.
        let window = BULK_WINDOW;
        assert!(window > 0);
        assert!(window <= 4_000);
    }
}
