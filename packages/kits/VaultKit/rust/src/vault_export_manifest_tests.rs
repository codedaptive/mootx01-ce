// codechi:test rit
use crate::{VaultExportManifest, VaultExportManifestEntry, VaultKitError};
use serde_json::Value;
use std::collections::BTreeMap;

fn fixture() -> Value {
    serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../Tests/VaultKitTests/Fixtures/resident/export_manifest_v2_golden.json"
    )))
    .unwrap()
}

fn decode(input: &str) -> VaultExportManifest {
    VaultExportManifest::decode(input.as_bytes()).unwrap()
}

#[test]
fn shared_fixture_matches_canonical_bytes() {
    let fixture = fixture();
    let vector = &fixture["losslessNumbers"];
    let stamps: BTreeMap<_, _> = vector["stamps"].as_object().unwrap().iter().map(|(path, stamp)| {
        (path.clone(), VaultExportManifestEntry::new(
            VaultExportManifestEntry::sha256_hex(stamp["text"].as_str().unwrap()),
            stamp["drawerID"].as_str().map(str::to_owned),
        ))
    }).collect();
    let manifest = decode(vector["input"].as_str().unwrap());
    let encoded = manifest.merging(&stamps, vector["stampedAtEpochSeconds"].as_i64().unwrap()).encoded();
    assert_eq!(String::from_utf8(encoded).unwrap(), vector["expected"].as_str().unwrap());
}

#[test]
fn golden_decode_encode() {
    let vector = fixture();
    let golden = vector["expected"].as_str().unwrap();
    assert_eq!(decode(golden).encoded(), golden.as_bytes());
    assert_eq!(decode(vector["roundTrip"]["input"].as_str().unwrap()).encoded(), vector["roundTrip"]["expected"].as_str().unwrap().as_bytes());
}

#[test]
fn canonical_escapes_and_unknown_values() {
    let input = r#"{"version" : 2, "noteCount" : 1, "files" : {"a\/b.md" : {"sha256" : "abc", "drawerID" : "ROW", "extra" : 7}}, "exportedAt" : "2023-11-14T22:13:20Z", "unknown" : "quote \" slash \\ newline\n tab\t control\u0001"}"#;
    let expected = r#"{"exportedAt":"2023-11-14T22:13:20Z","files":{"a/b.md":{"drawerID":"ROW","extra":7,"sha256":"abc"}},"noteCount":1,"unknown":"quote \" slash \\ newline\n tab\t control\u0001","version":2}"#;
    assert_eq!(decode(input).encoded(), expected.as_bytes());
    assert_eq!(decode(expected).encoded(), expected.as_bytes());
}

#[test]
fn sha256_known_answer() {
    assert_eq!(VaultExportManifestEntry::sha256_hex("abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
}

#[test]
fn aria_pretty_manifest() {
    let input = r#"{
      "exportedAt" : "2023-11-14T22:13:20Z",
      "files" : { "Chem\/Benzene.md" : { "sha256" : "abc" } },
      "noteCount" : 1,
      "version" : 2
    }"#;
    let manifest = decode(input);
    assert_eq!(manifest.files, BTreeMap::from([("Chem/Benzene.md".to_owned(), VaultExportManifestEntry::new("abc".to_owned(), None))]));
}

#[test]
fn future_version_decodes() {
    assert_eq!(decode(r#"{"version":3,"exportedAt":"old","noteCount":0,"files":{}}"#).version, Some(3));
}

#[test]
fn malformed_manifest_throws_adapter_error() {
    for (input, expected) in [
        (r#"[]"#, "The export manifest is not a JSON object"),
        (r#"{"version":2,"exportedAt":"x","noteCount":0,"files":[]}"#, "The export manifest's files is missing or not an object"),
        (r#"{"version":2,"exportedAt":"x","noteCount":1,"files":{"x":{}}}"#, "An export manifest entry has no string sha256"),
        (r#"{"version":2,"exportedAt":"x","noteCount":1,"files":{"x":{"sha256":3}}}"#, "An export manifest entry has no string sha256"),
    ] {
        match VaultExportManifest::decode(input.as_bytes()) {
            Err(VaultKitError::AdapterError(message)) => assert_eq!(message, expected),
            other => panic!("expected AdapterError for {input}, got {other:?}"),
        }
    }
}

fn decode_base64(text: &str) -> Vec<u8> {
    let alphabet = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut output = Vec::new();
    for chunk in text.as_bytes().chunks(4) {
        assert_eq!(chunk.len(), 4);
        let values: Vec<u8> = chunk.iter().map(|byte| {
            if *byte == b'=' { 0 } else { u8::try_from(alphabet.iter().position(|c| c == byte).unwrap()).unwrap() }
        }).collect();
        output.push((values[0] << 2) | (values[1] >> 4));
        if chunk[2] != b'=' { output.push((values[1] << 4) | (values[2] >> 2)); }
        if chunk[3] != b'=' { output.push((values[2] << 6) | values[3]); }
    }
    output
}

#[test]
fn shared_big_numbers_fixture() {
    let fixture = fixture();
    let vector = &fixture["bigNumbers"];
    let stamps: BTreeMap<_, _> = vector["stamps"].as_object().unwrap().iter().map(|(path, stamp)| {
        (path.clone(), VaultExportManifestEntry::new(
            VaultExportManifestEntry::sha256_hex(stamp["text"].as_str().unwrap()),
            stamp["drawerID"].as_str().map(str::to_owned),
        ))
    }).collect();
    let result = VaultExportManifest::decode(vector["input"].as_str().unwrap().as_bytes())
        .map(|manifest| manifest.merging(&stamps, vector["stampedAtEpochSeconds"].as_i64().unwrap()).encoded());
    assert_eq!(result.ok().as_deref(), Some(vector["expected"].as_str().unwrap().as_bytes()));
}

fn check_decode_case(name: &str) {
    let fixture = fixture();
    let vector = fixture["decodeCases"].as_array().unwrap().iter()
        .find(|case| case["name"].as_str() == Some(name)).unwrap();
    let result = VaultExportManifest::decode(&decode_base64(vector["inputBase64"].as_str().unwrap()));
    match (vector["expected"].as_str(), vector["error"].as_str(), result) {
        (Some(expected), None, Ok(manifest)) => assert_eq!(manifest.encoded(), expected.as_bytes(), "{name}"),
        (None, Some(expected), Err(VaultKitError::AdapterError(message))) => assert_eq!(message, expected, "{name}"),
        (expected, error, result) => panic!("{name}: expected {expected:?} / {error:?}, got {result:?}"),
    }
}

macro_rules! decode_case {
    ($test:ident, $name:literal) => {
        #[test]
        fn $test() { check_decode_case($name); }
    };
}

decode_case!(shared_decode_canonical_key_files_nfd_first, "canonicalKeyFilesNfdFirst");
decode_case!(shared_decode_canonical_key_unknown_nfc_first, "canonicalKeyUnknownNfcFirst");
decode_case!(shared_decode_canonical_key_kelvin, "canonicalKeyKelvin");
decode_case!(shared_decode_canonical_key_greek_question_mark, "canonicalKeyGreekQuestionMark");
decode_case!(shared_decode_canonical_key_varia, "canonicalKeyVaria");
decode_case!(shared_decode_empty_input, "emptyInput");
decode_case!(shared_decode_bare_minus, "bareMinus");
decode_case!(shared_decode_leading_zero, "leadingZero");
decode_case!(shared_decode_nan, "nan");
decode_case!(shared_decode_infinity, "infinity");
decode_case!(shared_decode_negative_infinity, "negativeInfinity");
decode_case!(shared_decode_lone_high_surrogate_escape, "loneHighSurrogateEscape");
decode_case!(shared_decode_trailing_content, "trailingContent");
decode_case!(shared_decode_trailing_comma, "trailingComma");
decode_case!(shared_decode_invalid_utf8_in_string, "invalidUtf8InString");
decode_case!(shared_decode_invalid_utf8_in_key, "invalidUtf8InKey");
decode_case!(shared_decode_utf8_encoded_surrogate, "utf8EncodedSurrogate");
decode_case!(shared_decode_overlong_utf8, "overlongUtf8");
decode_case!(shared_decode_version_huge_exponent, "versionHugeExponent");
decode_case!(shared_decode_version_400_digits, "version400Digits");
decode_case!(shared_decode_note_count_huge_exponent, "noteCountHugeExponent");
decode_case!(shared_decode_note_count_400_digits, "noteCount400Digits");
decode_case!(shared_decode_byte_order_mark, "byteOrderMark");
decode_case!(shared_decode_repeated_key_in_entry_first_wins, "repeatedKeyInEntryFirstWins");
decode_case!(shared_decode_note_count_absent_counts_files, "noteCountAbsentCountsFiles");
decode_case!(shared_decode_note_count_absent_empty_files, "noteCountAbsentEmptyFiles");
decode_case!(shared_decode_note_count_absent_duplicate_file_key_counts_once, "noteCountAbsentDuplicateFileKeyCountsOnce");
decode_case!(shared_decode_note_count_present_integer_valued, "noteCountPresentIntegerValued");
decode_case!(shared_decode_note_count_present_non_integer, "noteCountPresentNonInteger");

#[test]
fn shared_nesting_fixture() {
    let fixture = fixture();
    let vector = &fixture["nesting"];
    assert_eq!(vector["maximumDepth"].as_u64(), Some(127));
    assert_eq!(vector["acceptedDepth"].as_u64(), Some(127));
    assert_eq!(vector["refusedDepth"].as_u64(), Some(128));
    for depth in [127, 128] {
        let input = format!(r#"{{"version":2,"exportedAt":"old","noteCount":0,"files":{{}},"deep":{}0{}}}"#, "[".repeat(depth - 1), "]".repeat(depth - 1));
        let result = VaultExportManifest::decode(input.as_bytes());
        if depth == 127 {
            assert!(result.is_ok(), "depth {depth}: {result:?}");
        } else {
            match result {
                Err(VaultKitError::AdapterError(message)) => assert_eq!(message, vector["error"].as_str().unwrap()),
                other => panic!("depth {depth}: expected adapter error, got {other:?}"),
            }
        }
    }
}
