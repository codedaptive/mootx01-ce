// Shared builders for the tiered contradiction search tests: lexical and
// typed findings, and proven pairs from the real sweep core.

use std::collections::{HashMap, HashSet};

use super::*;
use crate::brain::conflict_projection_sweep::{run_sweep, ConflictFinding, SWEEP_DEFAULT_BUCKET_CAP};
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::kg_fact::KGFact;
use substrate_ml::conflict_projection::ConflictRuleRegistry;

pub(super) fn lexical(tier: ContradictionTier, a: &str, b: &str, score: f32) -> TierFinding {
    let (da, db) = ordered_pair(a, b);
    TierFinding {
        tier,
        pair_key: tiered_pair_key(a, b),
        drawer_a: da,
        drawer_b: db,
        cue_kind: Some(
            if tier == ContradictionTier::LexicalValue {
                "value_divergence"
            } else {
                "negation_asymmetry"
            }
            .to_string(),
        ),
        rule_id: None,
        rule_version: None,
        score: Some(score),
        source_snippet: Some("s".to_string()),
        target_snippet: Some("t".to_string()),
        result_id: None,
        coordinate_digest: None,
        sensitivity_ceiling_raw: None,
    }
}

pub(super) fn typed(a: &str, b: &str, result_id: &str) -> TierFinding {
    let (da, db) = ordered_pair(a, b);
    TierFinding {
        tier: ContradictionTier::TypedProven,
        pair_key: tiered_pair_key(a, b),
        drawer_a: da,
        drawer_b: db,
        cue_kind: None,
        rule_id: Some("employment.employer.v1".to_string()),
        rule_version: Some("1".to_string()),
        score: None,
        source_snippet: None,
        target_snippet: None,
        result_id: Some(result_id.to_string()),
        coordinate_digest: Some(format!("digest-{result_id}")),
        sensitivity_ceiling_raw: Some(AdjectiveSensitivity::Normal.raw_value()),
    }
}

/// Proven findings for the tier-1 ranking tests, produced through
/// the real pure sweep core, since `ConflictFinding` has no test-only constructor.
pub(super) fn proven_pair(subject: &str, d1: &str, d2: &str) -> ConflictFinding {
    let facts = vec![
        KGFact::new(
            format!("{subject}-f1"),
            subject.into(),
            "Employer".into(),
            "Acme Robotics".into(),
            d1.into(),
            1_700_000_000_000,
        ),
        KGFact::new(
            format!("{subject}-f2"),
            subject.into(),
            "Employer".into(),
            "Beta Corp".into(),
            d2.into(),
            1_700_000_000_000,
        ),
    ];
    let times: HashMap<String, i64> =
        [(d1.to_string(), 500), (d2.to_string(), 500)].into();
    let sens: HashMap<String, i64> = [
        (d1.to_string(), AdjectiveSensitivity::Normal.raw_value()),
        (d2.to_string(), AdjectiveSensitivity::Normal.raw_value()),
    ]
    .into();
    let report = run_sweep(
        &facts,
        &times,
        &sens,
        &HashSet::new(),
        &ConflictRuleRegistry::v01(),
        SWEEP_DEFAULT_BUCKET_CAP,
    );
    report.proven[0].clone()
}
