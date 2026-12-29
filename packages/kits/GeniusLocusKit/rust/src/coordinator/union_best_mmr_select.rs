//! `EstateCoordinator::union_best_mmr_select`: Greedy MMR selection with windowed tie resolution
//! (union-best step 10).
//! Over 150 lines: one method; splitting it would be a logic edit, outside this mechanical conversion.

use super::*;

impl EstateCoordinator {
    /// Greedy MMR selection with windowed tie resolution (union-best step 10).
    /// Shared by every UnionBest
    /// scoring strategy (matrixAware, raw, rrf, discriminative).
    ///
    /// Inputs are parallel per-slot columns:
    /// - `scores`: the step 9 relevance score in [0, 1].
    /// - `source_masks`: the five-lane u16 bitset per slot.
    /// - `admissible`: whether the slot is in the frame-admissible pool
    ///   (`drawer_index`). Only admissible slots enter the loop (RD-01 §F1): a
    ///   frame-excluded candidate must not update `max_sim` for the admissible
    ///   ones. After a failed pool load (`pool.getDrawers`) every slot is
    ///   admissible, its admissibility being unknown.
    /// - `content_key` / `shingles`: from `union_best_mmr_bodies`.
    /// - `subjects`: the presentation-sort secondary key (nil subject as "").
    ///
    /// Selection: each pick is the argmax of λ·score − (1−λ)·ρ·maxSim, where
    /// maxSim is the highest similarity to any already-selected slot (updated
    /// incrementally after each pick, O(n·k) not O(n²·k)) and ρ is
    /// `similarity_scale`: the step 8.5 budget redistribution factor
    /// (`RecallSignalBudget::redistribution`) on the MatrixAware branch, 1.0 on
    /// the raw/rrf/discriminative branch whose relevance no budget touches. The
    /// redistributed score is ρ× the score the same columns produced before
    /// exclusion while maxSim is a Jaccard in [0, 1]; scaling the penalty by ρ
    /// keeps the admission decision invariant under column exclusion (COL-2).
    /// The argmax is a
    /// TOTAL order — higher MMR score wins; on an exact tie the lower content
    /// key wins (content is stable for a seed, ids are minted per estate) —
    /// so two identical recalls select identically. Similarity is the shingle
    /// Jaccard (`similarity_sets`, |∩|/|∪|)
    /// when both slots carry a set, else the sourceMask Jaccard.
    ///
    /// Windowed tie resolution (DECISION_SCORE_TRANSPARENT_ORDERING 2026-08-24,
    /// ruling 1): phase 1 fills the 2N working view; the view is sorted into
    /// presentation order (score DESC, subject ASC; exact equals unspecified by
    /// design, ruling 3) and cut at N. When the slot at N−1 shares its score
    /// with the slot at N, phase 2 continues the SAME loop (`unselected` and
    /// `max_sim` carried over, no restart) to 4N and returns the whole tie
    /// group when its break lies within 4N, the whole 4N view when the pool is
    /// exhausted, or only the determinate prefix above the tie group with
    /// `tie.nonDeterminate` recorded. `plan.frontier_k = min(max(limit*4, 64),
    /// 256)` already over-fetches the 4N window for limit ≤ 64.
    ///
    /// Returns the selected slot indices in presentation order.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn union_best_mmr_select(
        scores: &[f32],
        source_masks: &[u16],
        admissible: &[bool],
        content_key: &[&str],
        shingles: &[Option<BTreeSet<String>>],
        subjects: &[&str],
        // ADR-027 D3: each slot's container (its `parent_node_id`, lowercase)
        // when chest-aware diversity is in force, else all `None`; two slots
        // sharing a container score 1.0 before any shingle compare.
        containers: &[Option<String>],
        lambda: f32,
        similarity_scale: f32,
        limit: usize,
        degraded_stages: &mut Vec<String>,
    ) -> Vec<usize> {
        let count = scores.len();
        let mut max_sim = vec![0.0_f32; count];
        let mut selected: Vec<usize> = Vec::new();
        // Ascending slot order: the only remaining tie (equal MMR score AND
        // equal content key, i.e. identical bodies) resolves to the lower slot.
        let mut unselected: Vec<usize> = (0..count).filter(|&i| admissible[i]).collect();

        // One greedy pick, shared by both phases: argmax, move the winner to
        // `selected`, then raise `max_sim` over the remaining slots.
        let pick = |unselected: &mut Vec<usize>, selected: &mut Vec<usize>, max_sim: &mut Vec<f32>| {
            let mut best: Option<(usize, usize)> = None; // (position in unselected, slot)
            let mut best_mmr = -f32::MAX;
            for (pos, &i) in unselected.iter().enumerate() {
                let mmr = lambda * scores[i] - (1.0 - lambda) * similarity_scale * max_sim[i];
                let better = match best {
                    None => true,
                    Some((_, b)) => mmr > best_mmr
                        || (mmr == best_mmr && content_key[i] < content_key[b]),
                };
                if better {
                    best_mmr = mmr;
                    best = Some((pos, i));
                }
            }
            let (pos, best_idx) = best.expect("pick runs only while unselected is non-empty");
            unselected.remove(pos);
            selected.push(best_idx);
            for &i in unselected.iter() {
                let sim = Self::union_best_pair_similarity(
                    &containers[best_idx], &containers[i], &shingles[best_idx], &shingles[i], source_masks[best_idx], source_masks[i]);
                if sim > max_sim[i] {
                    max_sim[i] = sim;
                }
            }
        };

        // Presentation comparator: score DESC, then subject ASC. A NaN score
        // compares as neither greater nor smaller, which `partial_cmp` → Equal
        // reproduces.
        let presentation = |a: &usize, b: &usize| -> std::cmp::Ordering {
            let (sa, sb) = (scores[*a], scores[*b]);
            if sa != sb {
                return sb.partial_cmp(&sa).unwrap_or(std::cmp::Ordering::Equal);
            }
            subjects[*a].cmp(subjects[*b])
        };

        // Phase 1 — fill the 2N working view.
        let work_limit_2n = limit.saturating_mul(2).min(count);
        while selected.len() < work_limit_2n && !unselected.is_empty() {
            pick(&mut unselected, &mut selected, &mut max_sim);
        }
        let mut sorted_2n = selected.clone();
        sorted_2n.sort_by(|a, b| presentation(a, b));

        // Tie check at the presentation boundary. `sorted_2n.len() > limit`
        // implies limit ≥ 1 here (the view holds at most 2·limit slots).
        let presentation_cut = limit.min(sorted_2n.len());
        let tie_at_cut = sorted_2n.len() > limit
            && presentation_cut > 0
            && scores[sorted_2n[presentation_cut - 1]] == scores[sorted_2n[presentation_cut]];
        if !tie_at_cut {
            sorted_2n.truncate(presentation_cut);
            return sorted_2n;
        }

        // Phase 2 — continue MMR to 4N from exactly where phase 1 stopped.
        let work_limit_4n = limit.saturating_mul(4).min(count);
        while selected.len() < work_limit_4n && !unselected.is_empty() {
            pick(&mut unselected, &mut selected, &mut max_sim);
        }
        let mut sorted_4n = selected;
        sorted_4n.sort_by(|a, b| presentation(a, b));
        let tied_score = scores[sorted_2n[presentation_cut - 1]];
        if let Some(break_at) = sorted_4n.iter().position(|&i| scores[i] < tied_score) {
            // Break found within 4N: return the WHOLE tie group (deliberate
            // expansion past the requested limit — the scores decide).
            sorted_4n.truncate(break_at);
            sorted_4n
        } else if unselected.is_empty() {
            // Pool exhausted before the 4N cap: nothing else exists; every
            // slot of the 4N view is equally valid, any subset would be
            // arbitrary.
            sorted_4n
        } else {
            // The tie group extends past the 4N window: return only the
            // determinate prefix above it and tell the caller.
            let tie_group_start = sorted_4n
                .iter()
                .position(|&i| scores[i] == tied_score)
                .unwrap_or(0);
            sorted_4n.truncate(tie_group_start);
            degraded_stages.push("tie.nonDeterminate".to_string());
            sorted_4n
        }
    }
}
