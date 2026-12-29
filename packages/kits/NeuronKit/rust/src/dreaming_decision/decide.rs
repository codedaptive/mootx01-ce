// dreaming_decision/decide.rs
//
// The `decide` function.

use std::collections::{BTreeMap, BTreeSet};

use super::{
    EWC_RETENTION, Observation, EmittedCandidate, Outcome, candidate_key, contrastive_confidence,
};

/// Decide one dreaming cycle over pre-gathered inputs (steps 3-6).
///
/// For each observation, in order: compute the contrastive score, blend
/// with `consolidated[key] * EWC_RETENTION` (keep the larger — step 4),
/// record it; suppress if the key duplicates an existing tunnel, an
/// already-proposed key, or a key emitted earlier this cycle; otherwise
/// emit iff `effective >= min_confidence && attempts >= min_attempts`.
/// THETA supplies persisted proposal keys; ALPHA supplies an empty set.
#[allow(clippy::too_many_arguments)]
pub fn decide(
    observations: &[Observation],
    reward_by_target: &BTreeMap<String, f32>,
    existing_tunnel_keys: &BTreeSet<String>,
    already_proposed_keys: &BTreeSet<String>,
    consolidated: &BTreeMap<String, f32>,
    min_confidence: f32,
    min_attempts: i64,
    min_success_rate: f32,
) -> Outcome {
    let mut emitted: Vec<EmittedCandidate> = Vec::new();
    let mut suppressed_duplicates = 0usize;
    let mut below_threshold = 0usize;
    let mut scores: BTreeMap<String, f32> = BTreeMap::new();
    let mut updated_consolidated = consolidated.clone();
    // Keys emitted this cycle prevent duplicate pairs within one batch
    // from being emitted twice in either mode.
    let mut emitted_keys_this_cycle: BTreeSet<String> = BTreeSet::new();

    for obs in observations {
        let key = candidate_key(&obs.endpoint_a, &obs.endpoint_b);

        // Step 3 + 4: contrastive score, then EWC++ consolidation.
        let raw = contrastive_confidence(&obs.evidence_targets, reward_by_target, min_success_rate);
        let retained = updated_consolidated.get(&key).copied().unwrap_or(0.0) * EWC_RETENTION;
        let effective = raw.max(retained);
        updated_consolidated.insert(key.clone(), effective);
        scores.insert(key.clone(), effective);

        // Step 5: suppress existing tunnels, supplied proposal keys,
        // and keys already emitted this cycle.
        if existing_tunnel_keys.contains(&key)
            || already_proposed_keys.contains(&key)
            || emitted_keys_this_cycle.contains(&key)
        {
            suppressed_duplicates += 1;
            continue;
        }

        // Step 6: gate on confidence AND attempts.
        if effective >= min_confidence && obs.attempts >= min_attempts {
            emitted.push(EmittedCandidate {
                key: key.clone(),
                endpoint_a: obs.endpoint_a.clone(),
                endpoint_b: obs.endpoint_b.clone(),
                attempts: obs.attempts,
                confidence: effective,
            });
            emitted_keys_this_cycle.insert(key);
        } else {
            below_threshold += 1;
        }
    }

    Outcome {
        emitted,
        suppressed_duplicates,
        below_threshold,
        scores,
        updated_consolidated,
    }
}
