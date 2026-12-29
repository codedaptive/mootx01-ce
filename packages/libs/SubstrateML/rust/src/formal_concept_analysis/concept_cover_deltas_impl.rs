//! Inherent impl of `ConceptCoverDeltas`: `covering`.

use std::collections::HashSet;

use super::{ConceptCoverDeltas, CoverDelta, FormalAttribute, FormalConcept};

impl ConceptCoverDeltas {
    /// Derives the cover-delta set from an emitted concept set. Each
    /// delta `A → (B \ A)` is emitted when `A.intent ⊂ B.intent` and
    /// no `C` in the input has `A.intent ⊂ C.intent ⊂ B.intent`.
    ///
    /// Complexity: O(n² × n) over the concept count — quadratic
    /// concept scan plus a linear intermediate check per candidate
    /// cover pair. Suitable for the bounded concept sets this engine
    /// emits (hundreds, not millions).
    ///
    /// Structural only: cover deltas hold within the emitted concept
    /// set, not universally across all context rows.
    pub fn covering(concepts: &[FormalConcept]) -> ConceptCoverDeltas {
        if concepts.len() < 2 {
            return ConceptCoverDeltas { cover_deltas: Vec::new() };
        }

        // Sort by intent size ascending so that for any cover pair
        // (i, j), any intermediate concept k (si ⊂ sk ⊂ sj) must
        // satisfy |si| < |sk| < |sj| and therefore appear at an
        // index strictly between i and j.
        let mut sorted = concepts.to_vec();
        sorted.sort_by(|l, r| {
            l.intent.len().cmp(&r.intent.len())
                .then_with(|| l.intent.cmp(&r.intent))
        });

        // Pre-build HashSets for subset testing.
        let intent_sets: Vec<HashSet<&FormalAttribute>> = sorted
            .iter()
            .map(|c| c.intent.iter().collect())
            .collect();

        let mut cover_deltas: Vec<CoverDelta> = Vec::new();

        for i in 0..sorted.len() {
            for j in (i + 1)..sorted.len() {
                let si = &intent_sets[i];
                let sj = &intent_sets[j];

                // si must be a proper subset of sj.
                if !si.iter().all(|a| sj.contains(a)) {
                    continue;
                }

                // Check for any intermediate k between i and j.
                // Since the array is size-sorted, any intermediate
                // concept must sit at an index strictly between i
                // and j. Note: equal-size intents are fully distinct
                // (the concept set is deduplicated), so no false
                // positives from equal-size concepts.
                let has_intermediate = (i + 1..j).any(|k| {
                    let sk = &intent_sets[k];
                    si.iter().all(|a| sk.contains(a))
                        && sk.iter().all(|a| sj.contains(a))
                        && sk != si
                        && sk != sj
                });

                if has_intermediate {
                    continue;
                }

                // Emit A → (B \ A), added_attributes sorted.
                let mut added_attributes: Vec<FormalAttribute> = sorted[j]
                    .intent
                    .iter()
                    .filter(|a| !si.contains(a))
                    .cloned()
                    .collect();
                added_attributes.sort();

                cover_deltas.push(CoverDelta {
                    lower_intent: sorted[i].intent.clone(),
                    added_attributes,
                });
            }
        }

        // Sort: lower_intent size asc, then lex on lower_intent, then
        // lex on added_attributes.
        cover_deltas.sort_by(|l, r| {
            l.lower_intent.len().cmp(&r.lower_intent.len())
                .then_with(|| l.lower_intent.cmp(&r.lower_intent))
                .then_with(|| l.added_attributes.cmp(&r.added_attributes))
        });

        ConceptCoverDeltas { cover_deltas }
    }
}
