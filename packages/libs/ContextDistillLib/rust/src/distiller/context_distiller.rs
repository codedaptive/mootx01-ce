//! `ContextDistiller`: the assembler for one estate record.

use crate::complete_content::ReferenceExpansionLimits;

/// Assembler for one estate record, with caller-supplied reference-expansion
/// limits for the complete-form branch.
///
/// Dispatches on the converter variant: `CompleteFormV6` builds the complete
/// form through `complete_representation`, and `IntentSpanV23Attributed` builds
/// the v23.2 attributed intent span. The intent-span branch mirrors the
/// intent-span branch of `candidate_rows()` in `distill_plus_converter.py`.
/// All computation is deterministic and pure: no clock reads, no randomness,
/// no I/O.
#[derive(Debug)]
pub struct ContextDistiller {
    pub(super) reference_expansion_limits: ReferenceExpansionLimits,
}
