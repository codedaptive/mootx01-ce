// codechi:test zut
use serde_json::{Value, json};
use super::lora_fixture::LoraFixture;
use super::{LoraAdapterManifest, LoraRefusal, LoraTensorSpec};

#[test]
fn adapter_manifest_reads_every_field() {
    let json = br#"{"form":"runtime-lora-v1","adapter_id":"contact-v1","rank":4,"alpha":8,
        "base_checkpoint_sha256":"1111111111111111111111111111111111111111111111111111111111111111",
        "projections":["q_proj","v_proj"],
        "tensors":[{"name":"layers.0.q_proj.a","shape":[4,16],"dtype":"float16"}],
        "templates":["contact","person"]}"#;
    assert_eq!(LoraAdapterManifest::from_slice("pkg", json).unwrap(), LoraAdapterManifest {
        adapter_id: "contact-v1".into(), base_checkpoint_sha256: "1".repeat(64), rank: 4, alpha: 8.0,
        projections: vec!["q_proj".into(), "v_proj".into()],
        tensors: vec![LoraTensorSpec { name: "layers.0.q_proj.a".into(), shape: vec![4, 16], dtype: "float16".into() }],
        templates: vec!["contact".into(), "person".into()],
    });
}

#[test]
fn adapter_manifest_without_an_id_is_refused_by_package_name() {
    for json in [&br#"{"rank":4}"#[..], br#"{"adapter_id":"","rank":4}"#] {
        assert_eq!(LoraAdapterManifest::from_slice("contact-pkg", json),
            Err(LoraRefusal::MissingAdapterId { package: "contact-pkg".into() }));
    }
}

#[test]
fn malformed_adapter_manifest_is_refused_by_adapter_id() {
    let rank = "rank is not a positive integer";
    let alpha = "alpha is not a positive integer";
    let templates = "templates is not an array of strings";
    let rows: [(&str, fn(&mut Value), &str); 12] = [
        ("duplicate tensor", |m| m["tensors"][1]["name"] = json!("layers.0.q_proj.a"),
            "tensors lists layers.0.q_proj.a twice"),
        ("rank past u32", |m| m["rank"] = json!(4_294_967_296_u64), rank),
        ("rank zero", |m| m["rank"] = json!(0), rank),
        ("rank negative", |m| m["rank"] = json!(-2), rank),
        ("rank float", |m| m["rank"] = json!(2.5), rank),
        ("alpha string", |m| m["alpha"] = json!("4"), alpha),
        ("alpha boolean", |m| m["alpha"] = json!(true), alpha),
        ("base checksum type", |m| m["base_checkpoint_sha256"] = json!(1),
            "base_checkpoint_sha256 is not 64 lowercase hex characters"),
        ("projections type", |m| m["projections"] = json!("q_proj"), "projections is not an array of strings"),
        ("templates of numbers", |m| m["templates"] = json!([1]), templates),
        ("no templates", |m| { m.as_object_mut().unwrap().remove("templates"); }, templates),
        ("tensor without a shape", |m| m["tensors"][0] = json!({"name": "t", "dtype": "float16"}),
            "tensors entry 0 is malformed"),
    ];
    for (case, break_field, reason) in rows {
        let mut manifest = LoraFixture::tiny().adapter;
        break_field(&mut manifest);
        assert_eq!(LoraAdapterManifest::from_slice("pkg", manifest.to_string().as_bytes()),
            Err(LoraRefusal::MalformedManifest { adapter: "contact-v1".into(), reason: reason.into() }), "{case}");
    }
    assert_eq!(LoraAdapterManifest::from_slice("pkg", b"[]"),
        Err(LoraRefusal::MalformedManifest { adapter: "pkg".into(), reason: "not a JSON object".into() }));
}

#[test]
fn adapter_manifest_checks_identity_before_form_and_fields() {
    for (json, reason) in [
        (r#"[{"a":1,"a":2}]"#, "not a JSON object"),
        (r#"{"adapter_id":"id","k":0,"\u006b":2}"#, "key k appears twice"),
    ] {
        assert_eq!(LoraAdapterManifest::from_slice("pkg", json.as_bytes()),
            Err(LoraRefusal::MalformedManifest { adapter: "pkg".into(), reason: reason.into() }));
    }
    let digest = "base_checkpoint_sha256 is not 64 lowercase hex characters";
    let alpha = "alpha is not a positive integer";
    for (field, value, reason) in [
        ("form", json!(null), "form is missing"),
        ("form", json!(false), "form is missing"),
        ("form", json!("other"), "form other is not runtime-lora-v1"),
        ("base_checkpoint_sha256", json!("abc"), digest),
        ("base_checkpoint_sha256", json!("A".repeat(64)), digest),
        ("alpha", json!(8.0), alpha), ("alpha", json!(8.5), alpha), ("alpha", json!(true), alpha),
        ("alpha", json!(-1), alpha), ("alpha", json!(0), alpha),
        ("tensors", json!([{}]), "tensors entry 0 is malformed"),
    ] {
        let mut manifest = LoraFixture::tiny().adapter;
        if value.is_null() { manifest.as_object_mut().unwrap().remove(field); } else { manifest[field] = value; }
        assert_eq!(LoraAdapterManifest::from_slice("pkg", manifest.to_string().as_bytes()),
            Err(LoraRefusal::MalformedManifest { adapter: "contact-v1".into(), reason: reason.into() }), "{manifest}");
    }
}
