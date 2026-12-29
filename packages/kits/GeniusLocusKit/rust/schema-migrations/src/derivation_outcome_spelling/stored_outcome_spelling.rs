//! The stored spelling of a derivation outcome.

use genius_locus_kit::derivations::DerivationOutcome;

/// The stored spelling of `outcome`: its serde name, as the derivation store
/// writes it.
pub fn stored_outcome_spelling(outcome: DerivationOutcome) -> String {
    match serde_json::to_value(outcome) {
        Ok(serde_json::Value::String(text)) => text,
        _ => unreachable!("a unit enum serializes to its name"),
    }
}
