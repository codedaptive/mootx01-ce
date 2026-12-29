//! The non-match check the trailer-search outcome tests share.

use context_distill_lib::{digest::split_enrichment, scanners::scan_trailer_re};

pub(super) fn assert_trailer_search_non_match(text: &str, expected_body: &str) {
    assert!(scan_trailer_re(text).is_empty());
    assert_eq!(split_enrichment(text), (expected_body.to_string(), String::new()));
}
