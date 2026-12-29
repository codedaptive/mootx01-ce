// codechi:test zit
use fact_extraction_kit_providers::{ArcticMemberManifest, ArcticMemberOutput, ArcticMemberOutputHead};
use serde_json::json;

fn member(schema: usize, lengths: Option<&[usize]>) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let mut manifest = json!({"schema_version": schema, "architecture": "arctic-finder-member-v1",
        "head_hidden_size": 1, "temperature": 1.0,
        "heads": {"categories": {"kind": "multilabel", "labels": ["age"]}}});
    if let Some(lengths) = lengths { manifest["sequence_lengths"] = json!(lengths); }
    std::fs::write(dir.path().join("member_manifest.json"), serde_json::to_vec(&manifest).unwrap()).unwrap();
    dir
}

#[test]
fn direct_deserialize_yields_effective_sequence_lengths() {
    for (schema, lengths, expected) in [
        (1, None, &[512][..]),
        (1, Some(&[2048][..]), &[512][..]),
        (2, Some(&[512, 2048][..]), &[512, 2048][..]),
    ] {
        let dir = member(schema, lengths);
        let bytes = std::fs::read(dir.path().join("member_manifest.json")).unwrap();
        let direct: ArcticMemberManifest = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(direct.sequence_lengths(), expected, "schema {schema}, input {lengths:?}");
        assert_eq!(direct.sequence_lengths(), ArcticMemberManifest::load(dir.path()).unwrap().sequence_lengths());
    }
    let dir = member(2, Some(&[512]));
    let path = dir.path().join("member_manifest.json");
    let mut value: serde_json::Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    value["sequence_lengths"] = json!([512.0]);
    assert!(serde_json::from_slice::<ArcticMemberManifest>(&serde_json::to_vec(&value).unwrap()).is_err(), "schema 2 float token must be refused");
}

#[test]
fn schema_one_sequence_lengths_default_to_512() {
    let dir = member(1, None);
    assert_eq!(ArcticMemberManifest::load(dir.path()).unwrap().sequence_lengths(), &[512]);
}

#[test]
fn member_manifest_decodes_optional_output() {
    let heads = json!([
        {"name": "categories", "width": 20, "columns": [0, 20]},
        {"name": "variant__birthday", "width": 3, "columns": [20, 23]}]);
    let expected = ArcticMemberOutput {
        name: "logits".to_string(),
        width: 48,
        heads: vec![
            ArcticMemberOutputHead { name: "categories".to_string(), width: 20, columns: [0, 20] },
            ArcticMemberOutputHead { name: "variant__birthday".to_string(), width: 3, columns: [20, 23] },
        ],
    };
    let rows: [(&str, Option<serde_json::Value>, Option<Option<ArcticMemberOutput>>); 3] = [
        ("absent", None, Some(None)),
        ("present", Some(json!({"name": "logits", "width": 48, "heads": heads})), Some(Some(expected))),
        ("three columns", Some(json!({"name": "logits", "width": 48,
            "heads": [{"name": "categories", "width": 20, "columns": [0, 20, 21]}]})), None),
    ];
    for (case, output, expected) in rows {
        let mut manifest = json!({"schema_version": 1, "architecture": "arctic-finder-member-v1",
            "head_hidden_size": 1, "temperature": 1.0,
            "heads": {"categories": {"kind": "multilabel", "labels": ["age"]}}});
        if let Some(output) = output { manifest["output"] = output; }
        let decoded = serde_json::from_slice::<ArcticMemberManifest>(&serde_json::to_vec(&manifest).unwrap());
        assert_eq!(decoded.ok().map(|manifest| manifest.output), expected, "{case}");
    }
}
