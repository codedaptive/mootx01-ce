use super::*;

const WEIGHTS_ID: &str = "numind/NuExtract-tiny-v1.5@011475814727ce7c9425b7dac323a379ab98464774d9a9c814e75adcc21c0f1c";

fn fields(weights_id: Option<&str>, prefill_tokens: Option<usize>, measured_peak_bytes: Option<i64>) -> NuExtractReceiptFields {
    NuExtractReceiptFields { weights_id: weights_id.map(String::from), prefill_tokens, measured_peak_bytes }
}

#[test]
fn reads_each_field_on_its_own() {
    let none = fields(None, None, None);
    let mut rows: Vec<(String, Vec<u8>, NuExtractReceiptFields)> = vec![
        ("full".into(), format!(r#"{{"schema_version":1,"weights_id":"{WEIGHTS_ID}","prefill_tokens":1024,"measured_peak_bytes":1095761920}}"#)
            .into_bytes(), fields(Some(WEIGHTS_ID), Some(1024), Some(1_095_761_920))),
        ("unknown keys".into(), br#"{"schema_version":1,"prefill_tokens":1024,"measured_peak_bytes":7,"bits":4,"lab_only":"x"}"#.to_vec(),
            fields(None, Some(1024), Some(7))),
        ("weights id null".into(), br#"{"schema_version":1,"weights_id":null,"prefill_tokens":1024,"measured_peak_bytes":7}"#.to_vec(),
            fields(None, Some(1024), Some(7))),
        ("repeated key".into(), br#"{"schema_version":1,"prefill_tokens":512,"prefill_tokens":1024,"measured_peak_bytes":7}"#.to_vec(),
            fields(None, Some(512), Some(7))),
        ("no peak".into(), br#"{"schema_version":1,"prefill_tokens":1024}"#.to_vec(), fields(None, Some(1024), None)),
        ("schema 2".into(), br#"{"schema_version":2,"prefill_tokens":1024,"measured_peak_bytes":1}"#.to_vec(), none.clone()),
        ("schema 1.0".into(), br#"{"schema_version":1.0,"prefill_tokens":1024,"measured_peak_bytes":1}"#.to_vec(), none.clone()),
        ("array".into(), br#"[1]"#.to_vec(), none.clone()),
        ("trailing comma".into(), br#"{"schema_version":1,"prefill_tokens":1024,"measured_peak_bytes":1,}"#.to_vec(), none.clone()),
        ("bom".into(), b"\xEF\xBB\xBF{\"schema_version\":1,\"prefill_tokens\":1024,\"measured_peak_bytes\":1}".to_vec(), none.clone()),
        ("utf-16".into(), b"{\0\"\0s\0\"\0:\x001\0}\0".to_vec(), none.clone()),
        ("not json".into(), b"not json".to_vec(), none),
    ];
    for precision in [r#""q4""#, "4", r#""""#] {
        rows.push((format!("precision {precision}"),
            format!(r#"{{"schema_version":1,"precision":{precision},"prefill_tokens":1024,"measured_peak_bytes":7}}"#).into_bytes(),
            fields(None, Some(1024), Some(7))));
    }
    for bad in [r#""best""#, r#""best@abc""#, "7", r#""""#] {
        rows.push((format!("weights id {bad}"),
            format!(r#"{{"schema_version":1,"weights_id":{bad},"prefill_tokens":1024,"measured_peak_bytes":7}}"#).into_bytes(),
            fields(None, Some(1024), Some(7))));
    }
    for peak in ["0", "9223372036854775808", "1.0e9"] {
        rows.push((format!("peak {peak}"), format!(r#"{{"schema_version":1,"prefill_tokens":1024,"measured_peak_bytes":{peak}}}"#).into_bytes(),
            fields(None, Some(1024), None)));
    }
    rows.push(("missing prefill".into(), br#"{"schema_version":1,"measured_peak_bytes":7}"#.to_vec(), fields(None, None, Some(7))));
    for prefill in ["0", "-1", "1024.5", r#""1024""#, "1024.0", "1e3", "true", "9223372036854775808"] {
        rows.push((format!("prefill {prefill}"), format!(r#"{{"schema_version":1,"prefill_tokens":{prefill},"measured_peak_bytes":7}}"#).into_bytes(),
            fields(None, None, Some(7))));
    }
    for (case, bytes, expected) in rows {
        assert_eq!(NuExtractReceiptFields::from_slice(&bytes), expected, "{case}");
    }
}

#[cfg(unix)]
#[test]
fn read_returns_the_bytes_and_fields() {
    use std::os::unix::fs::PermissionsExt;
    let intact = br#"{"schema_version":1,"prefill_tokens":512,"measured_peak_bytes":9}"#;
    let refused = || Err(FactExtractionError::InvalidRequest(
        "NuExtract receipt tampered: export receipt is not a regular file within the size bound".into()));
    let dir = tempfile::tempdir().unwrap();
    let at = |name: &str| dir.path().join(name);
    std::fs::write(at("intact.json"), intact).unwrap();
    std::fs::write(at("unreadable.json"), b"{}").unwrap();
    std::fs::set_permissions(at("unreadable.json"), std::fs::Permissions::from_mode(0o000)).unwrap();
    std::os::unix::fs::symlink(at("intact.json"), at("link.json")).unwrap();
    std::fs::create_dir(at("folder.json")).unwrap();
    let rows = [
        ("intact.json", Ok(Some((intact.to_vec(), fields(None, Some(512), Some(9)))))),
        ("missing.json", Ok(None)),
        ("unreadable.json", Ok(None)),
        ("link.json", refused()),
        ("folder.json", refused()),
    ];
    let outcomes: Vec<_> = rows.iter().map(|(name, _)| NuExtractReceiptFields::read(&at(name))).collect();
    std::fs::set_permissions(at("unreadable.json"), std::fs::Permissions::from_mode(0o600)).unwrap();
    for ((name, expected), outcome) in rows.into_iter().zip(outcomes) {
        assert_eq!(outcome, expected, "{name}");
    }
}
