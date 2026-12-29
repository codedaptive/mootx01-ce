// codechi:test zit
use model_runtime_kit::protocol::{MootAIPayload, WorkerRequest, WorkerResponse};
use serde_json::json;

#[test]
fn payload_encoding_decode_and_text_round_trip() {
    #[derive(serde::Serialize)]
    struct OptionalValue {
        present: &'static str,
        #[serde(skip_serializing_if = "Option::is_none")]
        missing: Option<String>,
    }
    for (name, value, text) in [
        ("string", json!("Ada"), r#""Ada""#),
        ("integer", json!(1790000000000_i64), "1790000000000"),
        ("double", json!(0.8), "0.8"),
        ("nested array", json!([1, ["a", false]]), r#"[1,["a",false]]"#),
        ("absent optional", json!(OptionalValue { present: "yes", missing: None }), r#"{"present":"yes"}"#),
    ] {
        let payload = MootAIPayload::encoding(&value).unwrap();
        assert_eq!(payload.as_str(), text, "{name}");
        assert_eq!(payload.decode::<serde_json::Value>().unwrap(), value, "{name}");
    }
}

#[test]
fn opaque_payload_frames_preserve_bytes() {
    for (name, frame, inner, response) in [
        ("extraction", r#"{"protocolVersion":6,"requestId":31,"extraction":{"sourceDigest":"d1","sourceText":"Ada wrote the notes","maximumFacts":4,"deadlineUnixMilliseconds":1790000000000}}"#, r#"{"sourceDigest":"d1","sourceText":"Ada wrote the notes","maximumFacts":4,"deadlineUnixMilliseconds":1790000000000}"#, false),
        ("shaped prompt", r#"{"protocolVersion":6,"requestId":32,"shapedPrompt":{"prompt":"p","maximumInputTokens":2048,"maximumChunks":1,"maximumFacts":3}}"#, r#"{"prompt":"p","maximumInputTokens":2048,"maximumChunks":1,"maximumFacts":3}"#, false),
        ("result", r#"{"protocolVersion":6,"requestId":31,"result":{"sourceDigest":"d1","candidates":[{"subject":"Ada","confidence":0.8}]}}"#, r#"{"sourceDigest":"d1","candidates":[{"subject":"Ada","confidence":0.8}]}"#, true),
    ] {
        if response {
            let value: WorkerResponse = serde_json::from_str(frame).unwrap();
            assert_eq!(value.result.as_ref().unwrap().as_str(), inner, "{name}");
            assert_eq!(serde_json::to_string(&value).unwrap(), frame, "{name}");
        } else {
            let value: WorkerRequest = serde_json::from_str(frame).unwrap();
            let payload = value.extraction.as_ref().or(value.shaped_prompt.as_ref()).unwrap();
            assert_eq!(payload.as_str(), inner, "{name}");
            assert_eq!(serde_json::to_string(&value).unwrap(), frame, "{name}");
        }
    }
}
