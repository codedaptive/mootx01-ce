// codechi:test zut
use super::OnnxSelectorManifest;
use serde_json::{json, Value};

fn manifest(edit: impl FnOnce(&mut Value)) -> Vec<u8> {
    let mut value = json!({
        "schema_version": 1,
        "architecture": "arctic-cls-multihead-v1",
        "template_sha256": "ab",
        "heads": {"categories": {"labels": ["age", "birthday"], "kind": "multilabel"}},
        "output": {"name": "logits", "width": 2, "heads": [{"name": "categories", "width": 2, "columns": [0, 2]}]},
        "sequence_lengths": [512],
        "head_hidden_size": 768
    });
    edit(&mut value);
    serde_json::to_vec(&value).unwrap_or_default()
}

#[test]
fn parse() {
    let rows: [(&str, Vec<u8>, bool); 8] = [
        ("[512]", manifest(|_| ()), true),
        ("no head_hidden_size", manifest(|m| { m.as_object_mut().map(|o| o.remove("head_hidden_size")); }), true),
        ("[256]", manifest(|m| m["sequence_lengths"] = json!([256])), false),
        ("[512, 1024]", manifest(|m| m["sequence_lengths"] = json!([512, 1024])), false),
        ("absent", manifest(|m| { m.as_object_mut().map(|o| o.remove("sequence_lengths")); }), false),
        ("512.0", manifest(|m| m["sequence_lengths"] = json!([512.0])), false),
        ("missing output", manifest(|m| { m.as_object_mut().map(|o| o.remove("output")); }), false),
        ("not json", b"{".to_vec(), false),
    ];
    for (case, bytes, accepted) in rows {
        assert_eq!(OnnxSelectorManifest::parse(&bytes).is_ok(), accepted, "{case}");
    }
    let parsed = OnnxSelectorManifest::parse(&manifest(|_| ())).ok();
    assert_eq!(parsed.as_ref().map(|m| (m.output.name.as_str(), m.output.width, m.header.heads.len())), Some(("logits", 2, 1)));
}

#[test]
fn parse_header_policy_and_integer_literals() {
    let rows: [(&str, Vec<u8>, Option<(Option<f64>, Option<usize>)>); 8] = [
        ("policy absent", manifest(|_| ()), Some((None, None))),
        ("threshold 0.4 top_k 2", manifest(|m| { m["threshold"] = json!(0.4); m["top_k"] = json!(2); }), Some((Some(0.4), Some(2)))),
        ("schema_version 1 top_k 2", manifest(|m| m["top_k"] = json!(2)), Some((None, Some(2)))),
        ("schema_version 1.0", manifest(|m| m["schema_version"] = json!(1.0)), None),
        ("schema_version 1e0", manifest_text("\"schema_version\": 1e0"), None),
        ("schema_version -1", manifest(|m| m["schema_version"] = json!(-1)), None),
        ("schema_version 4294967297", manifest(|m| m["schema_version"] = json!(4294967297u64)), None),
        ("top_k 2.0", manifest(|m| m["top_k"] = json!(2.0)), None),
    ];
    for (case, bytes, expected) in rows {
        let parsed = OnnxSelectorManifest::parse(&bytes).ok().map(|m| (m.header.threshold, m.header.top_k));
        assert_eq!(parsed, expected, "{case}");
    }
}

fn manifest_text(schema_version: &str) -> Vec<u8> {
    let text = String::from_utf8(manifest(|_| ())).unwrap_or_default();
    text.replacen("\"schema_version\":1", schema_version, 1).into_bytes()
}
