// ---------------------------------------------------------------------------
// AnchorNotInRecalledSetError
// ---------------------------------------------------------------------------

/// The cue pointed at nothing: `anchor_id` was not in the recalled set.
///
/// When `run_partial_cue_recall` receives an `anchor_id` that is not present in
/// the drawers returned by the recall frame, it raises this error (COGNITIONKIT_INTERFACE § 4).
///
/// The `Display` format is:
/// `"AnchorNotInRecalledSetError: anchor drawer '{anchor_id}' not in recalled set"`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnchorNotInRecalledSetError {
    /// The anchor drawer id that was absent.
    pub anchor_id: String,
}

impl AnchorNotInRecalledSetError {
    /// Construct an error carrying the absent `anchor_id`.
    pub fn new(anchor_id: impl Into<String>) -> Self {
        Self {
            anchor_id: anchor_id.into(),
        }
    }
}
