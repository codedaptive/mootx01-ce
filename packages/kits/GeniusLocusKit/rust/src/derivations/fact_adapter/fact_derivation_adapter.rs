//! `FactDerivationAdapter`: its type, task identity constants and work keys.

use fact_extraction_kit::{FactExtractionOutcome, FactExtractorModelSpec};
use locus_kit::drawer::Drawer;

use crate::derivations::{DerivationIdentity, DerivationOutcome, SourceRevision, WorkKey};

/// Adapts the fact extraction duty's output into shared derivation identities.
pub struct FactDerivationAdapter;

impl FactDerivationAdapter {
    pub const TASK_ID: &'static str = "fact-extraction";
    pub const SEMANTIC_RECIPE_ID: &'static str = "extract-all-grounded-v1";
    pub const CATALOG_ID: &'static str = "legacy-extract-all-v1";
    pub const TARGET_POLICY_REVISION: &'static str = "fact-source-v1";
    pub const SHAPE_ID: &'static str = "legacy.extract_all";

    pub fn outcome(progress: FactExtractionOutcome) -> DerivationOutcome {
        match progress {
            FactExtractionOutcome::Completed => DerivationOutcome::CompleteWithResults,
            FactExtractionOutcome::CompletedEmpty => DerivationOutcome::CompleteEmpty,
            FactExtractionOutcome::NotApplicable => DerivationOutcome::Unsupported,
            FactExtractionOutcome::Rejected => DerivationOutcome::Rejected,
            FactExtractionOutcome::Pending | FactExtractionOutcome::Partial | FactExtractionOutcome::NeedsSubdivision => DerivationOutcome::Partial,
            FactExtractionOutcome::RetryScheduled | FactExtractionOutcome::BlockedProvider => DerivationOutcome::Failed,
            FactExtractionOutcome::FilteredNegative => DerivationOutcome::FilteredNegative,
        }
    }

    pub fn source_revision(estate_id: &str, source: &Drawer) -> SourceRevision {
        SourceRevision::new(estate_id, &source.id,
            DerivationIdentity::content_digest(&source.content),
            format!("content-kind:{}", source.content_kind().raw_value()))
    }

    pub fn work_key(estate_id: &str, source: &Drawer) -> WorkKey {
        WorkKey::new(Self::source_revision(estate_id, source), Self::TASK_ID,
            Self::SEMANTIC_RECIPE_ID, Self::CATALOG_ID, Self::TARGET_POLICY_REVISION)
    }

    pub fn quality_profile_id(spec: &FactExtractorModelSpec) -> String {
        format!("{}:{}:{}", spec.provider_id, spec.model_id, spec.model_version)
    }
}
