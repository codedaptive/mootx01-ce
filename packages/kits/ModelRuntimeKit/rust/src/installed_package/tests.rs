// codechi:test zit
use super::*;

const DIGEST: &str = "8bb38b85313bb46a1d96648fbb6dfcb109d0e96780d9bf4f2894fea10fab9aac";

fn temp(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("installed-package-{name}-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn sha(bytes: &[u8]) -> String { Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect() }

#[test]
fn weights_ids_are_a_name_and_its_digest() {
    assert!(is_valid_weights_id(&format!("finders/q4/onnx@{DIGEST}")));
    assert!(is_valid_weights_id(&format!("a@{DIGEST}")));
    for bad in [String::new(), DIGEST.to_string(), format!("@{DIGEST}"), format!("name@{}", &DIGEST[1..]),
                format!("name@{}", DIGEST.to_uppercase()), format!("na me@{DIGEST}"), format!("{}@{DIGEST}", "a".repeat(201))] {
        assert!(!is_valid_weights_id(&bad), "{bad}");
    }
}

#[test]
fn a_record_round_trips_and_refuses_float_and_invalid_values() {
    let record = InstalledModelPackage::new("kgf-finders-v1", "finder", "candle", DIGEST,
        &format!("finders@{DIGEST}"), vec![PinnedFile { path: "b/x.bin".into(), sha256: DIGEST.into(), bytes: 3 },
        PinnedFile { path: "a.json".into(), sha256: DIGEST.into(), bytes: 0 }]).unwrap();
    assert_eq!(record.files[0].path, "a.json");
    assert_eq!(InstalledModelPackage::from_slice(&record.to_bytes()).unwrap(), record);
    let text = String::from_utf8(record.to_bytes()).unwrap();
    for (from, to) in [("\"schema_version\": 1", "\"schema_version\": 1.0"), ("\"schema_version\": 1", "\"schema_version\": -1"),
                       ("\"schema_version\": 1", "\"schema_version\": 4294967297"), ("\"bytes\": 3", "\"bytes\": 3.0"),
                       ("\"bytes\": 3", "\"bytes\": -3"), ("\"id\": \"kgf-finders-v1\"", "\"id\": \"../x\""),
                       ("\"path\": \"a.json\"", "\"path\": \"../a.json\"")] {
        assert!(text.contains(from), "{from}");
        assert!(InstalledModelPackage::from_slice(text.replacen(from, to, 1).as_bytes()).is_err(), "{to}");
    }
}

#[test]
fn a_repeated_key_keeps_its_first_value_as_in_swift() {
    let value = parse_first_wins_json(br#"{"a":1,"a":2,"b":{"c":"x","c":"y"}}"#).unwrap();
    assert_eq!(value["a"], 1);
    assert_eq!(value["b"]["c"], "x");
    assert_eq!(json_integer_literal(parse_first_wins_json(b"[2.0]").unwrap().get(0)), None);
    assert_eq!(json_integer_literal(parse_first_wins_json(b"[2e0]").unwrap().get(0)), None);
    assert_eq!(json_integer_literal(parse_first_wins_json(b"[2]").unwrap().get(0)), Some(2));
    assert_eq!(json_integer_literal(parse_first_wins_json(b"[-1]").unwrap().get(0)), Some(-1));
    assert_eq!(json_integer_literal(parse_first_wins_json(b"[true]").unwrap().get(0)), None);
    assert_eq!(json_integer_literal(parse_first_wins_json(br#"["2"]"#).unwrap().get(0)), None);
    assert_eq!(json_integer_literal(parse_first_wins_json(b"[100000000000000000000]").unwrap().get(0)), None);
}

#[test]
fn verify_refuses_a_tampered_an_oversized_an_extra_or_a_symlinked_file() {
    let dir = temp("verify");
    std::fs::create_dir_all(dir.join("m")).unwrap();
    std::fs::write(dir.join("m/w.bin"), b"weights").unwrap();
    let record = InstalledModelPackage::new("p", "judge", "candle", DIGEST, &format!("j@{DIGEST}"),
        vec![PinnedFile { path: "m/w.bin".into(), sha256: sha(b"weights"), bytes: 7 }]).unwrap();
    std::fs::write(dir.join(INSTALLED_PACKAGE_FILE), record.to_bytes()).unwrap();
    record.verify(&dir).unwrap();
    assert_eq!(InstalledModelPackage::read(&dir).unwrap(), Some(record.clone()));

    std::fs::write(dir.join("m/w.bin"), b"weighTs").unwrap();
    assert!(record.verify(&dir).unwrap_err().contains("does not match its pinned sha256"));
    std::fs::write(dir.join("m/w.bin"), b"weights and more").unwrap();
    assert_eq!(record.verify(&dir).unwrap_err(), "m/w.bin is 16 bytes; the manifest pins 7");
    std::fs::write(dir.join("m/w.bin"), b"weights").unwrap();
    std::fs::write(dir.join("extra"), b"").unwrap();
    assert!(record.verify(&dir).unwrap_err().contains("extra, which its record does not list"));
    std::fs::remove_file(dir.join("extra")).unwrap();
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(dir.join("m/w.bin"), dir.join("link")).unwrap();
        assert!(record.verify(&dir).unwrap_err().contains("symlink"));
    }
    std::fs::remove_dir_all(&dir).unwrap();
}
