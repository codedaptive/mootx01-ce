// brain/conflict_projection_pass/conflict_projection_result.rs — one
// projection pass's signatures and exclusion counts.

use substrate_ml::conflict_projection::ConflictSignature;

use super::ConflictProjectionDiagnostics;

/// One pass's output: the projected signatures plus the exclusion counts.
#[derive(Debug, Clone)]
pub struct ConflictProjectionResult {
    pub signatures: Vec<ConflictSignature>,
    pub diagnostics: ConflictProjectionDiagnostics,
}
