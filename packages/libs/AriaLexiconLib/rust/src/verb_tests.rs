// codechi:test zut
use super::*;

#[test]
fn verb_wire_strings_round_trip() {
    let cases = [
        (Verb::Capture, "capture"),
        (Verb::Reanchor, "reanchor"),
        (Verb::Mutate, "mutate"),
        (Verb::Withdraw, "withdraw"),
        (Verb::Expunge, "expunge"),
        (Verb::Recall, "recall"),
        (Verb::Propose, "propose"),
        (Verb::Associate, "associate"),
        (Verb::Learn, "learn"),
    ];
    assert_eq!(cases.map(|(verb, _)| verb), Verb::ALL);
    for (verb, lit) in cases {
        let json = serde_json::to_string(&verb).expect("serialize");
        assert_eq!(json, format!("\"{}\"", lit));
        assert_eq!(serde_json::from_str::<Verb>(&json).expect("deserialize"), verb);
    }
}
