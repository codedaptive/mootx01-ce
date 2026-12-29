// tournament/bradley_terry.rs
//
// The `bradley_terry` function, with its private helpers `EPSILON`, `MAX_ITERATIONS`, `Z95`.
// Over 150 lines: one function.

use intellectus_lib::{report, StatSample};
use std::collections::{BTreeMap, BTreeSet};

use super::{PairwiseOutcome, BradleyTerryScore, TournamentError};
use super::is_strongly_connected::is_strongly_connected;

/// Convergence tolerance: stop when the largest relative change of any
/// linear strength across a sweep falls below this.
const EPSILON: f64 = 1e-9;

/// Hard cap on MM sweeps. The update converges geometrically on a
/// strongly-connected graph; the cap only bounds ill-conditioned
/// inputs.
const MAX_ITERATIONS: usize = 10_000;

/// Standard-normal 0.975 quantile, scaling a standard error to a
/// two-sided 95% interval (`strength ± z·SE`).
const Z95: f64 = 1.96;

/// Fits the Bradley-Terry model and returns one score per competitor,
/// ranked strongest first (ties broken by ascending `competitor_id`).
/// Empty input returns an empty vec. `now_epoch_secs` stamps both telemetry metrics.
pub fn bradley_terry(
    outcomes: &[PairwiseOutcome],
    now_epoch_secs: f64,
) -> Result<Vec<BradleyTerryScore>, TournamentError> {
    // 1. Validate self-pairings regardless of count, then short-circuit
    //    empty input.
    for outcome in outcomes {
        if outcome.winner == outcome.loser {
            return Err(TournamentError::SelfPairing(outcome.winner.clone()));
        }
    }
    if outcomes.is_empty() {
        return Ok(Vec::new());
    }

    // 2. Sorted-unique competitor set. The BTreeSet fixes iteration
    //    order lexicographically; `ids` indexes every array below.
    let mut id_set: BTreeSet<&str> = BTreeSet::new();
    for outcome in outcomes {
        id_set.insert(&outcome.winner);
        id_set.insert(&outcome.loser);
    }
    let ids: Vec<String> = id_set.iter().map(|s| s.to_string()).collect();
    let n = ids.len();
    let mut index: BTreeMap<&str, usize> = BTreeMap::new();
    for (slot, id) in ids.iter().enumerate() {
        index.insert(id.as_str(), slot);
    }

    // 3. Tallies: wins[i] = w_i, pair_count[i][j] = n_ij (symmetric),
    //    win_edge[i][j] = i beat j at least once. Commutative addition,
    //    so order-independent.
    let mut wins = vec![0.0_f64; n];
    let mut pair_count = vec![vec![0.0_f64; n]; n];
    let mut win_edge = vec![vec![false; n]; n];
    for outcome in outcomes {
        if outcome.count <= 0 {
            continue;
        }
        let c = outcome.count as f64;
        let i = index[outcome.winner.as_str()];
        let j = index[outcome.loser.as_str()];
        wins[i] += c;
        pair_count[i][j] += c;
        pair_count[j][i] += c;
        win_edge[i][j] = true;
    }

    // 4. Finiteness gate.
    if !is_strongly_connected(&win_edge, n) {
        return Err(TournamentError::DisconnectedComparisonGraph);
    }

    // 5. MM fixed-point iteration on linear strengths p_i > 0:
    //        p_i ← w_i / Σ_{j≠i} n_ij / (p_i + p_j)
    //    renormalised to geometric mean 1 each sweep (log strengths sum
    //    to zero). Strong connectivity keeps every p_i > 0.
    let mut p = vec![1.0_f64; n];
    for _ in 0..MAX_ITERATIONS {
        let mut p_next = vec![0.0_f64; n];
        for i in 0..n {
            let mut denominator = 0.0;
            for j in 0..n {
                if j == i {
                    continue;
                }
                let nij = pair_count[i][j];
                if nij != 0.0 {
                    denominator += nij / (p[i] + p[j]);
                }
            }
            p_next[i] = wins[i] / denominator;
        }
        let mut log_sum = 0.0;
        for &value in &p_next {
            log_sum += value.ln();
        }
        let geometric_mean = (log_sum / n as f64).exp();
        for value in &mut p_next {
            *value /= geometric_mean;
        }
        let mut max_relative_change = 0.0_f64;
        for i in 0..n {
            let change = (p_next[i] - p[i]).abs() / p[i];
            if change > max_relative_change {
                max_relative_change = change;
            }
        }
        p = p_next;
        if max_relative_change < EPSILON {
            break;
        }
    }

    // 6 & 7. Log strength + diagonal Fisher-information SE.
    //   I_ii = Σ_{j≠i} n_ij · π_ij · π_ji,  π_ij = p_i/(p_i+p_j).
    //   SE_i = 1/√I_ii (diagonal/independence approximation — no matrix
    //   inversion, deterministic, dependency-free; a mild under-estimate
    //   of the true marginal SE). No bootstrap.
    let mut scores: Vec<BradleyTerryScore> = Vec::with_capacity(n);
    for i in 0..n {
        let strength = p[i].ln();
        let mut information = 0.0;
        for j in 0..n {
            if j == i {
                continue;
            }
            let nij = pair_count[i][j];
            if nij == 0.0 {
                continue;
            }
            let total = p[i] + p[j];
            let pi_win = p[i] / total;
            let pj_win = p[j] / total;
            information += nij * pi_win * pj_win;
        }
        let standard_error = 1.0 / information.sqrt();
        let half_width = Z95 * standard_error;
        scores.push(BradleyTerryScore {
            competitor_id: ids[i].clone(),
            strength,
            confidence_low: strength - half_width,
            confidence_high: strength + half_width,
        });
    }

    // 8. Rank strongest first; ties by ascending ID (total, deterministic).
    scores.sort_by(|lhs, rhs| match rhs.strength.partial_cmp(&lhs.strength) {
        Some(std::cmp::Ordering::Equal) | None => lhs.competitor_id.cmp(&rhs.competitor_id),
        Some(order) => order,
    });

    // Self-report: one bt_update event + one competitor_count gauge per call.
    // Off-path cost is a single AtomicBool::load + branch (~1 ns).
    let competitor_count = scores.len();
    {
        // Both metrics describe this fit at the caller-supplied instant.
        let ts = now_epoch_secs;
        let mut bt_tags = std::collections::HashMap::new();
        bt_tags.insert("competitor_count".to_string(), competitor_count.to_string());
        report!(StatSample::metric(
            "neuronkit.tournament.bt_update".to_string(),
            1.0,
            bt_tags,
            ts,
        ));
        report!(StatSample::metric(
            "neuronkit.tournament.competitor_count".to_string(),
            competitor_count as f64,
            std::collections::HashMap::new(),
            ts,
        ));
    }

    Ok(scores)
}
