// codechi:test zut
use super::*;

#[test]
fn noun_wire_strings_round_trip() {
    let cases = [
        (Noun::Drawer, "drawer"),
        (Noun::Tunnel, "tunnel"),
        (Noun::KgFact, "kgFact"),
        (Noun::Vector, "vector"),
        (Noun::DiaryEntry, "diaryEntry"),
        (Noun::Proposal, "proposal"),
        (Noun::Association, "association"),
        (Noun::LearnedReference, "learnedReference"),
    ];
    assert_eq!(cases.map(|(noun, _)| noun), Noun::ALL);
    for (noun, lit) in cases {
        let json = serde_json::to_string(&noun).expect("serialize");
        assert_eq!(json, format!("\"{}\"", lit));
        assert_eq!(serde_json::from_str::<Noun>(&json).expect("deserialize"), noun);
    }
}
