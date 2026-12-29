use std::collections::BTreeSet;

use uuid::Uuid;

use super::{admit_with_rerun, ReadUnderGrantCandidate};

/// `admit_with_rerun` over the matches of a ranked read. `candidate` names a
/// match's drawer (its stored id and its own sensitivity), or `None` when the
/// match has no drawer, which is served unaudited. `rerun` runs the read again
/// without every failed id so far. Returns the matches of the last result
/// `rerun` returned (or `initial`), in the read's order, without any
/// restricted or secret match that did not pass; each diagnostic line goes to
/// stderr.
pub fn admit_ranked_matches<M>(
    initial: Vec<M>,
    estate: Uuid,
    grant: Option<Uuid>,
    mut candidate: impl FnMut(&M) -> Option<ReadUnderGrantCandidate>,
    audit: impl FnMut(&ReadUnderGrantCandidate) -> Result<(), ()>,
    mut rerun: impl FnMut(&BTreeSet<String>) -> Result<Vec<M>, ()>,
) -> Vec<M> {
    let mut current: Vec<(M, Option<ReadUnderGrantCandidate>)> =
        initial.into_iter().map(|item| { let named = candidate(&item); (item, named) }).collect();
    let first = current.iter().filter_map(|(_, named)| named.clone()).collect();
    let admission = admit_with_rerun(first, estate, grant, audit, |excluded| {
        current = rerun(excluded)?.into_iter().map(|item| { let named = candidate(&item); (item, named) }).collect();
        Ok::<_, ()>(current.iter().filter_map(|(_, named)| named.clone()).collect())
    });
    for line in &admission.lines {
        eprintln!("{line}");
    }
    let admitted: BTreeSet<&str> = admission.admitted.iter().map(|named| named.id.as_str()).collect();
    current.into_iter()
        .filter(|(_, named)| named.as_ref().is_none_or(|named| admitted.contains(named.id.as_str())))
        .map(|(item, _)| item)
        .collect()
}
