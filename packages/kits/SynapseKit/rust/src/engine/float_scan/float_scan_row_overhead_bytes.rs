//! `FLOAT_SCAN_ROW_OVERHEAD_BYTES`: the per-row charge on a scan page.

/// Bytes charged per row on top of the vector payload: the storage layer
/// hands each row back as a column map holding the item id, the vector
/// index and the payload, and that bookkeeping is a few hundred bytes. The
/// charge only has to keep the page near its budget; it is not a measurement.
pub const FLOAT_SCAN_ROW_OVERHEAD_BYTES: usize = 512;
