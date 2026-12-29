// `run_sweep`: projection, coordinate index and pairwise evaluation, one
// deterministic report. Over 150 lines: `run_sweep` is one function whose
// fail-closed ceiling rationale sits inline, and cutting it would be a logic edit.

use std::collections::{HashMap, HashSet};

use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::kg_fact::KGFact;
use substrate_ml::conflict_projection::{
    evaluate, ConflictOutcomeKind, ConflictRuleRegistry, ConflictSignature,
};

use super::{pair_key, ConflictFinding, ConflictProjectionSweepReport, ConflictSweepCounts};
use crate::brain::conflict_projection_pass::{evidence_locator_for_fact, project, ConflictCoordinateIndex};

/// Run projection + index + evaluation. Pure on its inputs; the caller
/// supplies event times in EPOCH SECONDS and the accepted-supersession
/// pair-key set (ACTIVE `supersedes` tunnels between source drawers).
///
/// `sensitivity_raw_by_source_drawer` is ONE of the two axes of the
/// per-finding redaction ceiling. The other axis, each fact's own
/// sensitivity, is read straight off `facts` and needs no parameter (see
/// the locator map built below).
pub fn run_sweep(
    facts: &[KGFact],
    event_time_seconds_by_source_drawer: &HashMap<String, i64>,
    sensitivity_raw_by_source_drawer: &HashMap<String, i64>,
    accepted_supersession_pairs: &HashSet<String>,
    registry: &ConflictRuleRegistry,
    bucket_cap: usize,
) -> ConflictProjectionSweepReport {
    let projection = project(facts, event_time_seconds_by_source_drawer, registry);
    let mut index = ConflictCoordinateIndex::new(bucket_cap);
    index.insert_all(projection.signatures);

    // Each fact's OWN adjective sensitivity, keyed by the evidence locator
    // its signature carries. A KGFact has a sensitivity axis independent
    // of the drawer it was extracted from, so a Restricted fact filed
    // against a Normal drawer must still raise the finding's ceiling.
    //
    // Keyed PER FACT, never folded into the drawer map. Several facts
    // routinely share one source drawer, and facts filed with no source
    // share the key "" — a drawer-keyed fold would push one sensitive
    // fact's tier onto every unrelated Normal fact behind the same key.
    // That over-redaction is not the safe direction: it silently guts the
    // contradiction surface this lane exists to provide, and nothing
    // surfaces the loss.
    //
    // Derived from `facts` rather than taken as a parameter so the map is
    // complete by construction — every signature in the index was
    // projected from this same slice. A caller cannot hand in a stale or
    // partial map and blank the whole surface through the fail-closed
    // default below.
    let mut sensitivity_raw_by_evidence_locator: HashMap<String, i64> = HashMap::new();
    for fact in facts {
        let locator = evidence_locator_for_fact(&fact.id);
        let raw = fact.adjective_sensitivity().raw_value();
        // Fold duplicates with MAX. Fact ids are unique in the kg_facts
        // table, but `run_sweep` is public and takes an arbitrary slice;
        // on a repeated id the more sensitive reading wins.
        sensitivity_raw_by_evidence_locator
            .entry(locator)
            .and_modify(|existing| *existing = (*existing).max(raw))
            .or_insert(raw);
    }

    let mut counts = ConflictSweepCounts::default();
    let mut proven: Vec<ConflictFinding> = Vec::new();
    let mut historical: Vec<ConflictFinding> = Vec::new();
    let pairs = index.pairs();

    for (a, b) in &pairs {
        let accepted = accepted_supersession_pairs
            .contains(&pair_key(&a.source_drawer_id, &b.source_drawer_id));
        let outcome = evaluate(a, b, registry, accepted);
        // The finding's redaction ceiling: the MAX over four inputs —
        // each endpoint's own KGFact sensitivity and each endpoint's
        // source drawer sensitivity. The two axes are independent; a pair
        // discloses through whichever of them is the more sensitive.
        let ceiling = || -> i64 {
            // Fail closed. ANY of the four inputs that cannot be resolved
            // counts as the MAXIMUM tier, never as Normal: a hydration
            // gap — or a signature carrying no evidence locator — is not
            // evidence of low sensitivity, and the Elevated ceiling the
            // proposal loop enforces
            // (coordinator::propose_conflict_tunnels) must not be
            // passable by a failed lookup.
            //
            // Secret — a real tier — rather than a sentinel like
            // i64::MAX, because this field is documented as a raw
            // AdjectiveSensitivity value and `from_raw` coerces
            // beyond-spec raws back to Normal. Parking an out-of-range
            // value here would re-open the fail-open hole for any future
            // caller that decodes before comparing.
            let unresolved = AdjectiveSensitivity::Secret.raw_value();
            // Both fallbacks inside `fact_raw` are defensive and
            // unreachable through `run_sweep`: every signature in the
            // index came from `project`, which always sets a locator, and
            // the map was built from the same `facts` those signatures
            // were projected from, so the lookup cannot miss. They are
            // kept rather than pruned as dead code because
            // `ConflictSignature` publishes `evidence_locator` as
            // optional for future extractor-sourced signatures — the day
            // one of those arrives this must redact, not resolve to
            // Normal. Reaching them from a test would mean widening this
            // API for the test's benefit alone.
            let fact_raw = |s: &ConflictSignature| -> i64 {
                s.evidence_locator
                    .as_deref()
                    .and_then(|locator| {
                        sensitivity_raw_by_evidence_locator.get(locator).copied()
                    })
                    .unwrap_or(unresolved)
            };
            let ra = sensitivity_raw_by_source_drawer
                .get(&a.source_drawer_id)
                .copied()
                .unwrap_or(unresolved);
            let rb = sensitivity_raw_by_source_drawer
                .get(&b.source_drawer_id)
                .copied()
                .unwrap_or(unresolved);
            fact_raw(a).max(fact_raw(b)).max(ra).max(rb)
        };
        match outcome.kind {
            ConflictOutcomeKind::Agreement => counts.agreement += 1,
            ConflictOutcomeKind::CompatiblePlurality => counts.compatible_plurality += 1,
            ConflictOutcomeKind::HistoricalSuccession => {
                counts.historical_succession += 1;
                historical.push(ConflictFinding {
                    sensitivity_ceiling_raw: ceiling(),
                    outcome,
                });
            }
            ConflictOutcomeKind::ProvenContradiction => {
                counts.proven_contradiction += 1;
                proven.push(ConflictFinding {
                    sensitivity_ceiling_raw: ceiling(),
                    outcome,
                });
            }
            ConflictOutcomeKind::CandidateReview => counts.candidate_review += 1,
            ConflictOutcomeKind::InvalidInput | ConflictOutcomeKind::Irrelevant => {
                counts.unknown_or_invalid += 1
            }
        }
    }
    ConflictProjectionSweepReport {
        diagnostics: projection.diagnostics,
        truncated_buckets: index.truncated_buckets(),
        pairs_evaluated: pairs.len(),
        counts,
        proven,
        historical,
    }
}
