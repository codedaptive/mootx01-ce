use std::{cell::RefCell, collections::{BTreeSet, HashMap}};

use genius_locus_kit::EstateCoordinator;
use locus_kit::{
    drawer::Drawer,
    fact_query::{FactQuery, FactQueryPage, FactSourceScope},
    id_binding::id_key,
};

use super::V2KnowledgeJournalAdmission;
use crate::v2::read_under_grant_audit::{admit_ranked_matches, ReadUnderGrantCandidate};
use crate::v2::write_read_under_grant::write_read_under_grant;

/// Under a live grant, a fact whose source drawer is restricted or secret is
/// served only after that drawer's read-under-grant row is written. A fact
/// whose source fails its audit is left out, and `query` reruns scoped to
/// `sources` minus every failed source, so the page refills
/// (`admit_ranked_matches`: at most three reruns, no drawer audited twice).
/// `sources` are the drawers `query` was scoped to; a fact whose source is not
/// among them (a sourceless fact) is served unaudited. A rerun that fails ends
/// the reruns. The returned page is the last one the query produced, with its
/// cursor, completeness, coverage and revision, and only its admitted facts.
/// With no live grant, `page` is returned unchanged and nothing is audited.
pub(super) fn admit_canonical_facts(
    coordinator: &mut EstateCoordinator,
    a: &V2KnowledgeJournalAdmission,
    sources: Vec<Drawer>,
    query: &FactQuery,
    page: FactQueryPage,
) -> FactQueryPage {
    if a.live_grant_id.is_none() {
        return page;
    }
    let sources: HashMap<String, Drawer> = sources.into_iter().map(|drawer| (id_key(&drawer.id), drawer)).collect();
    let coordinator = RefCell::new(coordinator);
    let mut last = page;
    let initial = std::mem::take(&mut last.facts);
    let served = admit_ranked_matches(
        initial,
        a.estate_id,
        a.live_grant_id,
        |record| sources.get(&id_key(&record.fact.source_drawer_id)).map(ReadUnderGrantCandidate::from),
        |candidate| write_read_under_grant(&mut coordinator.borrow_mut(), &a.estate_handle, candidate, a.now_millis),
        |excluded: &BTreeSet<String>| {
            let excluded: BTreeSet<String> = excluded.iter().map(|id| id_key(id)).collect();
            let mut source_ids: Vec<String> =
                sources.iter().filter(|(key, _)| !excluded.contains(*key)).map(|(_, d)| d.id.clone()).collect();
            source_ids.sort();
            let mut rerun = query.clone();
            rerun.scope = FactSourceScope::SourceIDs(source_ids);
            let mut page = coordinator.borrow().query_facts(&a.estate_handle, &rerun, None).map_err(drop)?;
            let facts = std::mem::take(&mut page.facts);
            last = page;
            Ok(facts)
        },
    );
    last.facts = served;
    last
}
