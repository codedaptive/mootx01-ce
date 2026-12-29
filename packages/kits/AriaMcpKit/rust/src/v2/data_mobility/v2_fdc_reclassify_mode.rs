//! `V2FdcReclassifyMode`: the `moot_reclassify_fdc` mode.

/// Reclassify mode for `moot_reclassify_fdc`. Wire values are `suspectOnly`
/// and `all`, exactly as they appear in the FDC re-lookup API. No case-folding
/// in v2: the caller must supply the exact string. Per data contract §2.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum V2FdcReclassifyMode {
    /// Only repairs drawers whose anchor change is a sentinel-adjacent or
    /// same-code QID-drift case. Default.
    SuspectOnly,
    /// Repairs every active drawer whose anchor would change.
    All,
    /// Review or explicitly apply accepted learned FDC results.
    Scorer,
}
