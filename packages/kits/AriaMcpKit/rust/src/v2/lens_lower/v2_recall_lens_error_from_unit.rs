//! `V2RecallLensError` from the unit error the lens helpers return.

use crate::v2::recall_lens::V2RecallLensError;

// Helper functions throughout `lens_lower` return `Result<T, ()>` to signal
// "data absent or malformed" without carrying a diagnostic (the caller always
// maps to Unavailable). This From impl lets `?` promote those unit errors to
// the trait's error type without touching every call site.
impl From<()> for V2RecallLensError {
    fn from(_: ()) -> Self {
        V2RecallLensError::Unavailable
    }
}
