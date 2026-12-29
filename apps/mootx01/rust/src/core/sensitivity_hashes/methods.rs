//! `SensitivityHashes`' per-tier access.

use aria_mcp::sensitivity_grant_ledger::SensitivityTier;

use super::{SensitivityHashes, TierHash};

impl SensitivityHashes {
    /// The credential for `tier`, or `None` when that tier is sealed.
    pub fn tier(&self, tier: SensitivityTier) -> Option<&TierHash> {
        match tier {
            SensitivityTier::Restricted => self.restricted.as_ref(),
            SensitivityTier::Secret => self.secret.as_ref(),
        }
    }

    /// Set (or replace) the credential for `tier`, leaving the other tier as
    /// it was.
    pub fn set_tier(&mut self, tier: SensitivityTier, credential: TierHash) {
        match tier {
            SensitivityTier::Restricted => self.restricted = Some(credential),
            SensitivityTier::Secret => self.secret = Some(credential),
        }
    }
}

#[cfg(test)]
#[path = "methods_tests.rs"]
mod tests;
