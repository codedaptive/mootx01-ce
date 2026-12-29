// estate_maintenance_reader/maintenance_scan_cap.rs
//
// The `MAINTENANCE_SCAN_CAP` constant.

// ── Scan cap ─────────────────────────────────────────────────────────
//
// Maximum number of drawers the maintenance health scan fetches per cycle:
// the `scan_cap` every reader built by `new` carries.
// Bounded to keep the health scan O(cap) rather than O(estate). 512 covers
// typical small-to-medium estates fully; large estates get a representative
// health sample. The I-3 scan and the QID retry batch do not use this cap
// (see build_scan).
// The storage layer applies the LIMIT before any in-process filtering, so
// the I/O cost is O(cap), not O(estate) then truncate.
//
// Internal maintenance reads never write recall-trace rows (B-10a), so the
// cap here has no interaction with the trace-limit path.
pub(super) const MAINTENANCE_SCAN_CAP: usize = 512;
