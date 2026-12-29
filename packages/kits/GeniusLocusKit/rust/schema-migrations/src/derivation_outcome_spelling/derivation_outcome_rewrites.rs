//! The camelCase outcome spellings the spelling pass rewrites.

use genius_locus_kit::derivations::DerivationOutcome;

/// The camelCase spellings and the stored spelling each is rewritten to.
pub const DERIVATION_OUTCOME_REWRITES: [(&str, DerivationOutcome); 3] = [
    ("completeWithResults", DerivationOutcome::CompleteWithResults),
    ("completeEmpty", DerivationOutcome::CompleteEmpty),
    ("filteredNegative", DerivationOutcome::FilteredNegative),
];
