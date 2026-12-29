// codechi:test rit
use std::collections::BTreeMap;

use locus_kit::{adjectives::AdjectiveSensitivity, drawer_store::DrawerStore, fact_query::FactSourceScope};

use super::support::{capture, open, source_query, NOW};

#[test]
fn source_coverage_restricts_roster_before_materializing_unrelated_rows() {
    use persistence_kit::{Column, StoragePredicate as P, TypedValue as V};
    let (kit, handle, store) = open();
    let source = capture(&kit, &handle, "Target source", uuid::Uuid::new_v4(),
        AdjectiveSensitivity::Normal, NOW);
    let storage = DrawerStore::storage(store.as_ref()).unwrap();
    // A malformed unrelated roster identity must never be decoded for this
    // source-scoped request. The old estate-wide roster path fails here.
    storage.row_store().insert("drawers", BTreeMap::from([
        ("id".into(), V::Int(-1)), ("tombstonedAt".into(), V::Null),
    ])).unwrap();
    let mut query = source_query(&source);
    // More than one bind batch; an empty first batch must not end the scan.
    let mut ids: Vec<String> = (0..256).map(|i| format!("!absent-{i:04}")).collect();
    ids.extend([source.clone(), source.clone()]);
    query.scope = FactSourceScope::SourceIDs(ids);
    let coverage = kit.fact_query_coverage(&handle, &query).unwrap();
    assert_eq!(coverage.eligible_sources, 1);
    assert_eq!(coverage.deferred, 1);
    // A caller id matches the row in either spelling, and one source named in
    // both spellings counts once (LOCUSKIT_SPEC § ID binding). In the last row
    // 255 missing ids would put the two spellings in different 256-id batches.
    let upper = source.to_uppercase();
    assert_ne!(upper, source, "the source is stored in this port's lowercase spelling");
    let mut across_batches: Vec<String> = (0..255).map(|i| format!("!missing-{i}")).collect();
    across_batches.extend([source.clone(), upper.clone()]);
    for (row, scope) in [("upper", vec![upper.clone()]), ("both", vec![upper.clone(), source.clone()]),
        ("repeated", vec![source.clone(), upper.clone(), upper]), ("across batches", across_batches)] {
        query.scope = FactSourceScope::SourceIDs(scope);
        let coverage = kit.fact_query_coverage(&handle, &query).unwrap();
        assert_eq!((coverage.eligible_sources, coverage.deferred), (1, 1), "{row}");
    }
    query.scope = FactSourceScope::SourceIDs(vec![]);
    assert_eq!(kit.fact_query_coverage(&handle, &query).unwrap().eligible_sources, 0);
    // Requested tombstones remain excluded.
    storage.row_store().update("drawers", BTreeMap::from([
        ("tombstonedAt".into(), V::Int(NOW)),
    ]), &P::Eq(Column::new("drawers", "id"), V::Text(source.clone()))).unwrap();
    query.scope = FactSourceScope::SourceIDs(vec![source]);
    assert_eq!(kit.fact_query_coverage(&handle, &query).unwrap().eligible_sources, 0);
}
