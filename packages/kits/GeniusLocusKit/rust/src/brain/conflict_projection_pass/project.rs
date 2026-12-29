// brain/conflict_projection_pass/project.rs — projects KGFacts into conflict
// signatures under a rule registry.

use locus_kit::adjectives::State;
use locus_kit::kg_fact::KGFact;
use std::collections::HashMap;
use substrate_ml::conflict_projection::{
    normalize, ConflictClaimStatus, ConflictRuleRegistry, ConflictSignature, TemporalBasis,
};

use super::{conflict_key, evidence_locator_for_fact, ConflictProjectionDiagnostics, ConflictProjectionResult};

/// Project `facts` into signatures under `registry`.
///
/// `event_time_seconds_by_source_drawer` carries source-drawer event
/// times in EPOCH SECONDS (M0 §3 temporal bytes are `t:pt:<epoch-secs>`).
/// The caller owns the units conversion at the estate seam — the Rust
/// drawer clock is epoch-millisecond, so the caller divides there,
/// and this parameter name carries the unit to keep the KI-003 ms/secs
/// trap out of this layer. A drawer absent from the map projects with
/// Unknown validity (M0 §5). `transaction_time` per fact is derived here
/// from the fact's epoch-millisecond `filed_at` for the same reason.
pub fn project(
    facts: &[KGFact],
    event_time_seconds_by_source_drawer: &HashMap<String, i64>,
    registry: &ConflictRuleRegistry,
) -> ConflictProjectionResult {
    let mut diagnostics = ConflictProjectionDiagnostics::default();
    let mut signatures: Vec<ConflictSignature> = Vec::with_capacity(facts.len());

    for fact in facts {
        diagnostics.scanned += 1;
        if fact.state() != State::Active {
            diagnostics.inactive += 1;
            continue;
        }
        let dimension = normalize::dimension_key(&fact.predicate);
        let Some(rule) = registry.rule_for_dimension(&dimension) else {
            diagnostics.unregistered += 1;
            continue;
        };
        let Some(value) = (rule.normalize)(&fact.object) else {
            diagnostics.unparsed += 1;
            continue;
        };
        let validity = match event_time_seconds_by_source_drawer.get(&fact.source_drawer_id) {
            Some(&seconds) => TemporalBasis::Point { epoch_seconds: seconds },
            None => TemporalBasis::Unknown,
        };
        diagnostics.projected += 1;
        signatures.push(ConflictSignature {
            key: conflict_key(rule.rule_id, &fact.subject),
            dimension: rule.dimension.to_string(),
            value,
            source_drawer_id: fact.source_drawer_id.clone(),
            // Transaction time is the fact's filing instant. LocusKit's
            // Rust clock is epoch-millisecond (KI-003); the identity
            // domain is whole seconds, so the value is floored (div_euclid).
            transaction_time: fact.filed_at.div_euclid(1000),
            validity,
            status: ConflictClaimStatus::Asserted,
            rule_id: rule.rule_id.to_string(),
            rule_version: rule.version,
            extractor_id: None,
            evidence_locator: Some(evidence_locator_for_fact(&fact.id)),
        });
    }
    ConflictProjectionResult { signatures, diagnostics }
}
