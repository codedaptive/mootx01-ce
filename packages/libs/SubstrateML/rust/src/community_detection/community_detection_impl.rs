// community_detection/community_detection_impl.rs
//
// Inherent impl of `CommunityDetection`: Louvain phase 1 (`detect`) and the
// phase-2 aggregation loop (`detect_full`). This file is over 150 lines because
// the public `detect`/`detect_full` drive the Louvain helpers (`detect_core`,
// `condense`, `total_edge_weight`, `emit_community_assignment`), kept beside them
// as in CommunityDetection.swift.

use std::collections::HashMap;
use intellectus_lib::{StatSample, report};
use crate::viz_graph_signals::VizGraphSignals;
use super::CommunityDetection;

impl CommunityDetection {
    /// Run Louvain phase 1 on a symmetric weighted adjacency.
    /// Returns a canonical community label for each node, with
    /// labels 0..K-1 assigned in order of first appearance.
    ///
    /// VizGraph telemetry: when monitoring is enabled, emits
    /// `VizGraphSignals::COMMUNITY_ASSIGNMENT` with the number of
    /// communities found, tagged by estate and node count. Off-path
    /// is a single AtomicBool load + branch — no allocation.
    ///
    /// # Parameters
    /// - `adjacency`: The weighted adjacency list.
    /// - `max_passes`: Maximum Louvain phase-1 passes.
    /// - `estate`: Estate identifier tag for VizGraph telemetry.
    /// - `ts`: Caller-supplied epoch seconds. Never read a clock here.
    pub fn detect(adjacency: &[Vec<(usize, f64)>], max_passes: usize,
                  estate: &str, ts: f64) -> Vec<usize> {
        let n = adjacency.len();
        if n == 0 {
            return Vec::new();
        }
        // Degenerate zero-weight graph: identity labeling, no emit.
        if Self::total_edge_weight(adjacency) < 1.0e-30 {
            return (0..n).collect();
        }

        let result = Self::detect_core(adjacency, max_passes, 1.0);
        Self::emit_community_assignment(&result, n, estate, ts);
        result
    }

    /// Run full Louvain — phase 1 plus the phase-2 aggregation loop —
    /// on the supplied graph. Returns a community label for each node,
    /// 0..K-1 in order of first appearance.
    ///
    /// Each level runs phase-1 local-move to convergence, then
    /// condenses the partition into a supernode graph (intra-community
    /// weight becomes a supernode self-loop; inter-community weight
    /// becomes a supernode edge) and recurses until a level produces no
    /// merges (K == node count) or `max_levels` is exhausted.
    ///
    /// VizGraph telemetry: emits exactly ONE
    /// `VizGraphSignals::COMMUNITY_ASSIGNMENT` signal for the FINAL
    /// partition at the outer boundary, no matter how many levels run —
    /// the per-level cores are non-emitting. Same tag set as `detect`.
    ///
    /// # Parameters
    /// - `adjacency`: The weighted adjacency list (symmetric; self-loops
    ///   permitted, counted once toward degree).
    /// - `max_levels`: Maximum aggregation levels (typical convergence
    ///   is 2-4 levels).
    /// - `max_passes`: Maximum phase-1 passes per level.
    /// - `resolution`: Reichardt-Bornholdt gamma scaling the
    ///   degree-penalty term of the gain. 1.0 is classical Louvain. A
    ///   supernode with degree k and edge weight w into a target
    ///   community merges whenever gamma < w/k — scale-invariant — so
    ///   small gamma absorbs strongly-paired supernodes into hub
    ///   communities without gluing large continents together (their
    ///   thresholds shrink as w_bridge/m).
    /// - `estate`: Estate identifier tag for VizGraph telemetry.
    /// - `ts`: Caller-supplied epoch seconds. Never read a clock here.
    pub fn detect_full(adjacency: &[Vec<(usize, f64)>], max_levels: usize,
                       max_passes: usize, resolution: f64,
                       estate: &str, ts: f64) -> Vec<usize> {
        let n = adjacency.len();
        if n == 0 {
            return Vec::new();
        }
        // Degenerate zero-weight graph: identity labeling, no emit —
        // same contract as detect.
        if Self::total_edge_weight(adjacency) < 1.0e-30 {
            return (0..n).collect();
        }

        // Level 0: phase 1 on the input graph. Labels are canonical
        // (0..K-1 by first appearance), which makes the label double as
        // the supernode index for condensation.
        let mut global_labels = Self::detect_core(adjacency, max_passes, resolution);
        let mut level_graph: Vec<Vec<(usize, f64)>> = adjacency.to_vec();
        let mut level_labels = global_labels.clone();

        for _ in 0..max_levels {
            // Canonical labels => K = max + 1. K == node count means the
            // level produced no merges: the partition is stable, stop.
            let k = level_labels.iter().max().map_or(0, |&mx| mx + 1);
            if k == level_graph.len() {
                break;
            }

            let condensed = Self::condense(&level_graph, &level_labels, k);
            let super_labels = Self::detect_core(&condensed, max_passes, resolution);

            // Project the supernode partition down to original nodes.
            // Composition of canonical maps is canonical, so
            // global_labels stays a valid supernode index for the next
            // level.
            for label in global_labels.iter_mut() {
                *label = super_labels[*label];
            }
            level_graph = condensed;
            level_labels = super_labels;
        }

        let result = Self::canonicalize(&global_labels);
        Self::emit_community_assignment(&result, n, estate, ts);
        result
    }

    /// Sum of all adjacency entry weights (= 2m for a symmetric graph
    /// where self-loops appear once).
    fn total_edge_weight(adjacency: &[Vec<(usize, f64)>]) -> f64 {
        adjacency.iter()
            .map(|row| row.iter().map(|&(_, w)| w).sum::<f64>())
            .sum()
    }

    /// Phase-1 local-move engine shared by `detect` and `detect_full`.
    /// Non-emitting: telemetry is the caller's responsibility, which is
    /// what keeps `detect_full` at exactly one signal across all levels.
    /// Returns canonical labels.
    fn detect_core(adjacency: &[Vec<(usize, f64)>], max_passes: usize,
                   resolution: f64) -> Vec<usize> {
        let n = adjacency.len();
        if n == 0 {
            return Vec::new();
        }

        // Each node starts in its own community.
        let mut community: Vec<usize> = (0..n).collect();

        // Weighted degree of each node. Self-loops contribute their
        // weight once (they appear once in the adjacency row).
        let mut degree = vec![0.0f64; n];
        let mut two_m = 0.0;
        for i in 0..n {
            let d: f64 = adjacency[i].iter().map(|&(_, w)| w).sum();
            degree[i] = d;
            two_m += d;
        }
        if two_m < 1.0e-30 {
            return community;
        }
        let m = two_m / 2.0;

        // Sum of degrees in each community (sigma).
        let mut sigma = degree.clone();

        // Phase 1 loop: iterate until no improving move.
        for _ in 0..max_passes {
            let mut improved = false;
            for i in 0..n {
                let current = community[i];
                let k_i = degree[i];

                // Compute k_{i, C} for every neighbor community.
                // Self-loops are excluded: they belong to the node, not
                // to any candidate move.
                let mut k_i_into: HashMap<usize, f64> = HashMap::new();
                for &(j, w) in &adjacency[i] {
                    if j == i {
                        continue;
                    }
                    *k_i_into.entry(community[j]).or_insert(0.0) += w;
                }

                // Modularity gain of moving i from `current` to a
                // candidate community, with resolution gamma:
                //
                //   sigma_a_excl = sigma[current] - k_i
                //   gain(C) = (k_{i,C} - k_{i,current}) / m
                //           - gamma * k_i * (sigma[C] - sigma_a_excl + k_i)
                //             / (2 * m^2)
                //
                // We seek the candidate community maximizing gain.
                // Candidates are evaluated in ascending community-label
                // order so that gain TIES resolve to the lowest label.
                // HashMap iteration order is randomized per process, and
                // an order-dependent tie-break would break bit-identity.
                let k_i_into_current = *k_i_into.get(&current).unwrap_or(&0.0);
                let sigma_a_excl = sigma[current] - k_i;
                let mut candidates: Vec<usize> = k_i_into.keys().copied().collect();
                candidates.sort_unstable();
                let mut best_gain = 0.0;
                let mut best_community = current;
                for candidate in candidates {
                    if candidate == current {
                        continue;
                    }
                    let k_i_into_c = k_i_into[&candidate];
                    let gain = (k_i_into_c - k_i_into_current) / m
                        - resolution * k_i * (sigma[candidate] - sigma_a_excl + k_i)
                          / (2.0 * m * m);
                    if gain > best_gain {
                        best_gain = gain;
                        best_community = candidate;
                    }
                }

                if best_community != current {
                    sigma[current] -= k_i;
                    sigma[best_community] += k_i;
                    community[i] = best_community;
                    improved = true;
                }
            }
            if !improved {
                break;
            }
        }

        // Renumber communities to 0..K-1 for canonical output.
        Self::canonicalize(&community)
    }

    /// Phase-2 condensation: collapse each community into a supernode.
    /// `labels` must be canonical (0..community_count-1) — the label IS
    /// the supernode index.
    ///
    /// Weight bookkeeping preserves total degree exactly: every
    /// adjacency entry (i -> j, w) is accumulated once into row
    /// labels[i], column labels[j]. A symmetric internal edge therefore
    /// lands TWICE on the supernode self-loop (once from each
    /// endpoint), which is the degree-preserving convention — supernode
    /// degree equals the sum of member degrees, and 2m is unchanged
    /// across levels, so modularity at level L+1 equals modularity of
    /// the projected partition at level L. Original self-loops (stored
    /// once) accumulate once.
    ///
    /// Determinism: accumulation runs in ascending node order with each
    /// row in stored order (identical across implementations), and each
    /// supernode's adjacency list is emitted in ascending neighbor
    /// order.
    fn condense(adjacency: &[Vec<(usize, f64)>], labels: &[usize],
                community_count: usize) -> Vec<Vec<(usize, f64)>> {
        let mut rows: Vec<HashMap<usize, f64>> = vec![HashMap::new(); community_count];
        for i in 0..adjacency.len() {
            let a = labels[i];
            for &(j, w) in &adjacency[i] {
                *rows[a].entry(labels[j]).or_insert(0.0) += w;
            }
        }
        let mut condensed = Vec::with_capacity(community_count);
        for row in &rows {
            let mut keys: Vec<usize> = row.keys().copied().collect();
            keys.sort_unstable();
            condensed.push(keys.into_iter().map(|b| (b, row[&b])).collect());
        }
        condensed
    }

    /// VizGraph emit: community.assignment — Louvain partition complete.
    /// The node→community partition is returned to the caller for presentation.
    /// community_count counts distinct labels in the canonical result.
    ///
    /// Off-path when monitoring is disabled: single AtomicBool load +
    /// branch. The macro body is NEVER evaluated when monitoring is off.
    fn emit_community_assignment(result: &[usize], n: usize,
                                 estate: &str, ts: f64) {
        report!({
            let mut seen = std::collections::HashSet::new();
            for &label in result { seen.insert(label); }
            let community_count = seen.len();
            let mut tags = std::collections::HashMap::new();
            tags.insert("estate".to_string(), estate.to_string());
            tags.insert("node_count".to_string(), n.to_string());
            tags.insert("community_count".to_string(), community_count.to_string());
            StatSample::metric(
                VizGraphSignals::COMMUNITY_ASSIGNMENT.to_string(),
                community_count as f64,
                tags,
                ts,
            )
        });
    }
}
