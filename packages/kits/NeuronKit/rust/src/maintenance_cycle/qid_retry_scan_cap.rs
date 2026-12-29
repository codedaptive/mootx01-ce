// maintenance_cycle/qid_retry_scan_cap.rs
//
// The `QID_RETRY_SCAN_CAP` constant.

/// Maximum number of qid-pending drawers the daemon picks up in a single
/// retry batch (64 rows), supplied by the reader
/// (`estate_maintenance_reader::build_scan`) and consumed by the daemon loop.
/// The cap bounds the batch the daemon retries per cycle, not the scan that
/// supplies it: the reader draws the batch from every drawer in the estate,
/// in (eventTime, content, id) order, so every pending drawer is reached over
/// successive cycles.
pub(crate) const QID_RETRY_SCAN_CAP: usize = 64;
