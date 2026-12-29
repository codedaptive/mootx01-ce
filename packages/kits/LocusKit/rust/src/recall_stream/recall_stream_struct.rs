use crate::drawer::Drawer;
use crate::filter::HydrationLevel;

/// Synchronous paged cursor over recall results.
///
/// Constructed by `Estate::recall`. `page_size` is clamped to at least
/// 1 — a non-positive page size would loop forever or produce zero-row
/// pages with `is_last == false`, both of which violate spec § 7.8.4.
///
/// Call `next_page()` repeatedly until the returned `RecallPage` has
/// `is_last == true`. Calling `next_page()` after the last page returns
/// `None`.
///
/// The default page size is 50 (`DEFAULT_PAGE_SIZE`).
pub struct RecallStream {
    pub(super) rows: Vec<Drawer>,
    /// Page size, always ≥ 1.
    pub(super) page_size: usize,
    pub(super) hydration_level: HydrationLevel,
    /// Offset into `rows` for the next page.
    pub(super) offset: usize,
    /// Zero-based page index of the next page to emit.
    pub(super) page_index: usize,
    /// Set to true once a page with `is_last = true` has been emitted.
    pub(super) exhausted: bool,
    /// Named internal-read failures that occurred while `Estate::recall`
    /// produced this stream. EMPTY for a genuine result (every internal read
    /// succeeded — including the genuine-empty estate, where the reads
    /// succeeded and matched no rows). NON-EMPTY only when an internal read
    /// (`live_rows`, room-fingerprints, room-drawer-read, or the bitmap
    /// evaluator) FAILED and its rows were dropped: in that case `rows` may be
    /// empty for a reason OTHER than "no matches", and this names which stage
    /// failed so a consumer can tell a FAILED recall from a GENUINE-EMPTY
    /// estate. `recall` is non-throwing per spec § 7.8.1, so this field — not
    /// an `Err` — is the channel.
    /// The GLK coordinator merges these into `GLKRecallResult.degraded_stages`.
    pub(super) degraded_stages: Vec<String>,
    pub(super) withheld_by_sensitivity: usize,
}
