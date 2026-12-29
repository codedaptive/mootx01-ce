// codechi:test zit
// RerankDirective: the factories, the strict-transcript requirement, and the shared-key round trip.
use corpus_kit::encoder::{RerankAction, RerankDirective};

/// CROSSENCODER_INTERFACE:162,174; Swift RerankDirectiveTests.roundTrip.
#[test]
fn round_trip() {
    use corpus_kit::encoder::rerank_directive::RerankRequirement;
    let bypass = r#"{"action":"bypass","profile_id":"ms-marco-minilm-l6-cross-v1"}"#;
    let decoded: RerankDirective = serde_json::from_str(bypass).unwrap();
    assert_eq!(decoded, RerankDirective::bypass(None));
    assert_eq!(decoded.requirement, RerankRequirement::BestEffort);
    let strict = RerankDirective::strict_transcript(None);
    let json = serde_json::to_value(&strict).unwrap();
    assert_eq!(json["requirement"], "strict_transcript");
    assert_eq!(serde_json::from_value::<RerankDirective>(json).unwrap(), strict);
}

#[test]
fn directive_factories_name_the_qualified_profile() {
    assert_eq!(
        RerankDirective::apply(None),
        RerankDirective {
            action: RerankAction::Apply,
            profile_id: "ms-marco-minilm-l6-cross-v1".into(),
            reason: None,
            requirement: Default::default(),
        }
    );
    assert_eq!(RerankDirective::bypass(Some("lab")).reason.as_deref(), Some("lab"));
}

#[test]
fn strict_transcript_directive_is_explicit_and_round_trips() {
    let directive = RerankDirective::strict_transcript(Some("transcript"));
    assert!(directive.is_strict_transcript());
    assert!(serde_json::to_string(&directive).unwrap().contains("strict_transcript"));
}

#[test]
fn directive_serialises_with_shared_keys_and_round_trips() {
    let json = serde_json::to_string(&RerankDirective::apply(Some("explicit"))).unwrap();
    assert_eq!(
        json,
        "{\"action\":\"apply\",\"profile_id\":\"ms-marco-minilm-l6-cross-v1\",\"reason\":\"explicit\"}"
    );
    let back: RerankDirective = serde_json::from_str(&json).unwrap();
    assert_eq!(back, RerankDirective::apply(Some("explicit")));
    // A reason-less directive serialises without the key, the shape the shared wire format expects.
    assert_eq!(
        serde_json::to_string(&RerankDirective::bypass(None)).unwrap(),
        "{\"action\":\"bypass\",\"profile_id\":\"ms-marco-minilm-l6-cross-v1\"}"
    );
}
