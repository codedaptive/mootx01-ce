/// Maximum candidate count for the recall locus-lane scan.
///
/// The GLK `RecallDirector` drains at most `min(max(limit * 4, 64), 256)`
/// rows from the recall stream. The unscoped scan reads the newest rows by
/// (eventTime DESC, content DESC, id DESC) in a window of `scan_bound` rows (at
/// least this cap), doubling the window until it holds `scan_bound` rows the
/// filter chain admits or the estate is exhausted (spec B-11), so a frame most
/// rows satisfy costs O(window) I/O, not O(estate).
pub const RECALL_CANDIDATE_CAP: usize = 256;
