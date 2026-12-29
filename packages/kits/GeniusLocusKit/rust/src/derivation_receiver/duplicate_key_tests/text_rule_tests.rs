// codechi:test rit
//! Text rules the receive scan applies: escapes, non-UTF-8 text, nesting, and repeated or
//! non-ASCII keys in envelopes and reason bodies.
//! Over 150 lines: the tests of the text rules the receive scan applies; the conversion splits a test file only past 300 lines.

use super::*;

/// Every bad escape form is refused in any string, and an escaped
/// confusable char in a key is refused like a raw one.
#[test]
fn bad_escapes_and_escaped_confusable_keys_are_refused() {
    let f: serde_json::Value = serde_json::from_str(include_str!("../../../../Tests/Fixtures/adr032033/P14-duplicate-key-artifacts.json")).unwrap();
    let base = f["baseArtifact"].as_str().unwrap();
    let note = |value: &str| base.replacen("\"subject\":\"Ada\"", &format!("\"subject\":\"Ada\",\"note\":\"{value}\""), 1);
    for bad in ["\\x", "\\u12", "\\u12G4", "\\uDC00", "\\uD800", "\\uD800\\u0041", "\\uD800x", "\\uDBFF\\uD800"] {
        assert!(received_json::check(note(bad).as_bytes(), Document::Facts).is_err(), "{bad}");
    }
    for c in received_json::CONFUSABLE_KEY_SCALARS {
        assert!(!c.is_ascii());
        for key in [format!("note{c}"), format!("note\\u{:04X}", c as u32), format!("note\\u{:04x}", c as u32)] {
            let text = base.replacen("\"subject\":\"Ada\"", &format!("\"subject\":\"Ada\",\"{key}\":1"), 1);
            assert!(received_json::check(text.as_bytes(), Document::Facts).is_err(), "{key}");
        }
    }
    assert_eq!(received_json::CONFUSABLE_KEY_SCALARS.map(|c| c as u32), [0x212A, 0x037E, 0x1FEF]);
}

/// UTF-16 and UTF-32 text
/// is refused by serde_json, with no rule of the receiver's own.
#[test]
fn non_utf8_text_is_refused_without_a_rule() {
    let f: serde_json::Value = serde_json::from_str(include_str!("../../../../Tests/Fixtures/adr032033/P14-duplicate-key-artifacts.json")).unwrap();
    let base = f["baseArtifact"].as_str().unwrap();
    let utf16le: Vec<u8> = base.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let utf16be: Vec<u8> = base.encode_utf16().flat_map(u16::to_be_bytes).collect();
    let utf32le: Vec<u8> = base.chars().flat_map(|c| (c as u32).to_le_bytes()).collect();
    let utf32be: Vec<u8> = base.chars().flat_map(|c| (c as u32).to_be_bytes()).collect();
    for bytes in [utf16le, utf16be, utf32le, utf32be] {
        assert!(received_json::from_slice::<Vec<serde_json::Value>>(&bytes).is_err());
    }
}

/// Nesting past `JSON_MAXIMUM_NESTING` (64) is refused before any
/// per-container work. The scan holds no path per
/// container, so a megabyte of `[` is refused at once instead of costing
/// the square of its depth.
#[test]
fn nesting_deeper_than_64_is_refused() {
    let nested = |depth: usize| format!("{}{}", "[".repeat(depth), "]".repeat(depth)).into_bytes();
    assert!(received_json::check(&nested(64), Document::Facts).is_ok());
    assert!(received_json::check(&nested(65), Document::Facts).is_err());
    // serde_json reads 100 levels; the check refuses them.
    assert!(serde_json::from_slice::<serde_json::Value>(&nested(100)).is_ok());
    assert!(received_json::check(&nested(100), Document::Facts).is_err());
    // The structural scan reaches the depth guard before it reaches the tail.
    // The control puts a bad escape at depth 64, which the guard allows, and
    // the scan refuses it there for its own reason. The megabyte puts the same
    // bad escape right after the 65th `[`, and is refused by the depth guard
    // instead, so the structural scan stopped at that bracket. This proves
    // nothing about other passes; Swift's thread-CPU bound is the stronger
    // cost check. Rust's standard library has no thread CPU clock, and the
    // port takes no crate or `unsafe` for one, so the wall clock here is
    // only a 60 s hang backstop.
    const BAD_ESCAPE: &[u8] = br#""\q""#;
    let at_depth_64 = [vec![b'['; 64], BAD_ESCAPE.to_vec(), vec![b']'; 64]].concat();
    assert_eq!(received_json::check(&at_depth_64, Document::Envelope).unwrap_err().to_string(),
        "received JSON holds a bad escape");
    let mut planted = vec![b'['; 65];
    planted.extend_from_slice(BAD_ESCAPE);
    planted.resize(1 << 20, b'[');
    let started = std::time::Instant::now();
    let refused = received_json::check(&planted, Document::Envelope).expect_err("a megabyte of `[` is refused");
    assert_eq!(refused.to_string(), "received JSON nests deeper than 64 levels",
        "the structural scan must stop at the 65th bracket, before the planted bad escape");
    assert!(started.elapsed() < std::time::Duration::from_secs(60), "refusing a megabyte of [ hung");
}

/// The `qualified-routing-v3:` body: its selections map (element 1) and each
/// selection's `coveredRangesByShape` are dictionary positions.
#[test]
fn a_non_ascii_key_in_a_routing_body_map_is_refused() {
    type Body = (Option<String>, BTreeMap<String, crate::derivations::DerivationCoverage>);
    let scope = crate::derivations::SourceByteRange::new(0, 10);
    let coverage = |shape: &str| crate::derivations::DerivationCoverage::new(vec![shape.into()],
        BTreeMap::from([(shape.to_string(), vec![scope.clone()])]), vec![], true, None);
    let body = |digest: &str, shape: &str|
        serde_json::to_vec(&(None::<String>, BTreeMap::from([(digest.to_string(), coverage(shape))]))).unwrap();
    assert!(received_json::from_slice::<Body>(&body("digest", "shape")).is_ok());
    assert!(received_json::from_slice::<Body>(&body("dig\u{e9}st", "shape")).is_err());
    assert!(received_json::from_slice::<Body>(&body("digest", "sh\u{212a}pe")).is_err());
    // An escaped key is decoded before the check.
    let escaped = String::from_utf8(body("digest", "shape")).unwrap().replacen("\"digest\"", "\"dig\\u00e9st\"", 1);
    assert!(serde_json::from_str::<Body>(&escaped).is_ok());
    assert!(received_json::from_slice::<Body>(escaped.as_bytes()).is_err());
}

/// A repeated key inside `coverage.coveredRangesByShape`, a map, which
/// serde_json reads as its last value. A forged
/// range written first leaves the real one last, so the bare decode reads
/// the staged result and its identity holds: only the duplicate check
/// refuses it. Written last, the forged range is what a bare decode reads.
#[test]
fn a_received_envelope_with_a_duplicated_key_is_refused() {
    let f = filed_at_fixture();
    let artifact = f["swiftArtifact"].as_str().unwrap().as_bytes();
    let result = result(&f, artifact);
    let storage = receiver(&f, &result, f["filedAtMillis"].as_i64().unwrap());
    let store = DerivationStore::new(storage.clone());
    store.stage(&result).unwrap();
    assert_eq!(store.result(&result.result_id).unwrap().as_ref(), Some(&result));
    let text = String::from_utf8(DerivationIdentity::canonical_data(&result).unwrap()).unwrap();
    let shape = crate::derivations::FactDerivationAdapter::SHAPE_ID;
    let open = format!("\"coveredRangesByShape\":{{\"{shape}\":");
    let at = text.find(&open).unwrap() + open.len();
    let real_end = at + text[at..].find(']').unwrap() + 1;
    let real = &text[at..real_end];
    let forged = "[{\"end\":1,\"start\":0}]";
    assert_ne!(real, forged);
    let forged_first = format!("{}{forged},\"{shape}\":{}", &text[..at], &text[at..]);
    let forged_last = format!("{}{real},\"{shape}\":{forged}{}", &text[..at], &text[real_end..]);
    // Without the check, serde_json reads the forged-first envelope as the
    // staged result (identity intact) and the forged-last one as another.
    let bare: DerivationResult = serde_json::from_slice(forged_first.as_bytes()).unwrap();
    assert_eq!(bare, result);
    assert!(bare.validates_identity().unwrap());
    let other: DerivationResult = serde_json::from_slice(forged_last.as_bytes()).unwrap();
    assert_ne!(other, result);
    for envelope in [forged_first, forged_last] {
        storage.row_store().update("derivation_results",
            BTreeMap::from([("envelope".to_string(), TypedValue::Blob(envelope.into_bytes()))]),
            &eq("derivation_results", "id", &result.result_id)).unwrap();
        // The refusal is the duplicate check's, not an identity mismatch.
        assert!(matches!(store.result(&result.result_id),
            Err(crate::derivations::DerivationStoreError::Invalid(message)) if message.contains("names a key twice")));
    }
}

/// A key the range type does not name, repeated: serde ignores unknown
/// keys, so the bare decode reads the body and only the duplicate check
/// refuses it.
#[test]
fn a_duplicated_key_inside_a_reason_body_is_refused() {
    let scope = crate::derivations::SourceByteRange::new(0, 10);
    let body = serde_json::to_string(&("catalog", vec!["a"], &scope)).unwrap();
    let shape = fact_extraction_kit::FactShapeCatalog::SHAPES[0].id.to_string();
    let coverage = |reason: String| crate::derivations::DerivationCoverage::new(vec![shape.clone()],
        BTreeMap::from([(shape.clone(), vec![scope.clone()])]), vec![], true, Some(reason));
    let clean = coverage(format!("template-selection-v1:{body}"));
    assert!(clean.template_selection_scope(10).is_some());
    assert!(body.contains("\"start\":0"));
    let repeated = body.replacen("\"start\":0", "\"start\":0,\"x\":1,\"x\":2", 1);
    assert!(serde_json::from_str::<(String, Vec<String>, crate::derivations::SourceByteRange)>(&repeated).is_ok());
    let once = body.replacen("\"start\":0", "\"start\":0,\"x\":1", 1);
    assert!(coverage(format!("template-selection-v1:{once}")).template_selection_scope(10).is_some());
    assert!(coverage(format!("template-selection-v1:{repeated}")).template_selection_scope(10).is_none());
}
