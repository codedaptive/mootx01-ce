//! `EstateCoordinator::union_best_mmr_bodies`: Step 9.5: the MMR body view of the candidate slots,
//! parallel to `ids`.

use super::*;

impl EstateCoordinator {
    /// Step 9.5: the MMR body view of the candidate slots, parallel to
    /// `ids`. Returns `(content_key, shingles, budget_truncated)`.
    ///
    /// `view` is the MMR working view: the bodies of the frame-admissible pool
    /// (`drawer_index` keys), read late at `Full` for a `Full` recall only and
    /// empty at every other level or when that read failed (step 9.5).
    /// Selection by level:
    /// - `Full`: the content key is the body (possibly empty) for an admissible
    ///   candidate and the id otherwise; the
    ///   bodies are shingled ONCE, under the step 9.5 budget
    ///   (`recall::union_best_mmr_shingles`: every body over the same prefix,
    ///   `UNION_BEST_MMR_BODY_CAP_SCALARS` or the even share of
    ///   `UNION_BEST_MMR_SHINGLE_BUDGET_SCALARS`, whichever is shorter), into
    ///   character-3-gram sets (SubstrateML `shingle_similarity::shingles`,
    ///   conformance-gated)
    ///   reused across both MMR phases. `budget_truncated` reports that the
    ///   aggregate budget shortened the prefix below the cap, which the caller
    ///   records as the `unionBest.mmrBudget` stage.
    /// - `Structured` / `BitmapOnly` (an empty view): the key is the id and no
    ///   set is built, so every pair falls back to the sourceMask proxy.
    pub(super) fn union_best_mmr_bodies<'a>(
        ids: &[&'a str],
        view: &'a HashMap<String, String>,
    ) -> (Vec<&'a str>, Vec<Option<BTreeSet<String>>>, bool) {
        let mut keys: Vec<&'a str> = Vec::with_capacity(ids.len());
        let mut bodies: Vec<Option<&'a str>> = Vec::with_capacity(ids.len());
        for &id in ids {
            let body: Option<&'a str> = view.get(id).map(String::as_str);
            keys.push(body.unwrap_or(id));
            bodies.push(body);
        }
        let (sets, truncated) = crate::recall::union_best_mmr_shingles(&bodies);
        (keys, sets, truncated)
    }
}
