// codechi:test zit
//! The event-time window selects facts before paging and binds the cursor.

use std::collections::BTreeSet;
use locus_kit::fact_query::FactQuery;
use locus_kit::fact_query::FactSourceState;

use super::support::*;

/// The event-time window (the ARIA `start_date` / `end_date` bounds) selects
/// facts by `filed_at`, inclusive at both ends, before paging: every page of a
/// windowed query holds only facts inside the window, the pages together hold
/// exactly them, and a cursor issued under one window is refused under
/// another.
#[test]
fn the_event_window_selects_facts_before_paging_and_binds_the_cursor() {
    let seeded = seeded();
    let base = make_query(&["birthday_on", "lives_in", "works_at", "has_role"], None,
        &[FactSourceState::Current, FactSourceState::Superseded], &["asserted", "hypothesized"],
        &["positive", "negative", "unknown"], &["factual", "quoted", "hypothetical", "uncertain"], 1000);
    let all = seeded.estate.query_facts(&base, None).unwrap().facts;
    let mut times: Vec<i64> = all.iter().map(|r| r.fact.filed_at).collect();
    times.sort(); times.dedup();
    assert!(times.len() >= 3, "the fixture files facts at three or more instants");
    // A window from the second instant to the second-last, both inclusive.
    let (after, before) = (times[1], times[times.len() - 2]);
    let inside: BTreeSet<String> = all.iter().filter(|r| r.fact.filed_at >= after && r.fact.filed_at <= before)
        .map(|r| r.fact.id.clone()).collect();
    // Two or more facts inside, so a limit-1 page always issues a cursor and the
    // cursor-binding check below always runs.
    assert!(inside.len() >= 2 && inside.len() < all.len());
    let windowed = FactQuery { event_after: Some(after), event_before: Some(before), limit: 1, ..base.clone() };
    let mut paged = BTreeSet::new();
    let mut cursor = None;
    loop {
        let page = seeded.estate.query_facts(&FactQuery { cursor: cursor.clone(), ..windowed.clone() }, None).unwrap();
        assert!(page.facts.len() <= 1);
        for record in &page.facts {
            assert!(record.fact.filed_at >= after && record.fact.filed_at <= before, "{} is outside the window", record.fact.id);
            assert!(paged.insert(record.fact.id.clone()), "{} paged twice", record.fact.id);
        }
        if page.enumeration_complete { break; }
        cursor = page.next_cursor;
    }
    assert_eq!(paged, inside, "the pages hold exactly the facts inside the window");
    // Open sides: only a lower bound, only an upper bound.
    let since = seeded.estate.query_facts(&FactQuery { event_after: Some(times[times.len() - 1]), ..base.clone() }, None).unwrap();
    assert!(since.facts.iter().all(|r| r.fact.filed_at == times[times.len() - 1]) && !since.facts.is_empty());
    let until = seeded.estate.query_facts(&FactQuery { event_before: Some(times[0]), ..base.clone() }, None).unwrap();
    assert!(until.facts.iter().all(|r| r.fact.filed_at == times[0]) && !until.facts.is_empty());
    // A cursor issued under this window does not page a different window.
    let first = seeded.estate.query_facts(&windowed, None).unwrap();
    let next = first.next_cursor.expect("two facts inside a limit-1 window issue a cursor");
    let other = FactQuery { event_after: Some(after - 1), cursor: Some(next), ..windowed.clone() };
    assert!(seeded.estate.query_facts(&other, None).is_err(), "the cursor binds the window");
}
