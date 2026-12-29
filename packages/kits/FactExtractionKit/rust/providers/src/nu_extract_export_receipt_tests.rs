// codechi:test rit
use super::*;

const WEIGHTS_ID: &str = "numind/NuExtract-tiny-v1.5@011475814727ce7c9425b7dac323a379ab98464774d9a9c814e75adcc21c0f1c";

fn receipt(weights_id: Option<&str>, prefill_tokens: usize, measured_peak_bytes: i64) -> NuExtractExportReceipt {
    NuExtractExportReceipt { weights_id: weights_id.map(String::from), prefill_tokens, measured_peak_bytes }
}

#[test]
fn from_slice_reads_a_valid_receipt_and_refuses_any_other() {
    let accepted: Vec<(String, NuExtractExportReceipt)> = vec![
        (r#"{"schema_version":1,"prefill_tokens":1024,"measured_peak_bytes":1095761920,"bits":4}"#.into(),
            receipt(None, 1024, 1_095_761_920)),
        (r#"{"schema_version":1,"precision":"q4","prefill_tokens":1024,"measured_peak_bytes":7}"#.into(),
            receipt(None, 1024, 7)),
        (r#"{"schema_version":1,"precision":4,"prefill_tokens":1024,"measured_peak_bytes":7}"#.into(),
            receipt(None, 1024, 7)),
        (r#"{"schema_version":1,"precision":"","prefill_tokens":1024,"measured_peak_bytes":7}"#.into(),
            receipt(None, 1024, 7)),
        (format!(r#"{{"schema_version":1,"weights_id":"{WEIGHTS_ID}","prefill_tokens":1024,"measured_peak_bytes":7}}"#),
            receipt(Some(WEIGHTS_ID), 1024, 7)),
        (r#"{"schema_version":1,"weights_id":null,"prefill_tokens":1024,"measured_peak_bytes":7}"#.into(),
            receipt(None, 1024, 7)),
        (r#"{"schema_version":1,"prefill_tokens":512,"prefill_tokens":1024,"measured_peak_bytes":7}"#.into(),
            receipt(None, 512, 7)),
        (format!(r#"{{"schema_version":1,"prefill_tokens":1024,"measured_peak_bytes":7,"weights_id":"{WEIGHTS_ID}","lab_only":"cpu parity"}}"#),
            receipt(Some(WEIGHTS_ID), 1024, 7)),
    ];
    for (bytes, expected) in accepted {
        assert_eq!(NuExtractExportReceipt::from_slice(bytes.as_bytes()).ok(), Some(expected), "{bytes}");
    }
    let mut refused: Vec<Vec<u8>> = [
        &br#"{"schema_version":2,"prefill_tokens":1024,"measured_peak_bytes":1}"#[..],
        br#"{"schema_version":1,"measured_peak_bytes":1}"#,
        br#"{"schema_version":1,"prefill_tokens":1024}"#,
        br#"{"schema_version":1,"prefill_tokens":0,"measured_peak_bytes":1}"#,
        br#"{"schema_version":1,"prefill_tokens":1024,"measured_peak_bytes":0}"#,
        br#"{"schema_version":1,"prefill_tokens":-1,"measured_peak_bytes":1}"#,
        br#"{"schema_version":1,"prefill_tokens":1024.5,"measured_peak_bytes":1}"#,
        br#"{"schema_version":1,"prefill_tokens":"1024","measured_peak_bytes":1}"#,
        br#"{"schema_version":1,"prefill_tokens":1024,"measured_peak_bytes":9223372036854775808}"#,
        br#"{"schema_version":1,"prefill_tokens":1024.0,"measured_peak_bytes":1}"#,
        br#"{"schema_version":1,"prefill_tokens":1e3,"measured_peak_bytes":1}"#,
        br#"{"schema_version":1.0,"prefill_tokens":1024,"measured_peak_bytes":1}"#,
        br#"{"schema_version":1,"prefill_tokens":1024,"measured_peak_bytes":1.0e9}"#,
        br#"{"schema_version":1,"prefill_tokens":true,"measured_peak_bytes":1}"#,
        br#"[1]"#,
        br#"{"schema_version":1,"prefill_tokens":1024,"measured_peak_bytes":1,}"#,
        b"\xEF\xBB\xBF{\"schema_version\":1,\"prefill_tokens\":1024,\"measured_peak_bytes\":1}",
        b"{\0\"\0s\0\"\0:\x001\0}\0",
        br#"not json"#,
    ].iter().map(|bytes| bytes.to_vec()).collect();
    refused.push(format!(r#"{{"schema_version":1,"prefill_tokens":1024,"weights_id":"{WEIGHTS_ID}","lab_only":"cpu parity"}}"#)
        .into_bytes());
    for bad in ["\"best\"", "\"best@abc\"", "7", "\"\""] {
        refused.push(format!(r#"{{"schema_version":1,"weights_id":{bad},"prefill_tokens":1024,"measured_peak_bytes":7}}"#)
            .into_bytes());
    }
    for bad in refused {
        assert!(matches!(NuExtractExportReceipt::from_slice(&bad), Err(FactExtractionError::InvalidRequest(_))),
            "{}", String::from_utf8_lossy(&bad));
    }
}

#[test]
fn path_in_is_the_export_receipt_in_the_package_directory() {
    assert_eq!(NuExtractExportReceipt::path_in(Path::new("/models/tiny")), Path::new("/models/tiny/export-receipt.json"));
}
