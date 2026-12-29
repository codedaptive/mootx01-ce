// The retired typed fact work key revision the re-derive pass looks for.
use fact_extraction_kit::FactShapeCatalog;

/// The retired typed fact work key revision this pass looks for.
pub fn retired_typed_target_policy_revision() -> String {
    format!("fact-catalog-v1:{}:qualified-exclusions-v3", FactShapeCatalog::DIGEST)
}
