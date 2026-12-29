// `workflow_recipe_source`: the recipe's identity inputs as one canonical JSON
// array, with the behaviour tokens it carries.

use fact_extraction_kit::FactExtractorModelSpec;

use super::RecipeIdentity;
use crate::derivations::DerivationIdentity;

/// The behaviours this port's formula carries, in a fixed order. A new
/// behaviour appends a token, which changes every recipe id.
/// `qualified-exclusions-v2`, `evidence-scope-v4-current-employer` and
/// `completed-chunk-aggregation-v2` are Rust-only behaviours.
pub(crate) const WORKFLOW_BEHAVIOURS: [&str; 12] = [
    "original-overlap-v2", "array-prompt-v2", "qualified-exclusions-v2", "partial-facts-v1",
    "source-word-boundary-v1", "source-attribution-v2", "evidence-scope-v4-current-employer",
    "canonical-association-v2", "source-value-recovery-v1", "grounding-v1",
    "completed-chunk-aggregation-v2", "eligibility-v1",
];

/// The recipe's identity inputs as one canonical JSON array, in this order: provider id, model id, model
/// version, schema version, maximum input characters and maximum facts per
/// source (JSON integers), the extractor's execution identity, its shape
/// capabilities (an array; null when the extractor is not shaped), the
/// qualifier as [package id, provider recipe id, task recipe id, execution
/// identity, template catalog id], the qualification policy as [mode,
/// profile id, qualified-for-filtering (a JSON boolean), languages (sorted
/// by UTF-8 bytes), positive and negative thresholds' IEEE-754 bit patterns
/// in lowercase hex], the qualification language hint, and this port's
/// behaviour tokens (`WORKFLOW_BEHAVIOURS`). Every missing value is `null`.
///
/// Why an array and not a separator join: the spec fields, the qualifier ids
/// and the languages are free text, so any separator can occur inside a
/// part. JSON string escaping makes the encoding injective. The bytes are
/// `DerivationIdentity::canonical_data` (sorted keys inside a capability); the
/// shared fixture `P14-fact-workflow-recipe.json` pins them per port.
pub(crate) fn workflow_recipe_source(spec: &FactExtractorModelSpec, identity: &RecipeIdentity<'_>) -> Vec<u8> {
    let qualifier = identity.qualifier.map(|q| serde_json::json!([q.package_id(), q.provider_recipe_id(),
        q.task_recipe_id(), q.execution_identity(), q.template_catalog_id()]));
    let policy = identity.policy.map(|p| {
        let mode = match p.mode { fact_extraction_kit::FactQualificationMode::Shadow => "shadow",
            fact_extraction_kit::FactQualificationMode::Filter => "filter" };
        // `String`'s order is its UTF-8 byte order.
        let mut languages = p.languages.clone();
        languages.sort();
        serde_json::json!([mode, p.profile_id, p.qualified_for_filtering, languages,
            format!("{:x}", p.positive_threshold.to_bits()), format!("{:x}", p.negative_threshold.to_bits())])
    });
    let parts = serde_json::json!([spec.provider_id, spec.model_id, spec.model_version, spec.schema_version,
        spec.maximum_input_characters, spec.maximum_facts_per_source, identity.execution, identity.capabilities,
        qualifier, policy, identity.language_hint, WORKFLOW_BEHAVIOURS]);
    // Strings, integers, nulls, a boolean and arrays of them always
    // serialize; a failure would be a serde_json defect, not an input.
    DerivationIdentity::canonical_data(&parts).expect("fact workflow recipe source is serializable")
}
