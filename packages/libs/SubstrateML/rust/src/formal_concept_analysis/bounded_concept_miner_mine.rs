//! Inherent impl of `BoundedConceptMiner`: `mine`, the seed-and-close pass.
//! Mirrors `BoundedConceptMiner+Mine.swift`.

use std::collections::HashSet;

use super::{
    BoundedConceptMiner, FormalAttribute, FormalConcept, FormalContext, RowId, SeedMode,
    StabilityEstimator,
};

impl BoundedConceptMiner {
    /// Mines bounded concepts from `context`. Returns concepts
    /// sorted by support descending, then intent size ascending,
    /// then lexicographic intent (the stable key), truncated to
    /// `max_concepts`.
    pub fn mine(&self, context: &FormalContext) -> Vec<FormalConcept> {
        if self.max_concepts == 0 || self.max_intent_size == 0 || context.row_count() == 0 {
            return Vec::new();
        }
        let support = std::cmp::max(1, self.min_support);

        // Pass 1: seed from frequent single attributes.
        // Collect frequent attribute indices for the optional pair
        // pass — this avoids re-scanning all attributes in pass 2.
        let mut seen_intents: HashSet<Vec<FormalAttribute>> = HashSet::new();
        let mut concepts: Vec<FormalConcept> = Vec::new();
        let mut frequent_attr_indices: Vec<usize> = Vec::new();

        for a in 0..context.attributes().len() {
            let rows = context.rows_bits_of_attribute(a);
            if rows.popcount() < support {
                continue;
            }
            // Track frequent indices for the pair pass regardless of
            // whether this seed's closure survives the intent-size cap.
            frequent_attr_indices.push(a);

            // closure([seed]) — extent is exactly the seed's rows
            // (single-attribute intent), so the closure is one
            // intent-derivation over that row bitset.
            let intent = context.intent_attributes_of_row_bits(rows);
            if intent.len() > self.max_intent_size {
                continue;
            }
            if !seen_intents.insert(intent.clone()) {
                continue;
            }

            concepts.push(FormalConcept {
                extent: rows.set_bits().into_iter().map(|b| b as RowId).collect(),
                support: rows.popcount(),
                intent,
                stability: None,
            });
        }

        // Pass 2 (multi-seed only): seed from frequent 2-attribute
        // pairs. Pairs are enumerated in sorted-attribute order so
        // the pass is deterministic. `max_seeds` caps the total
        // number of pairs tried (not the number of concepts produced).
        if self.seed_mode == SeedMode::Multi {
            let mut pairs_tried = 0usize;
            'outer: for i in 0..frequent_attr_indices.len() {
                for j in (i + 1)..frequent_attr_indices.len() {
                    if pairs_tried >= self.max_seeds {
                        break 'outer;
                    }
                    pairs_tried += 1;

                    let ai = frequent_attr_indices[i];
                    let aj = frequent_attr_indices[j];

                    // Extent of the pair seed = rows carrying BOTH
                    // attributes — a bitset intersection.
                    let mut pair_rows = context.rows_bits_of_attribute(ai).clone();
                    pair_rows.intersect(context.rows_bits_of_attribute(aj));

                    if pair_rows.popcount() < support {
                        continue;
                    }

                    let intent = context.intent_attributes_of_row_bits(&pair_rows);
                    if intent.len() > self.max_intent_size {
                        continue;
                    }
                    if !seen_intents.insert(intent.clone()) {
                        continue;
                    }

                    concepts.push(FormalConcept {
                        extent: pair_rows
                            .set_bits()
                            .into_iter()
                            .map(|b| b as RowId)
                            .collect(),
                        support: pair_rows.popcount(),
                        intent,
                        stability: None,
                    });
                }
            }
        }

        // Fully-specified ordering: support desc, intent size asc,
        // then lexicographic intent as the stable key.
        concepts.sort_by(|l, r| {
            r.support
                .cmp(&l.support)
                .then(l.intent.len().cmp(&r.intent.len()))
                .then_with(|| l.intent.cmp(&r.intent))
        });
        concepts.truncate(self.max_concepts);

        // Populate sampled Kuznetsov stability when requested.
        if self.stability_budget > 0 {
            for c in &mut concepts {
                c.stability = Some(StabilityEstimator::estimate(
                    c,
                    context,
                    self.stability_budget,
                    self.stability_seed,
                ));
            }
        }

        concepts
    }
}
