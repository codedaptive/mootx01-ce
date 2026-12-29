//! `FLOAT_SCAN_PAGE_BUDGET_BYTES`: the float table scan's page budget.

/// Bytes of payload one page of the scan may hold. A page is the only
/// slice of the table held in memory at any moment, so this bounds the scan's
/// peak memory. Measured on 10,000 vectors of 128 floats: a 256 KiB page and
/// a 1 MiB page scan in the same time (about 7 ms), and the smaller page holds
/// a quarter of the heap, so the smaller budget is the one kept.
pub const FLOAT_SCAN_PAGE_BUDGET_BYTES: usize = 256 * 1024;
