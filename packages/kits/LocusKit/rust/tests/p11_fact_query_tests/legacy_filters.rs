// codechi:test zit
//! Legacy filters precede the canonical page and bind the cursor.

use locus_kit::fact_query::FactQuery;
use locus_kit::fact_query::FactSourceState;

use super::support::*;

#[test]
fn legacy_filters_precede_canonical_page_and_bind_the_cursor() {
    let seeded = seeded();
    let base = make_query(&["birthday_on"], Some("birthday"), &[FactSourceState::Current],
        &["asserted"], &["positive"], &["factual", "quoted"], 16);
    let all = seeded.estate.query_facts(&base, None).unwrap();
    assert!(all.facts.len() > 1);
    let target = all.facts.last().unwrap();
    let filtered = FactQuery { limit: 1, text_query: Some("BIRTHDAY_ON".into()),
        object: Some(target.fact.object.clone()), predicate: Some("birthday_on".into()), ..base.clone() };
    let page = seeded.estate.query_facts(&filtered, None).unwrap();
    assert_eq!(page.facts.iter().map(|f| &f.fact.id).collect::<Vec<_>>(), vec![&target.fact.id]);
    assert!(page.enumeration_complete);
    let first = seeded.estate.query_facts(&FactQuery { limit: 1, ..base.clone() }, None).unwrap();
    let changed = FactQuery { limit: 1, cursor: Some(first.next_cursor.unwrap()),
        text_query: Some("birthday_on".into()), ..base };
    assert!(seeded.estate.query_facts(&changed, None).is_err());
}
