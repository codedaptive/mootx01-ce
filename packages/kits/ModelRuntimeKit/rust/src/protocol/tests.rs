// codechi:test zit
use std::io::Cursor;
use super::*;

/// The protocol-6 frames both ports read (MODELRUNTIMEKIT_SPEC § The mootai wire).
fn fixture() -> serde_json::Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../Tests/Conformance/worker_protocol_v6.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn frame_round_trip_does_not_treat_payload_text_as_framing() {
    let extraction = serde_json::json!({"sourceId": "drawer", "sourceDigest": "digest",
        "sourceText": "line one\n{\"pretend\":\"frame\"}\0line two", "eligibleSourceSpans": [], "maximumFacts": 4});
    let request = WorkerRequest { extraction: Some(MootAIPayload::encoding(&extraction).unwrap()),
        ..WorkerRequest::empty(17) };
    let mut bytes = Vec::new();
    write_frame(&mut bytes, &request).unwrap();
    let decoded: WorkerRequest = read_frame(&mut Cursor::new(bytes)).unwrap();
    assert_eq!(decoded, request);
}

/// Worker protocol 6 against the frames both ports share; Swift twin:
/// `MootAIProtocolTests.framesMatchTheSharedFixture`.
#[test]
fn protocol_6_frames_match_the_shared_fixture() {
    let fixture = fixture();
    assert_eq!(fixture["version"], PROTOCOL_VERSION);
    let frames = fixture["frames"].as_array().unwrap();
    assert_eq!(frames.len(), 9);
    for row in frames {
        let frame = row["frame"].clone();
        let encoded = if row["kind"] == "request" {
            serde_json::to_value(serde_json::from_value::<WorkerRequest>(frame.clone()).unwrap()).unwrap()
        } else {
            serde_json::to_value(serde_json::from_value::<WorkerResponse>(frame.clone()).unwrap()).unwrap()
        };
        assert_eq!(encoded, frame, "{}", row["name"]);
    }
    let health: WorkerRequest = serde_json::from_value(fixture["frames"][3]["frame"].clone()).unwrap();
    assert!(health.operation_count() == 1 && health.is_model_operation() && !health.is_classifier_operation());
}

/// Classification scores retain their IEEE 754 bits when decoded and round-tripped.
#[test]
fn a_classification_score_crosses_the_wire_bit_for_bit() {
    let fixture = fixture();
    let rows = fixture["classificationScores"].as_array().unwrap();
    assert_eq!(rows.len(), 4);
    for row in rows {
        let text = row["text"].as_str().unwrap();
        let bits = u64::from_str_radix(row["ieee754"].as_str().unwrap(), 16).unwrap();
        let json = format!(
            r#"{{"protocolVersion":6,"requestId":21,"classification":{{"scores":[{{"labelId":"true","value":{text}}}],"coveredLabels":1,"truncated":false}}}}"#
        );
        let response: WorkerResponse = serde_json::from_str(&json).unwrap();
        let actual = response.classification.as_ref().unwrap().scores[0].value.to_bits();
        assert_eq!(actual, bits, "decode {text}: got {actual:016x}, expected {bits:016x}");
        let encoded = serde_json::to_string(&response).unwrap();
        let decoded: WorkerResponse = serde_json::from_str(&encoded).unwrap();
        let actual = decoded.classification.unwrap().scores[0].value.to_bits();
        assert_eq!(actual, bits, "round-trip {text}: got {actual:016x}, expected {bits:016x}");
    }
}

#[test]
fn classifier_load_frame_reads_whole_numbers() {
    let rows: [(&str, Option<i64>); 7] = [
        ("9007199254740992", Some(9007199254740992)),
        ("9007199254740992.0", Some(9007199254740992)),
        ("-0.0", Some(0)),
        ("9007199254740993", None),
        ("9007199254740994.0", None),
        ("9007199254740993.0", None),
        ("4503599627370497.5", None),
    ];
    for field in ["inputLimit", "assetBytes"] {
        let negative_limit = (field == "inputLimit").then_some(("-1", None));
        for (text, expected) in rows.into_iter().chain(negative_limit) {
            let (input_limit, asset_bytes) = if field == "inputLimit" { (text, "4") } else { ("8", text) };
            let json = format!(
                r#"{{"protocolVersion":6,"requestId":1,"classifierLoad":{{"descriptor":{{"packageID":"p","checkpointRevision":"r","assets":[{{"name":"n","path":"/m/n","sha256":"","bytes":{asset_bytes}}}],"tokenizerHash":"","architecture":"arch","precision":"fp16","backendABI":"abi","adapterVersion":"a","supportedTaskKinds":["K"],"languages":["en"],"inputLimit":{input_limit},"outputLimit":0,"installedBytes":0,"estimatedPeakBytes":1}}}}}}"#
            );
            let mut frame = (json.len() as u32).to_be_bytes().to_vec();
            frame.extend_from_slice(json.as_bytes());
            let decoded = read_frame::<WorkerRequest>(&mut frame.as_slice()).ok().map(|request| {
                let descriptor = request.classifier_load.unwrap().descriptor;
                if field == "inputLimit" { descriptor.input_limit as i64 } else { descriptor.assets[0].bytes }
            });
            assert_eq!(decoded, expected, "{field} {text}");
        }
    }
}

#[test]
fn oversized_frame_is_rejected_before_body_allocation() {
    let mut bytes = Cursor::new(((MAXIMUM_FRAME_BYTES + 1) as u32).to_be_bytes());
    assert!(read_frame::<WorkerRequest>(&mut bytes).is_err());
}
