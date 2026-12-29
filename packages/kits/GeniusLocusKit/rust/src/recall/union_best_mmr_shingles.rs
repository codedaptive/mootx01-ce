// UnionBest step 9.5: the MMR shingle view under the budget.

use crate::recall::{UNION_BEST_MMR_BODY_CAP_SCALARS, UNION_BEST_MMR_SHINGLE_BUDGET_SCALARS};

/// The shingle sets of the MMR body view under the budget. `bodies[i]` is the
/// body of slot i (`None` when the slot has none: a body-free tier or a
/// candidate outside the frame-admissible pool). Every non-empty body is
/// shingled over the same prefix, `min(UNION_BEST_MMR_BODY_CAP_SCALARS,
/// UNION_BEST_MMR_SHINGLE_BUDGET_SCALARS / non-empty bodies)` scalars.
/// Returns one set per slot (`None` where the slot has no body or an empty
/// body) and whether the aggregate budget shortened the prefix below the cap
/// for at least one body longer than the prefix (the cap alone shortening a
/// body is the measure, not a truncation).
pub fn union_best_mmr_shingles(
    bodies: &[Option<&str>],
) -> (Vec<Option<std::collections::BTreeSet<String>>>, bool) {
    let non_empty = bodies.iter().filter(|b| b.is_some_and(|b| !b.is_empty())).count();
    let prefix = if non_empty == 0 {
        UNION_BEST_MMR_BODY_CAP_SCALARS
    } else {
        UNION_BEST_MMR_BODY_CAP_SCALARS.min(UNION_BEST_MMR_SHINGLE_BUDGET_SCALARS / non_empty)
    };
    let mut sets: Vec<Option<std::collections::BTreeSet<String>>> = vec![None; bodies.len()];
    let mut truncated = false;
    for (i, body) in bodies.iter().enumerate() {
        let Some(body) = body else { continue };
        if body.is_empty() {
            continue;
        }
        // `nth(prefix)` walks at most prefix + 1 scalars, so a long body is
        // never scanned whole.
        let longer_than_prefix = body.chars().nth(prefix).is_some();
        if longer_than_prefix && prefix < UNION_BEST_MMR_BODY_CAP_SCALARS {
            truncated = true;
        }
        let capped: String = if longer_than_prefix {
            body.chars().take(prefix).collect()
        } else {
            (*body).to_string()
        };
        sets[i] = Some(substrate_ml::shingle_similarity::shingles(&capped));
    }
    (sets, truncated)
}
