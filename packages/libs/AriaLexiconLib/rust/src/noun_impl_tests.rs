// codechi:test zit
use super::*;

#[test]
fn drawer_is_primary() {
    assert_eq!(Noun::PRIMARY, Noun::Drawer);
    assert_eq!(Noun::Drawer.role(), NounRole::Primary);
    let primaries: Vec<Noun> =
        Noun::ALL.iter().copied().filter(|n| n.role() == NounRole::Primary).collect();
    assert_eq!(primaries, vec![Noun::Drawer]);
}

#[test]
fn non_drawer_shapes_have_roles() {
    assert_eq!(Noun::KgFact.role(), NounRole::Rung);
    assert_eq!(Noun::Vector.role(), NounRole::Rung);
    assert_eq!(Noun::Tunnel.role(), NounRole::Structure);
    assert_eq!(Noun::DiaryEntry.role(), NounRole::Structure);
    assert_eq!(Noun::Association.role(), NounRole::Structure);
    assert_eq!(Noun::Proposal.role(), NounRole::Product);
    assert_eq!(Noun::LearnedReference.role(), NounRole::Product);
}

#[test]
fn serde_noun_wire_strings_match_as_str() {
    // serde encoding and as_str() must agree on every wire string.
    for noun in Noun::ALL {
        let json = serde_json::to_string(&noun).expect("serialize");
        let expected = format!("\"{}\"", noun.as_str());
        assert_eq!(json, expected, "Noun::{:?} serde mismatch", noun);
    }
}

// A mismatch here mis-labels nouns in the JSON lexicon payload that
// moot-mgr builds.
#[test]
fn noun_as_str_wire_conformance() {
    assert_eq!(Noun::Drawer.as_str(),           "drawer");
    assert_eq!(Noun::Tunnel.as_str(),           "tunnel");
    assert_eq!(Noun::KgFact.as_str(),           "kgFact");
    assert_eq!(Noun::Vector.as_str(),           "vector");
    assert_eq!(Noun::DiaryEntry.as_str(),       "diaryEntry");
    assert_eq!(Noun::Proposal.as_str(),         "proposal");
    assert_eq!(Noun::Association.as_str(),      "association");
    assert_eq!(Noun::LearnedReference.as_str(), "learnedReference");
    assert_eq!(Noun::ALL.len(), 8);
    let all_strs: Vec<&str> = Noun::ALL.iter().map(|n| n.as_str()).collect();
    let expected = ["drawer", "tunnel", "kgFact", "vector",
                    "diaryEntry", "proposal", "association", "learnedReference"];
    assert_eq!(all_strs, expected);
}
