//! The sensitivity ceilings every provider read runs under, in the two types
//! the lower services take. One file for the pair: they are one ceiling.

use locus_kit::adjectives::AdjectiveSensitivity;

use crate::community_handler::FirstPartyRecallPolicy;
use crate::v2::core_memory::V2Sensitivity;

/// The tier every provider read runs under: the manager session's no-grant
/// ceiling.
pub(super) const CEILING: AdjectiveSensitivity = FirstPartyRecallPolicy::NO_GRANT.maximum_sensitivity;
/// [`CEILING`] in the core-memory services' own type.
pub(super) const CORE_CEILING: V2Sensitivity = V2Sensitivity::Elevated;
