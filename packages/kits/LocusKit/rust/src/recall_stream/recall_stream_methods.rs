use super::{RecallPage, RecallStream};
use crate::drawer::Drawer;
use crate::filter::HydrationLevel;

impl RecallStream {
    /// Default rows per page when `RecallFrame.limit` is `None`. Per
    /// spec § 7.8.4 — implementation default is 50.
    pub const DEFAULT_PAGE_SIZE: usize = 50;

    /// Construct a `RecallStream` over `rows`. `page_size` is clamped
    /// to ≥ 1. `hydration_level` is applied on each `next_page()` call.
    pub fn new(rows: Vec<Drawer>, page_size: usize, hydration_level: HydrationLevel) -> Self {
        // Clamp to at least 1 so the page loop always advances.
        let page_size = page_size.max(1);
        Self {
            rows,
            page_size,
            hydration_level,
            offset: 0,
            page_index: 0,
            exhausted: false,
            degraded_stages: Vec::new(),
            withheld_by_sensitivity: 0,
        }
    }

    /// Attach named internal-read failure stages to this stream (builder
    /// style). Used by `Estate::recall` to thread a failed-read signal to the
    /// consumer without changing `new`'s signature. `new` leaves `degraded_stages` empty.
    pub fn with_degraded_stages(mut self, stages: Vec<String>) -> Self {
        self.degraded_stages = stages;
        self
    }

    /// Attach the count produced by the existing bounded candidate evaluation.
    pub fn with_withheld_by_sensitivity(mut self, count: usize) -> Self {
        self.withheld_by_sensitivity = count;
        self
    }

    /// Default-sensitivity exclusions from the already-retrieved candidate set.
    pub fn withheld_by_sensitivity(&self) -> usize { self.withheld_by_sensitivity }

    /// The named internal-read failures recorded while producing this stream.
    /// Empty for a genuine (including genuine-empty) result. See the field doc.
    pub fn degraded_stages(&self) -> &[String] {
        &self.degraded_stages
    }

    /// Emit the next page. Returns `None` when the stream is exhausted
    /// (i.e., `next_page()` has already returned a page with `is_last =
    /// true`).
    ///
    /// An empty corpus emits exactly one page: `rows = []`, `page_index
    /// = 0`, `is_last = true`. Callers iterate uniformly without
    /// special-casing the zero-row corpus.
    pub fn next_page(&mut self) -> Option<RecallPage> {
        if self.exhausted {
            return None;
        }
        let end = (self.offset + self.page_size).min(self.rows.len());
        let slice: Vec<Drawer> = self.rows[self.offset..end]
            .iter()
            .map(|d| hydrate(d, self.hydration_level))
            .collect();
        let is_last = end >= self.rows.len();
        let page = RecallPage {
            rows: slice,
            page_index: self.page_index,
            is_last,
        };
        self.offset = end;
        self.page_index += 1;
        if is_last {
            self.exhausted = true;
        }
        Some(page)
    }

    /// Convenience: drain all pages into a flat `Vec<Drawer>`. Used by
    /// the test harness and by Estate::recall callers that want all rows
    /// without paging logic.
    pub fn collect_all(mut self) -> Vec<Drawer> {
        let mut all = Vec::new();
        while let Some(page) = self.next_page() {
            all.extend(page.rows);
        }
        all
    }

    /// Drain all pages AND return the stream's named internal-read failures.
    /// The GLK RecallDirector lanes use this (rather than `collect_all`) so a
    /// FAILED locus recall surfaces its `locus.*` stage in
    /// `GLKRecallResult.degraded_stages`, distinguishable from a GENUINE-EMPTY
    /// estate (empty stages).
    pub fn collect_all_with_degraded(self) -> (Vec<Drawer>, Vec<String>) {
        // Capture stages before `collect_all` consumes `self`.
        let stages = self.degraded_stages.clone();
        (self.collect_all(), stages)
    }
}

/// Apply `hydration_level` to a row. `BitmapOnly` rebuilds the `Drawer`
/// with `content = ""` while preserving every other field (notably the
/// bitmap columns). `Structured` and `Full` pass the row through unchanged.
fn hydrate(d: &Drawer, level: HydrationLevel) -> Drawer {
    match level {
        HydrationLevel::BitmapOnly => {
            // BitmapOnly clears content AND the content-derived text fields (ssc_facts,
            // subject trio). Clearing only `content` would leak derived text through a tier.
            let mut d2 = d.clone();
            d2.content = String::new();
            d2.ssc_facts = None;
            d2.subject = None;
            d2.subject_pipeline_version = None;
            d2.subject_at = None;
            d2
        }
        // Structured and Full both pass rows through unchanged at this
        // tier — no additional blob hydration is performed.
        HydrationLevel::Structured | HydrationLevel::Full => d.clone(),
    }
}
