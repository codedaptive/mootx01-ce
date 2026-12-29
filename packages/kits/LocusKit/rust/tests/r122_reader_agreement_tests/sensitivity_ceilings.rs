// codechi:test zit
//! LOCUSKIT_SPEC § B-8c: recall's sensitivity ceilings, default and explicit, read an undeclared raw as Secret.

use std::collections::BTreeMap;
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::filter::Filter;

use super::support::*;

// --- Recall's sensitivity ceilings ------------------------------------------

fn all_raws() -> Vec<i64> {
    RAW_RANGE.collect()
}

/// One drawer per sensitivity raw 0..=63, state 0 and trust 0. The state and
/// trust defaults then admit every row, so the sensitivity filter decides.
fn seed_sensitivity_raws(f: &Fixture) -> BTreeMap<String, i64> {
    let mut seeded = BTreeMap::new();
    for raw in RAW_RANGE {
        let id = capture(f, &format!("r122 sensitivity raw {raw}"), NOW + raw);
        write_adjective_bitmap(f, &id, raw << 6);
        assert_eq!(stored_adjective_bitmap(f, &id), raw << 6, "fixture stores sensitivity raw {raw}");
        seeded.insert(id, raw);
    }
    seeded
}

/// An empty caller chain takes recall's defaults, which include
/// `SensitivityAtMost(Elevated)`. Declared raws 0 and 16 pass. An undeclared raw
/// reads as Secret and is withheld, including the undeclared raws below 16.
#[test]
fn v2_default_recall_returns_only_declared_sensitivity_raws_up_to_elevated() {
    let f = fixture();
    let seeded = seed_sensitivity_raws(&f);
    let admitted = recalled_raws(&f, vec![], &seeded);
    if let Some(mismatch) = admitted_mismatch("default recall", &admitted, &[0, 16]) {
        panic!("{mismatch}");
    }
}

/// Each explicit ceiling admits the ruling's set. An explicit sensitivity filter
/// suppresses recall's Elevated default. At the Secret ceiling every raw is
/// admitted, because every undeclared raw reads as Secret, which is at the ceiling.
#[test]
fn v2_sensitivity_at_most_admits_the_ruling_set_for_each_tier() {
    let f = fixture();
    let seeded = seed_sensitivity_raws(&f);
    let cases: [(&str, AdjectiveSensitivity, Vec<i64>); 4] = [
        ("atMost(normal)", AdjectiveSensitivity::Normal, vec![0]),
        ("atMost(elevated)", AdjectiveSensitivity::Elevated, vec![0, 16]),
        ("atMost(restricted)", AdjectiveSensitivity::Restricted, vec![0, 16, 32]),
        ("atMost(secret)", AdjectiveSensitivity::Secret, all_raws()),
    ];
    let mismatches: Vec<String> = cases
        .iter()
        .filter_map(|(label, ceiling, expected)| {
            let admitted = recalled_raws(&f, vec![Filter::SensitivityAtMost(*ceiling)], &seeded);
            admitted_mismatch(label, &admitted, expected)
        })
        .collect();
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}
