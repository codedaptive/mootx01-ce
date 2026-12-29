//! The timed trailer-search call the time-bound tests share.

use context_distill_lib::{digest::split_enrichment, scanners::scan_trailer_re};
use std::{
    hint::black_box,
    time::{Duration, Instant},
};

/// Times one `scan_trailer_re` and one `split_enrichment` call on `text`, the
/// calls the unit twin makes, and asserts they finish under 2 s.
pub(super) fn assert_trailer_search_under_bound(text: &str, shape: &str) {
    let text = black_box(text);
    let start = Instant::now();
    black_box(scan_trailer_re(text));
    black_box(split_enrichment(text));
    let elapsed = start.elapsed();
    assert!(
        elapsed < Duration::from_secs(2),
        "trailer search on {shape} took {elapsed:?}, bound 2 s"
    );
}
