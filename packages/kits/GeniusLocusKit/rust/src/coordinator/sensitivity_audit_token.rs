//! `EstateCoordinator::sensitivity_audit_token`: The `field_path` token stamped onto a
//! sensitivity-unlock audit entry.

use super::*;

impl EstateCoordinator {
    /// The `field_path` token stamped onto a sensitivity-unlock audit
    /// entry.
    pub(super) fn sensitivity_audit_token(tier: locus_kit::adjectives::AdjectiveSensitivity) -> &'static str {
        use locus_kit::adjectives::AdjectiveSensitivity;
        match tier {
            AdjectiveSensitivity::Normal => "normal",
            AdjectiveSensitivity::Elevated => "elevated",
            AdjectiveSensitivity::Restricted => "restricted",
            AdjectiveSensitivity::Secret => "secret",
        }
    }
}
