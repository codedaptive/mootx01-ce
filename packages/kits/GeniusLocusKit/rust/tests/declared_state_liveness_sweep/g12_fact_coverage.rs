// codechi:test rit
// MARK: - G12: fact query coverage

use std::collections::BTreeSet;

use fact_extraction_kit::FactShapeCatalog;
use locus_kit::fact_query::{FactQuery, FactSourceScope, FactSourceState};

use super::support::{
    assert_live_set, cluster_a, provisioned, raws, seed, set_drawer_bitmaps, SUPERSEDED,
};

fn coverage_query(source_state: FactSourceState, source_id: &str) -> FactQuery {
    FactQuery {
        text_query: None,
        max_fact_sensitivity: None,
        exportable_facts_only: false,
        object: None,
        predicate: None,
        template_mask: None,
        review_state: None,
        event_after: None,
        event_before: None,
        catalog_id: FactShapeCatalog::CATALOG_ID.into(),
        shape_id: Some("birthday".into()),
        predicate_ids: vec!["birthday_on".into()],
        subject: None,
        scope: FactSourceScope::SourceIDs(vec![source_id.to_string()]),
        source_states: [source_state].into_iter().collect(),
        assertion_kinds: ["asserted".into()].into_iter().collect(),
        polarities: ["positive".into()].into_iter().collect(),
        modalities: ["factual".into()].into_iter().collect(),
        limit: 10,
        cursor: None,
    }
}

/// The raws one coverage axis admits. One source is restamped and queried for
/// every raw; source-scoped coverage reads its stored state on each call.
fn g12_admitted(state: FactSourceState) -> BTreeSet<i64> {
    let (coord, handle, storage) = provisioned("g12-coverage");
    let id = seed(&coord, &handle, &storage, "coverage source", 0, 0);
    let mut admitted = BTreeSet::new();
    for r in raws() {
        set_drawer_bitmaps(&storage, &id, r, 0);
        let coverage = coord
            .fact_query_coverage(&handle, &coverage_query(state, &id))
            .unwrap_or_else(|error| panic!("raw {r}: coverage failed: {error:?}"));
        if coverage.eligible_sources == 1 {
            admitted.insert(r);
        }
    }
    admitted
}

/// G12 Current axis: a source of raw r is counted as Current iff r is Cluster A.
/// Other raws are not counted here (16 is counted on the Superseded axis).
#[test]
fn g12_fact_coverage_current_admits_exactly_cluster_a() {
    assert_live_set("G12 fact coverage Current", &g12_admitted(FactSourceState::Current), &cluster_a());
}

/// G12 Superseded axis: a source of raw r is counted as Superseded iff r is 16.
/// Every raw outside A and 16 is skipped on both axes.
#[test]
fn g12_fact_coverage_superseded_admits_exactly_16() {
    assert_live_set(
        "G12 fact coverage Superseded",
        &g12_admitted(FactSourceState::Superseded),
        &BTreeSet::from([SUPERSEDED]),
    );
}
