// codechi:test zit
//! Boolean truth tables for NOT, AND and OR across the bitmap, content and structural tiers.
use std::collections::{BTreeMap, HashSet};
use locus_kit::bitmap_evaluator::BitmapEvaluator;
use locus_kit::drawer::Drawer;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::filter::{Filter, RecallFrame};

fn row(id: &str, content: &str, confirmed: bool, parent: &str) -> Drawer {
    let mut drawer = Drawer::new(id, content, parent, "p01-tests", 1_700_000_000, "test");
    drawer.provenance = if confirmed { 1 << 18 } else { 0 };
    drawer
}

#[test]
fn cross_tier_truth_tables() {
    let store = InMemoryDrawerStore::new(1_700_000_000, None).unwrap();
    let rows = vec![
        row("u-alpha", "alpha", false, "engineering"),
        row("u-blocked", "blocked", false, "engineering"),
        row("c-alpha", "alpha", true, "engineering"),
        row("c-blocked", "blocked", true, "engineering"),
        row("private", "alpha", false, "private"),
    ];
    let names: BTreeMap<String, (String, String)> = [
        ("engineering".into(), ("Engineering".into(), "notes".into())),
        ("private".into(), ("Private".into(), "notes".into())),
    ].into_iter().collect();
    let not = |filter| Filter::Not(Box::new(filter));
    let content = |text: &str| Filter::ContentMatches(text.into());
    let cases: Vec<(&str, Filter, &[&str])> = vec![
        ("bitmap NOT", not(Filter::Unconfirmed), &["c-alpha", "c-blocked"]),
        ("content NOT", not(content("blocked")), &["u-alpha", "c-alpha", "private"]),
        ("structural NOT", not(Filter::InWing("Engineering".into())), &["private"]),
        ("mixed AND", Filter::All(vec![Filter::Unconfirmed, Filter::InWing("Engineering".into()), not(content("blocked"))]), &["u-alpha"]),
        ("mixed OR", Filter::Any(vec![Filter::Unconfirmed, content("alpha")]), &["u-alpha", "u-blocked", "c-alpha", "private"]),
        ("NOT mixed AND", not(Filter::All(vec![Filter::Unconfirmed, content("blocked")])), &["u-alpha", "c-alpha", "c-blocked", "private"]),
        ("NOT mixed OR", not(Filter::Any(vec![Filter::Unconfirmed, content("alpha")])), &["c-blocked"]),
        ("double content NOT", not(not(content("blocked"))), &["u-blocked", "c-blocked"]),
    ];
    for (name, filter, expected) in cases {
        let result = BitmapEvaluator::evaluate(
            &RecallFrame::new(vec![filter]), &rows, &store, &names).unwrap();
        let actual: HashSet<String> = result.into_iter().map(|drawer| drawer.id).collect();
        let expected: HashSet<String> = expected.iter().map(|id| (*id).to_string()).collect();
        assert_eq!(actual, expected, "{name} must preserve the complete expression across tiers");
    }
}
