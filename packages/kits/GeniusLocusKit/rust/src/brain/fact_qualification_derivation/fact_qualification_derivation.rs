// brain/fact_qualification_derivation/fact_qualification_derivation.rs — the
// qualification derivation's identity: its task, recipe and work keys.
use fact_extraction_kit::{FactQualificationPolicy, FactQualifier, FactShapeCatalog};
use locus_kit::drawer::Drawer;
use crate::derivations::{DerivationIdentity, SourceByteRange, WorkKey};
use crate::derivations::FactDerivationAdapter;

pub(crate) struct FactQualificationDerivation;
impl FactQualificationDerivation {
    pub const TASK_ID: &'static str = "fact-qualification";
    pub const SEMANTIC_RECIPE_ID: &'static str = "shape-classifier-v1";

    /// The whole-source qualification work key for `source` under `qualifier`
    /// and `policy`.
    pub fn work_key(estate_id: &str, source: &Drawer, qualifier: &dyn FactQualifier,
        policy: &FactQualificationPolicy, language_hint: Option<&str>) -> WorkKey {
        Self::work_key_for_revision(FactDerivationAdapter::source_revision(estate_id, source),
            qualifier, policy, language_hint)
    }

    /// The whole-source qualification work key for a source revision. Its
    /// target policy revision is the SHA-256 (lowercase hex) of the exact
    /// `policy_source` bytes, so both ports file one decision under one key.
    pub fn work_key_for_revision(revision: crate::derivations::SourceRevision, qualifier: &dyn FactQualifier,
        policy: &FactQualificationPolicy, language_hint: Option<&str>) -> WorkKey {
        WorkKey::new(revision, Self::TASK_ID, Self::SEMANTIC_RECIPE_ID, FactShapeCatalog::CATALOG_ID,
            DerivationIdentity::raw_digest(&Self::policy_source(qualifier, policy, language_hint)))
    }

    /// The qualification's identity inputs as one canonical JSON array, the
    /// twelve parts in this order: package id, provider recipe id, task recipe
    /// id, execution identity, shape catalog digest, profile id, mode,
    /// qualified-for-filtering (a JSON boolean), the languages (a JSON array
    /// sorted by UTF-8 bytes), language hint, and the positive and negative
    /// thresholds' IEEE-754 bit patterns in lowercase hex.
    ///
    /// Why an array and not a separator join: the ids, the languages and the
    /// hint are free text (ASCII is the only rule on three of them), so any
    /// separator can occur inside a part. JSON string escaping makes the
    /// encoding injective: two different inputs never give the same bytes. A
    /// missing execution identity or hint is `null`, never `""`, so absent and
    /// empty stay distinct. `String`'s `Ord` is byte order, the order the
    /// languages are sorted by. The bytes are `DerivationIdentity::canonical_data`
    /// (serde_json, no slash escaping); the shared fixture
    /// `P14-qualification-work-key.json` pins them.
    pub fn policy_source(qualifier: &dyn FactQualifier, policy: &FactQualificationPolicy,
        language_hint: Option<&str>) -> Vec<u8> {
        let mode = match policy.mode { fact_extraction_kit::FactQualificationMode::Shadow => "shadow",
            fact_extraction_kit::FactQualificationMode::Filter => "filter" };
        let mut languages = policy.languages.clone();
        languages.sort();
        let parts = serde_json::json!([
            qualifier.package_id(), qualifier.provider_recipe_id(), qualifier.task_recipe_id(),
            qualifier.execution_identity(), FactShapeCatalog::DIGEST, policy.profile_id, mode,
            policy.qualified_for_filtering, languages, language_hint,
            format!("{:x}", policy.positive_threshold.to_bits()),
            format!("{:x}", policy.negative_threshold.to_bits()),
        ]);
        // A JSON value of strings, nulls, a boolean and a string array always
        // serializes; a failure would be a serde_json defect, not an input.
        DerivationIdentity::canonical_data(&parts).expect("qualification policy source is serializable")
    }

    pub fn scoped_work_key(mut base:WorkKey,shapes:&[String],scope:&SourceByteRange)->WorkKey {
        let mut shapes=shapes.to_vec();shapes.sort();shapes.dedup();
        base.target_policy_revision=DerivationIdentity::content_digest(&format!("{}|qualification-scope-v1|{}:{}|{}",
            base.target_policy_revision,scope.start,scope.end,shapes.join(",")));
        base
    }
}
