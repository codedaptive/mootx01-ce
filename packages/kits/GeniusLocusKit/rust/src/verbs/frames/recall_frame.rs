// recall_frame.rs: the recall verb's frame.

use super::{HydrationLevel, Ordering};

/// Recall frame. The filter
/// chain is a free-form string list at the GLK boundary layer; the
/// coordinator maps these tokens to `locus_kit::filter::Filter` values
/// at dispatch (see the `recall` dispatch method in `coordinator/recall.rs`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecallFrame {
    /// Filter chain — opaque string tokens at the GLK boundary;
    /// the coordinator maps these to `locus_kit::filter::Filter`
    /// values at dispatch. Empty chain is illegal per spec § 7.9.1.
    pub filter_chain: Vec<String>,
    pub hydration_level: HydrationLevel,
    pub limit: Option<i64>,
    pub ordering: Ordering,
    /// As-of HLC timestamp for historical reconstruction. Kept as an
    /// ISO-8601 string at this Rust GLK boundary layer; a native Rust
    /// HLC type is available in SubstrateLib but this boundary field
    /// intentionally stays string-typed so the coordinator can accept
    /// the raw string from callers and parse it internally at dispatch.
    pub as_of: Option<String>,
}
