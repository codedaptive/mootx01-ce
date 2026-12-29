//! `evaluate`: the pairwise pure contradiction evaluation.

use super::{
    normalize, pair_id, sha256_hex, ConflictCardinality, ConflictClaimStatus, ConflictOutcome,
    ConflictOutcomeKind, ConflictReason, ConflictRuleRegistry, ConflictSignature, TemporalBasis,
};

/// Pairwise pure evaluation (SUBSTRATEML_SPEC §5.27, Outcome precedence).
/// Accepted-supersession context is a caller-supplied boolean: the caller
/// resolves accepted supersedes tunnels and passes the result in; this
/// evaluator reads no storage and stays pure.
pub fn evaluate(
    a: &ConflictSignature,
    b: &ConflictSignature,
    registry: &ConflictRuleRegistry,
    accepted_supersession: bool,
) -> ConflictOutcome {
    let outcome = |kind: ConflictOutcomeKind, reasons: Vec<ConflictReason>| {
        let mut source_ids = vec![a.source_drawer_id.clone(), b.source_drawer_id.clone()];
        source_ids.sort();
        let mut digests = vec![
            sha256_hex(&format!("dcp1|value|{}", a.value.canonical_bytes())),
            sha256_hex(&format!("dcp1|value|{}", b.value.canonical_bytes())),
        ];
        digests.sort();
        ConflictOutcome {
            kind,
            result_id: pair_id(&a.stable_id(), &b.stable_id()),
            rule_id: a.rule_id.clone(),
            rule_version: a.rule_version,
            key: a.key.clone(),
            dimension: a.dimension.clone(),
            source_drawer_ids: source_ids,
            value_digests: digests,
            temporal_bases: {
                let mut bases = vec![
                    a.validity.canonical_bytes(),
                    b.validity.canonical_bytes(),
                ];
                bases.sort();
                bases
            },
            reasons,
        }
    };

    // 1. InvalidInput.
    if a.validity.is_malformed()
        || b.validity.is_malformed()
        || a.key.is_empty()
        || b.key.is_empty()
        || a.source_drawer_id.is_empty()
        || b.source_drawer_id.is_empty()
        || matches!(a.status, ConflictClaimStatus::Withdrawn | ConflictClaimStatus::Rejected)
        || matches!(b.status, ConflictClaimStatus::Withdrawn | ConflictClaimStatus::Rejected)
    {
        return outcome(ConflictOutcomeKind::InvalidInput, vec![ConflictReason::ParseAmbiguous]);
    }

    // 2. Irrelevant: different coordinate.
    if normalize::dimension_key(&a.key) != normalize::dimension_key(&b.key)
        || normalize::dimension_key(&a.dimension) != normalize::dimension_key(&b.dimension)
    {
        return outcome(ConflictOutcomeKind::Irrelevant, vec![ConflictReason::ScopeMismatch]);
    }

    let mut reasons = vec![ConflictReason::SameCoordinate];

    let Some(rule) = registry.rule_for_dimension(&a.dimension) else {
        reasons.push(ConflictReason::RuleUnknown);
        return outcome(ConflictOutcomeKind::CandidateReview, reasons);
    };

    // 3. Agreement.
    if a.value.is_equivalent(&b.value) {
        reasons.push(ConflictReason::ValueEquivalent);
        return outcome(ConflictOutcomeKind::Agreement, reasons);
    }

    // 4. CompatiblePlurality.
    match rule.cardinality {
        ConflictCardinality::Set | ConflictCardinality::Bag => {
            reasons.push(ConflictReason::CardinalityMulti);
            return outcome(ConflictOutcomeKind::CompatiblePlurality, reasons);
        }
        ConflictCardinality::Unknown => {
            reasons.push(ConflictReason::RuleUnknown);
            return outcome(ConflictOutcomeKind::CandidateReview, reasons);
        }
        ConflictCardinality::Single => {}
    }

    // 5. HistoricalSuccession.
    if accepted_supersession {
        reasons.push(ConflictReason::AcceptedSupersession);
        return outcome(ConflictOutcomeKind::HistoricalSuccession, reasons);
    }
    match a.validity.overlaps(&b.validity) {
        Some(false) => {
            reasons.push(ConflictReason::ValidityDisjoint);
            return outcome(ConflictOutcomeKind::HistoricalSuccession, reasons);
        }
        Some(true) => reasons.push(ConflictReason::ValidityOverlap),
        None => {
            // v0.1 policy `unknown-pair-concurrent` (SUBSTRATEML_SPEC §5.27,
            // Time semantics).
            if matches!(a.validity, TemporalBasis::Unknown)
                && matches!(b.validity, TemporalBasis::Unknown)
            {
                reasons.push(ConflictReason::ValidityUnknown);
            } else {
                reasons.push(ConflictReason::ValidityUnknown);
                return outcome(ConflictOutcomeKind::CandidateReview, reasons);
            }
        }
    }

    // 6. ProvenContradiction.
    reasons.push(ConflictReason::ValuesExclusive);
    outcome(ConflictOutcomeKind::ProvenContradiction, reasons)
}
