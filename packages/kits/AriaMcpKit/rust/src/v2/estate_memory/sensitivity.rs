use locus_kit::adjectives::AdjectiveSensitivity;

use crate::v2::core_memory::V2Sensitivity;

pub(super) fn sensitivity(value: V2Sensitivity) -> AdjectiveSensitivity { match value { V2Sensitivity::Normal => AdjectiveSensitivity::Normal, V2Sensitivity::Elevated => AdjectiveSensitivity::Elevated, V2Sensitivity::Restricted => AdjectiveSensitivity::Restricted, V2Sensitivity::Secret => AdjectiveSensitivity::Secret } }
