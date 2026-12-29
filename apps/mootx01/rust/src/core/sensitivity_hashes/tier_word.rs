//! The word a tier is named by.

use aria_mcp::sensitivity_grant_ledger::SensitivityTier;

/// The lowercase word a tier is named by on the command line and in the
/// sidecar's key prefixes.
pub fn tier_word(tier: SensitivityTier) -> &'static str {
    match tier {
        SensitivityTier::Restricted => "restricted",
        SensitivityTier::Secret => "secret",
    }
}
