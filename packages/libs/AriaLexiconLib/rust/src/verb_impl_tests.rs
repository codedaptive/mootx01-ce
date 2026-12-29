// codechi:test zit
use super::*;

#[test]
fn verb_count_is_nine() {
    assert_eq!(Verb::ALL.len(), 9);
}

#[test]
fn verb_flows_partition() {
    let caller: Vec<Verb> =
        Verb::ALL.iter().copied().filter(|v| v.flow() == Flow::CallerDriven).collect();
    let substrate: Vec<Verb> =
        Verb::ALL.iter().copied().filter(|v| v.flow() == Flow::SubstrateDriven).collect();
    let grounding: Vec<Verb> =
        Verb::ALL.iter().copied().filter(|v| v.flow() == Flow::GroundingDriven).collect();
    assert_eq!(caller, vec![Verb::Capture, Verb::Reanchor, Verb::Mutate,
                            Verb::Withdraw, Verb::Expunge, Verb::Recall]);
    assert_eq!(substrate, vec![Verb::Propose, Verb::Associate]);
    assert_eq!(grounding, vec![Verb::Learn]);
    assert_eq!(caller.len() + substrate.len() + grounding.len(), 9);
}

#[test]
fn serde_verb_wire_strings_match_as_str() {
    for verb in Verb::ALL {
        let json = serde_json::to_string(&verb).expect("serialize");
        let expected = format!("\"{}\"", verb.as_str());
        assert_eq!(json, expected, "Verb::{:?} serde mismatch", verb);
    }
}

// A mismatch here mis-labels verbs in the JSON lexicon payload that moot-mgr builds.
#[test]
fn verb_as_str_wire_conformance() {
    assert_eq!(Verb::Capture.as_str(),   "capture");
    assert_eq!(Verb::Reanchor.as_str(),  "reanchor");
    assert_eq!(Verb::Mutate.as_str(),    "mutate");
    assert_eq!(Verb::Withdraw.as_str(),  "withdraw");
    assert_eq!(Verb::Expunge.as_str(),   "expunge");
    assert_eq!(Verb::Recall.as_str(),    "recall");
    assert_eq!(Verb::Propose.as_str(),   "propose");
    assert_eq!(Verb::Associate.as_str(), "associate");
    assert_eq!(Verb::Learn.as_str(),     "learn");
    assert_eq!(Verb::ALL.len(), 9);
    let all_strs: Vec<&str> = Verb::ALL.iter().map(|v| v.as_str()).collect();
    let expected = ["capture", "reanchor", "mutate", "withdraw", "expunge",
                    "recall", "propose", "associate", "learn"];
    assert_eq!(all_strs, expected);
}
