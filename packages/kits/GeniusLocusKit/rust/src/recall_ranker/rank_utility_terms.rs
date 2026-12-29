// rank_utility_terms: per row, one rank-utility term per participating lane.

use std::collections::HashMap;

use super::{RankUtilityTerm, RecallRows, LANE_RANK_KEYS};

/// Per row, in `LANE_RANK_KEYS` order, one term per participating lane
/// (`w_<lane>` > 0): the rank utility `(N − rank + 0.5) / N` when the lane
/// ranked the row; at `missing` ≥ 1 the worst utility `0.5 / N` when it did
/// not, else no term. A row left with no term carries one term at the worst
/// utility, so it scores the floor every ranked row clears and the formulas
/// stay finite.
pub fn rank_utility_terms(rows: &RecallRows, parameters: &HashMap<String, f32>) -> Vec<Vec<RankUtilityTerm>> {
    let n = rows.count();
    let worst = 0.5 / n as f64;
    let missing_is_worst = parameters.get("missing").copied().unwrap_or(0.0) >= 1.0;
    let mut terms: Vec<Vec<RankUtilityTerm>> = vec![Vec::new(); n];
    for lane in LANE_RANK_KEYS {
        let w = parameters.get(&format!("w_{lane}")).copied().unwrap_or(0.0) as f64;
        if w <= 0.0 { continue; }
        let ranks = rows.lane_rank.get(lane);
        for (i, row_terms) in terms.iter_mut().enumerate() {
            let rank = ranks.map_or(0, |r| r[i]);
            if rank > 0 {
                // A lane rank is the row's position in that lane's own list,
                // which can be deeper than the pool (the lexical list runs to
                // depth 1000). A rank past the pool size clamps to the worst
                // utility, never a negative one (logAgreement goes NaN).
                let bounded = rank.min(n);
                row_terms.push(RankUtilityTerm { weight: w, utility: (n as f64 - bounded as f64 + 0.5) / n as f64 });
            } else if missing_is_worst {
                row_terms.push(RankUtilityTerm { weight: w, utility: worst });
            }
        }
    }
    for row_terms in terms.iter_mut().filter(|t| t.is_empty()) {
        row_terms.push(RankUtilityTerm { weight: 1.0, utility: worst });
    }
    terms
}
