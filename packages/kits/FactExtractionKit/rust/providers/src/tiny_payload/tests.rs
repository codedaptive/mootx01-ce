// codechi:test rit
//! The Tiny's payloads on the pipe, against frames written out by hand.

use fact_extraction_kit::{FactExtractionError, FactExtractionResponse};
use model_runtime_kit::protocol::{MootAIPayload, WorkerRequest};

use super::*;

fn request(json: &str) -> WorkerRequest { serde_json::from_str(json).unwrap() }

/// Each request shape the Tiny refuses, with the start of its words and its
/// code, and the two it serves.
#[test]
fn the_tiny_refuses_what_it_does_not_serve() {
    let rows: [(&str, Option<(&str, Option<&str>)>); 9] = [
        (r#"{"protocolVersion":5,"requestId":1,"health":{}}"#, Some(("unsupported NuExtract worker protocol 5", None))),
        (r#"{"protocolVersion":6,"requestId":1}"#, Some(("NuExtract worker request must select exactly one operation", None))),
        (r#"{"protocolVersion":6,"requestId":1,"classifierUnload":{"packageId":"p"}}"#,
            Some(("the NuExtract worker serves no classifier operation", None))),
        (r#"{"protocolVersion":6,"requestId":1,"health":{}}"#,
            Some(("the NuExtract worker serves no encode, score or health operation", None))),
        (r#"{"protocolVersion":6,"requestId":1,"shapedPrompt":{"prompt":"","maximumInputTokens":1,"maximumChunks":1,"maximumFacts":1}}"#,
            Some(("empty shaped prompt or work bound", Some("invalidRequest")))),
        (r#"{"protocolVersion":6,"requestId":1,"shapedPrompt":{"prompt":"p","maximumInputTokens":1,"maximumChunks":0,"maximumFacts":1}}"#,
            Some(("empty shaped prompt or work bound", Some("invalidRequest")))),
        (r#"{"protocolVersion":6,"requestId":1,"shapedPrompt":{"prompt":"p"}}"#,
            Some(("decode payload JSON: missing field `maximumInputTokens`", Some("invalidRequest")))),
        (r#"{"protocolVersion":6,"requestId":1,"shapedPrompt":{"prompt":"p","maximumInputTokens":1,"maximumChunks":1,"maximumFacts":1}}"#, None),
        (r#"{"protocolVersion":6,"requestId":1,"extraction":{}}"#, None),
    ];
    for (json, expected) in rows {
        let refusal = tiny_refusal(&request(json));
        assert_eq!(refusal.as_ref().map(|r| r.error_code.as_deref()), expected.map(|(_, code)| code), "{json}");
        if let (Some(refusal), Some((words, _))) = (refusal, expected) {
            assert!(refusal.error.as_deref().unwrap().starts_with(words), "{json}: {:?}", refusal.error);
        }
    }
}

/// An extraction's result crosses as the response's own fields, in order, and
/// an engine failure as its text and wire code.
#[test]
fn the_tiny_answers_cross_as_these_bytes() {
    let response = FactExtractionResponse { source_digest: "d".into(), provider_id: "p".into(), model_id: "m".into(),
        model_version: "v".into(), schema_version: "s".into(), candidates: vec![] };
    assert_eq!(serde_json::to_string(&extraction_success(7, &response)).unwrap(),
        r#"{"protocolVersion":6,"requestId":7,"result":{"sourceDigest":"d","providerId":"p","modelId":"m","modelVersion":"v","schemaVersion":"s","candidates":[]}}"#);
    assert_eq!(serde_json::to_string(&extraction_failure(8, FactExtractionError::TimedOut("engine deadline".into()))).unwrap(),
        r#"{"protocolVersion":6,"requestId":8,"error":"extractor timed out: engine deadline","errorCode":"timedOut"}"#);
    let shaped = ShapedPromptRequest { prompt: "p".into(), maximum_input_tokens: 64, maximum_chunks: 1, maximum_facts: 4,
        deadline_unix_milliseconds: None };
    assert_eq!(MootAIPayload::encoding(&shaped).unwrap().as_str(),
        r#"{"prompt":"p","maximumInputTokens":64,"maximumChunks":1,"maximumFacts":4}"#);
}
