// codechi:test zit
use super::super::*;

#[test]
fn read_settings_malformed_errors() {
    let rows: [(&str, &[u8], &str); 5] = [
        ("truncated object", b"{\"hooks\":", "parse settings.json: EOF while parsing a value at line 1 column 9"),
        ("empty file", b"", "parse settings.json: EOF while parsing a value at line 1 column 0"),
        ("invalid JSON", b"xyz", "parse settings.json: expected value at line 1 column 1"),
        ("BOM then invalid JSON", b"\xEF\xBB\xBFxyz", "parse settings.json: expected value at line 1 column 1"),
        ("not UTF-8", b"\xFF\xFE\x7B", "parse settings.json: "),
    ];
    for (label, body, expected) in rows {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        fs::write(&path, body).unwrap();

        let err = read_settings(&path).expect_err(label);

        assert!(!err.contains("--yes"), "row {label}: {err}");
        match label {
            "not UTF-8" => {
                assert!(err.starts_with(expected), "row {label}: {err}");
                assert!(!err.contains("line 1 column"), "row {label}: {err}");
            }
            _ => assert_eq!(err, expected, "row {label}"),
        }
    }
}

#[test]
fn read_settings_strips_bom() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    fs::write(&path, b"\xEF\xBB\xBF{\"a\":1}").unwrap();

    assert_eq!(read_settings(&path), Ok(json!({"a": 1})));
}
