//! The prompt for a tier password.

use aria_mcp::sensitivity_grant_ledger::SensitivityTier;

/// The prompt `verify_owner` shows for `tier`.
pub fn password_prompt(tier: SensitivityTier) -> &'static str {
    match tier {
        SensitivityTier::Restricted => "Restricted-tier password: ",
        SensitivityTier::Secret => "Secret-tier password: ",
    }
}
