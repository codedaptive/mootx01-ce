//! Trailer-search time bounds: wall-clock time of `scan_trailer_re` and
//! `split_enrichment` on four long inputs that a quadratic trailer search would
//! rescan, each under 2 s.
//!
//! The outcome of the same calls on the same inputs is checked without a clock
//! by the unit twins in tests/scanner_conformance/trailer_search.rs.

mod support;

mod timing;
