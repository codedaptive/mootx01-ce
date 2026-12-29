use locus_kit::adjectives::AdjectiveSensitivity;

use crate::v2::core_memory::V2Sensitivity;

pub(super) fn v2_sensitivity(value: AdjectiveSensitivity) -> V2Sensitivity { match value { AdjectiveSensitivity::Normal => V2Sensitivity::Normal, AdjectiveSensitivity::Elevated => V2Sensitivity::Elevated, AdjectiveSensitivity::Restricted => V2Sensitivity::Restricted, AdjectiveSensitivity::Secret => V2Sensitivity::Secret } }
