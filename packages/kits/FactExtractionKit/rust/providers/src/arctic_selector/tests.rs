// codechi:test zit
use super::*;
use super::validate_policy::validate_policy;
use sha2::{Digest, Sha256};
use std::path::Path;

#[test]
fn validate_policy_accepts_absent_or_in_range_and_refuses_out_of_range() {
    let rows = [
        ("absent", None, None, true),
        ("in range", Some(0.4), Some(2), true),
        ("threshold 0", Some(0.0), None, false),
        ("threshold 1", Some(1.0), None, false),
        ("threshold NaN", Some(f64::NAN), None, false),
        ("top_k 0", None, Some(0), false),
    ];
    for (case, threshold, top_k, accepted) in rows {
        assert_eq!(validate_policy(threshold, top_k).is_ok(), accepted, "{case}");
    }
}

pub(super) fn template_folder() -> (tempfile::TempDir, String) {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("templates")).unwrap();
    std::fs::write(
        dir.path().join("templates/age.json"),
        r#"{"schema_version":2,"template":"age","parent":"Demographics","shape":"factoid","bit":0,"fields":["subject","value","qualifier"],"field_types":{"subject":"string","value":"string","qualifier":"string"},"required_fields":["subject","value"],"variants":{},"slot_map":{"subject":["subject"],"value":["age"]},"fixed":{},"extras":[],"projection":{"subject":["subject"],"predicates":[{"predicate":"other_fact","object":"value"}]}}"#,
    )
    .unwrap();
    let digest = template_directory_digest(&dir.path().join("templates")).unwrap();
    (dir, digest)
}

#[test]
fn source_split_matches_shared_swift_vector() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let path = manifest.join("../../Tests/Conformance/arctic_span_split_v2.json");
    let vector: serde_json::Value =
        serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    assert_eq!(vector["rule"], SPAN_RULE_VERSION);
    let vocab: Vec<String> = serde_json::from_value(vector["vocab"].clone()).unwrap();
    let vocab_file = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(vocab_file.path(), vocab.join("\n") + "\n").unwrap();
    let tok = wordpiece_split_tokenizer(vocab_file.path()).unwrap();
    let arctic_path = manifest
        .join("../../../../..")
        .join(vector["arctic_vocab"]["path"].as_str().unwrap());
    assert_eq!(
        format!("{:x}", Sha256::digest(std::fs::read(&arctic_path).unwrap())),
        vector["arctic_vocab"]["sha256"].as_str().unwrap()
    );
    let arctic = wordpiece_split_tokenizer(&arctic_path).unwrap();
    let cases = vector["cases"].as_array().unwrap();
    assert!(!cases.is_empty());
    let mut failed = Vec::new();
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let text = case["text"].as_str().unwrap();
            let limit = case["limit"].as_u64().unwrap() as usize;
            let tok = if case["vocab"] == "arctic" { &arctic } else { &tok };
            let result = split_source(tok, text, limit);
            if case["error"].as_bool() == Some(true) {
                assert!(result.is_err(), "{name}: expected an error");
                return;
            }
            let spans = result.unwrap_or_else(|e| panic!("{name}: {e}"));
            let expected: Vec<[usize; 2]> = serde_json::from_value(case["spans"].clone()).unwrap();
            let observed: Vec<[usize; 2]> = spans.iter().map(|s| [s.start_scalar, s.end_scalar]).collect();
            assert_eq!(observed, expected, "{name}");
            assert_eq!(
                spans.iter().map(|s| s.text.as_str()).collect::<String>(),
                text,
                "{name}: spans do not rebuild the source"
            );
            for span in &spans {
                assert_eq!(
                    text.chars().skip(span.start_scalar).take(span.end_scalar - span.start_scalar).collect::<String>(),
                    span.text,
                    "{name}: span text differs from its scalar range"
                );
            }
        }));
        if outcome.is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}
