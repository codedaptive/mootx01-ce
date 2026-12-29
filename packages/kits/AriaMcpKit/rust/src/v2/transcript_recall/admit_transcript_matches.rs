use std::{cell::RefCell, collections::{BTreeSet, HashMap}};

use cognition_kit::{PreciseMatch, TranscriptRecallOutput};
use genius_locus_kit::EstateCoordinator;
use locus_kit::{adjectives::AdjectiveSensitivity, filter::Filter, id_binding::texts_id_spellings};
use uuid::Uuid;

use crate::estate_registry::OpenEstate;
use crate::v2::knowledge_journal::drawer_in_any_spelling;
use crate::v2::read_under_grant_audit::{admit_ranked_matches, ReadUnderGrantCandidate};
use crate::v2::write_read_under_grant::write_read_under_grant;

/// Under the live grant `grant`, a transcript match whose drawer is
/// restricted or secret is served only after its read-under-grant row is
/// written through the coordinator the call already holds. A match whose
/// row cannot be written is left out, and the recipe reruns under `filter`
/// without it (`admit_ranked_matches`). A match whose drawer cannot be read
/// counts as a failed audit, so it is never served unaudited; a match with no
/// drawer is served. A rerun whose recipe fails or whose strict rerank is
/// unavailable ends the reruns. `output` ends with the served matches and the
/// strict evidence of the run that produced them.
pub(super) fn admit_transcript_matches(
    coordinator: &mut EstateCoordinator,
    estate: &OpenEstate,
    query: &str,
    filter: &Filter,
    now_millis: i64,
    grant: Uuid,
    output: &mut TranscriptRecallOutput,
) {
    let coordinator = RefCell::new(coordinator);
    let unreadable = RefCell::new(BTreeSet::new());
    let initial = std::mem::take(&mut output.matches);
    let strict = &mut output.strict;
    let served = admit_ranked_matches(
        initial,
        Uuid::from_bytes(estate.handle.estate_uuid),
        Some(grant),
        |row: &PreciseMatch| {
            let coordinator = coordinator.borrow();
            let drawer = coordinator.estate_for(&estate.handle).map_err(drop)
                .and_then(|store| drawer_in_any_spelling(store, &row.id).map_err(drop));
            let Ok(drawer) = drawer else {
                unreadable.borrow_mut().insert(row.id.clone());
                return Some(ReadUnderGrantCandidate { id: row.id.clone(), sensitivity: AdjectiveSensitivity::Secret });
            };
            drawer.as_ref().map(ReadUnderGrantCandidate::from)
        },
        |candidate| {
            if unreadable.borrow().contains(&candidate.id) {
                return Err(());
            }
            write_read_under_grant(&mut coordinator.borrow_mut(), &estate.handle, candidate, now_millis)
        },
        |excluded| {
            let excluded: Vec<&String> = excluded.iter().collect();
            let filter = Filter::All(vec![
                filter.clone(),
                Filter::Not(Box::new(Filter::IdIn(texts_id_spellings(&excluded)))), // id-binding: stored-row key
            ]);
            let rerun = cognition_kit::run_transcript_recall(
                &coordinator.borrow(), &estate.handle, query, filter, now_millis, &HashMap::new(),
            ).map_err(drop)?;
            if !rerun.strict.available {
                return Err(());
            }
            *strict = rerun.strict;
            Ok(rerun.matches)
        },
    );
    output.matches = served;
}
