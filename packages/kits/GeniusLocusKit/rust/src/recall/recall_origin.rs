// RecallOrigin: whether a recall request is external or internal (B-10a).

/// Whether a recall request originates from an external consumer or an
/// internal system process.
///
/// Per B-10a (LOCUSKIT_SPEC.md § B-10a): only external-origin requests
/// may write recall-trace rows. Internal reads — maintenance, dreaming,
/// standing signals, recipes/lenses, migration, and benchmarks — MUST use
/// `Internal` so the reward pipeline learns from experience with users,
/// not from the system's own reflective reads.
///
/// The default on `GLKRecallRequest` is `Internal` so that every existing
/// call site is safe unless explicitly overridden to `External`. The
/// ARIA_MCP boundary is the ONLY place where `External` is set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecallOrigin {
    /// Request originates from an external consumer (human or outside AI)
    /// arriving through the ARIA access surface. May write recall-trace rows.
    External,
    /// Request originates from an internal system process. Must NOT write
    /// recall-trace rows. Default for all non-ARIA callers.
    Internal,
}

impl Default for RecallOrigin {
    fn default() -> Self {
        Self::Internal
    }
}
