//! `ReferenceExpansionLimits`: caller-supplied bounds on repeated-text expansion.

/// Caller-supplied bounds on repeated-text expansion, measured in UTF-8 bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReferenceExpansionLimits {
    /// Maximum permitted expanded output size in bytes.
    pub max_bytes: usize,
    /// Maximum permitted expanded output/input byte ratio.
    pub max_ratio: usize,
}
