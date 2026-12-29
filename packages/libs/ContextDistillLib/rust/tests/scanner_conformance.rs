//! Clock-free outcome checks for `scan_trailer_re` and `split_enrichment` on long
//! inputs that a quadratic trailer search would rescan: three non-matching shapes
//! and one with a leftmost match.
//!
//! The time bound on the same inputs is in validation/trailer_search_linear/timing.rs;
//! the oracle checks for digests, token estimates, the trailer split and every
//! scanner are in validation/scanner_conformance/.

mod support;

mod trailer_search;
