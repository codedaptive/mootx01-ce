// MARK: - DrawerMapping

/// Policy values for import.
#[derive(Debug, Clone)]
pub struct DrawerMapping {
    /// Default actor identifier stamped on imported drawers and tunnels.
    /// Non-empty so I-5's `added_by` guard always holds.
    pub added_by: String,

    /// Default embedding-model identifier stamped on imported drawers.
    /// Non-empty so I-5's `embedding_model_id` guard always holds.
    pub embedding_model_id: String,

    /// Fallback UDC when no explicit frontmatter `udc` is supplied. `"000"`
    /// is the unclassified sentinel; GeniusLocusKit's capture seam classifies
    /// non-empty sentinel content via EideticLib when the frame is captured,
    /// and content it cannot resolve is stored at `"000"`.
    pub fallback_udc: String,
}
