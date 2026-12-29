// codechi:test zit
use std::collections::{HashMap, HashSet};
use crate::note_ir::NoteIR;
use crate::resident::inbound_lineage_ids::inbound_lineage_ids;
use uuid::Uuid;

fn uuid(s: &str) -> Uuid { Uuid::parse_str(s).unwrap() }
fn note() -> NoteIR {
    NoteIR::new("Area/Note", vec![], HashMap::new(), vec![], vec![], "", None, None)
}
fn fnv() -> Uuid { uuid("6536d7da-3d05-4dc5-624e-0bc079568151") }

#[test]
fn no_id_has_only_stable_source_lineage() {
    assert_eq!(inbound_lineage_ids(&note()), HashSet::from([fnv()]));
}

#[test]
fn explicit_moot_id_adds_second_lineage() {
    let mut input = note();
    input.moot_id = Some(uuid("11111111-1111-1111-1111-111111111111"));
    assert_eq!(inbound_lineage_ids(&input), HashSet::from([fnv(), uuid("11111111-1111-1111-1111-111111111111")]));
}

#[test]
fn frontmatter_id_adds_second_lineage() {
    let mut input = note();
    input.frontmatter.insert("moot_id".into(), "22222222-2222-2222-2222-222222222222".into());
    assert_eq!(inbound_lineage_ids(&input), HashSet::from([fnv(), uuid("22222222-2222-2222-2222-222222222222")]));
}

#[test]
fn empty_frontmatter_id_is_ignored() {
    let mut input = note();
    input.frontmatter.insert("moot_id".into(), "".into());
    assert_eq!(inbound_lineage_ids(&input), HashSet::from([fnv()]));
}

#[test]
fn invalid_frontmatter_id_is_ignored() {
    let mut input = note();
    input.frontmatter.insert("moot_id".into(), "not-a-uuid".into());
    assert_eq!(inbound_lineage_ids(&input), HashSet::from([fnv()]));
}

#[test]
fn simple_frontmatter_moot_id_adds_no_lineage() {
    let mut input = note();
    input.frontmatter.insert("moot_id".into(), "abcdef123456789abcdef123456789ab".into());
    assert_eq!(inbound_lineage_ids(&input), HashSet::from([fnv()]));
}

#[test]
fn braced_frontmatter_moot_id_adds_no_lineage() {
    let mut input = note();
    input.frontmatter.insert("moot_id".into(), "{abcdef12-3456-789a-bcde-f123456789ab}".into());
    assert_eq!(inbound_lineage_ids(&input), HashSet::from([fnv()]));
}

#[test]
fn urn_frontmatter_moot_id_adds_no_lineage() {
    let mut input = note();
    input.frontmatter.insert("moot_id".into(), "urn:uuid:abcdef12-3456-789a-bcde-f123456789ab".into());
    assert_eq!(inbound_lineage_ids(&input), HashSet::from([fnv()]));
}

#[test]
fn lowercase_hyphenated_frontmatter_moot_id_adds_lineage() {
    let mut input = note();
    input.frontmatter.insert("moot_id".into(), "abcdef12-3456-789a-bcde-f123456789ab".into());
    assert_eq!(inbound_lineage_ids(&input), HashSet::from([fnv(), uuid("abcdef12-3456-789a-bcde-f123456789ab")]));
}

#[test]
fn uppercase_hyphenated_frontmatter_moot_id_adds_lineage() {
    let mut input = note();
    input.frontmatter.insert("moot_id".into(), "ABCDEF12-3456-789A-BCDE-F123456789AB".into());
    assert_eq!(inbound_lineage_ids(&input), HashSet::from([fnv(), uuid("abcdef12-3456-789a-bcde-f123456789ab")]));
}

#[test]
fn explicit_moot_id_wins_over_different_frontmatter_id() {
    let mut input = note();
    input.moot_id = Some(uuid("11111111-1111-1111-1111-111111111111"));
    input.frontmatter.insert("moot_id".into(), "22222222-2222-2222-2222-222222222222".into());
    assert_eq!(inbound_lineage_ids(&input), HashSet::from([fnv(), uuid("11111111-1111-1111-1111-111111111111")]));
}

#[test]
fn inbound_lineage_vectors() {
    let vectors: serde_json::Value = serde_json::from_str(include_str!("../../../Tests/VaultKitTests/Fixtures/resident/inbound_lineage.json")).unwrap();
    for case in vectors["cases"].as_array().unwrap() {
        let mut input = note();
        input.frontmatter.insert("moot_id".into(), case["mootID"].as_str().unwrap().into());
        let expected = if case["accepted"].as_bool().unwrap() {
            HashSet::from([fnv(), uuid("12345678-1234-1234-1234-123456789abc")])
        } else {
            HashSet::from([fnv()])
        };
        assert_eq!(inbound_lineage_ids(&input), expected, "{}", case["name"]);
    }
}
