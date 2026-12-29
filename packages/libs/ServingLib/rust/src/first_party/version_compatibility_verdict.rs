#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VersionCompatibilityVerdict {
    Compatible,
    GenerationDowngrade,
    KeepOwnerNoOverlap,
    CandidateCannotReadEstate,
    LegacyNotEligibleForAutomatedTakeover,
    UpdateApp,
    UpdateCliService,
    UpdateCliClient,
    RepairOwnership,
}

impl VersionCompatibilityVerdict {
    pub const ALL_CASES: [Self; 9] = [
        Self::Compatible,
        Self::GenerationDowngrade,
        Self::KeepOwnerNoOverlap,
        Self::CandidateCannotReadEstate,
        Self::LegacyNotEligibleForAutomatedTakeover,
        Self::UpdateApp,
        Self::UpdateCliService,
        Self::UpdateCliClient,
        Self::RepairOwnership,
    ];

    pub fn raw_value(self) -> &'static str {
        match self {
            Self::Compatible => "compatible",
            Self::GenerationDowngrade => "generationDowngrade",
            Self::KeepOwnerNoOverlap => "keepOwnerNoOverlap",
            Self::CandidateCannotReadEstate => "candidateCannotReadEstate",
            Self::LegacyNotEligibleForAutomatedTakeover => "legacyNotEligibleForAutomatedTakeover",
            Self::UpdateApp => "updateApp",
            Self::UpdateCliService => "updateCliService",
            Self::UpdateCliClient => "updateCliClient",
            Self::RepairOwnership => "repairOwnership",
        }
    }

    pub fn from_raw_value(raw: &str) -> Option<Self> {
        Self::ALL_CASES.into_iter().find(|verdict| verdict.raw_value() == raw)
    }
}
