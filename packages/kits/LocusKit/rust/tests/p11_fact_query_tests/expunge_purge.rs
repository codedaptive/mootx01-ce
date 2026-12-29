// codechi:test zit
//! Expunge purges typed values and keeps a refused sibling's payload.

use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::fact_enumeration::FactCanonicalValueStore;
use locus_kit::fact_query::FactQuery;
use locus_kit::fact_query::FactSourceScope;
use locus_kit::fact_query::FactSourceState;

use super::support::*;

#[test]
fn expunge_purges_typed_values_and_keeps_refused_sibling_payload() {
    let seeded = seeded();
    let old_id = &seeded.sources["work-superseded"];
    let current_id = &seeded.sources["work-current"];
    // The current sibling is Elevated, above the caller's Normal unlock: it is
    // skipped and counted, never named (LOCUSKIT_SPEC § B-8c), and keeps its
    // payload.
    let outcome = seeded.store.expunge_gated(old_id, "p11-test", Some("canonical scrub"), NOW + 200,
        true, AdjectiveSensitivity::Normal, false).expect("partial lineage expunge");
    assert_eq!(outcome.skipped_above_unlock, 1);
    assert!(outcome.refused_sibling_ids.is_empty());
    assert!(!outcome.scrubbed_ids.contains(current_id));

    let storage = seeded.store.storage().unwrap();
    let rows = storage.row_store();
    let values = FactCanonicalValueStore::values(rows.as_ref(), &[
        "p11-work-superseded".into(), "p11-work-superseded-role".into(),
        "p11-work-current".into(), "p11-work-current-role".into(),
    ]).expect("canonical values after expunge");
    assert!(!values.contains_key("p11-work-superseded"));
    assert!(!values.contains_key("p11-work-superseded-role"));
    assert!(values.contains_key("p11-work-current"));
    assert!(values.contains_key("p11-work-current-role"));

    let query = make_query(&["works_at", "has_role"], Some("work"),
        &[FactSourceState::Current, FactSourceState::Superseded], & ["asserted"], &["positive"], &["factual"], 10);
    let old_only = FactQuery { scope: FactSourceScope::SourceIDs(vec![old_id.clone()]), ..query.clone() };
    assert!(seeded.estate.query_facts(&old_only, None).unwrap().facts.is_empty());
    let current_only = FactQuery { scope: FactSourceScope::SourceIDs(vec![current_id.clone()]), ..query };
    assert_eq!(seeded.estate.query_facts(&current_only, None).unwrap().facts.len(), 2);
}
