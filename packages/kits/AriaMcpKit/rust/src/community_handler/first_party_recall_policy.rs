//! The recall authority one authenticated first-party call carries. Its impl
//! is in `first_party_recall_policy/first_party_recall_policy_impl.rs`.

mod first_party_recall_policy_impl;

use locus_kit::adjectives::AdjectiveSensitivity;

use super::FirstPartyRecallExportability;

/// The recall authority applied to one authenticated first-party call.
/// Sensitivity and exportability stay independent: exportability cannot widen
/// the sensitivity ceiling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FirstPartyRecallPolicy {
    pub maximum_sensitivity: AdjectiveSensitivity,
    pub exportability: FirstPartyRecallExportability,
}
