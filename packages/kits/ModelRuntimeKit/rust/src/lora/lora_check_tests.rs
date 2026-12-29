// codechi:test zut
use serde_json::json;
use super::lora_fixture::LoraFixture;
use super::{LoraAdapterManifest, LoraBaseManifest, LoraRefusal, lora_check};

fn check(fixture: &LoraFixture) -> Result<(), LoraRefusal> {
    let base = LoraBaseManifest::from_slice(fixture.base.to_string().as_bytes()).unwrap();
    let adapter = LoraAdapterManifest::from_slice("pkg", fixture.adapter.to_string().as_bytes()).unwrap();
    lora_check(&adapter, &base)
}

#[test]
fn matching_adapter_requires_manifest_tensors_in_feed_order() {
    let mut fixture = LoraFixture::tiny();
    assert_eq!(check(&fixture), Ok(()));
    fixture.adapter["tensors"].as_array_mut().unwrap().reverse();
    assert_eq!(check(&fixture), Err(LoraRefusal::MalformedManifest {
        adapter: "contact-v1".into(), reason: "tensors are not in feed order".into(),
    }));
}

#[test]
fn first_mismatch_in_the_contract_order_is_refused() {
    let adapter = || "contact-v1".to_string();
    let first_a = || "layers.0.q_proj.a".to_string();
    let first_b = || "layers.0.q_proj.b".to_string();
    let rows: [(&str, fn(&mut LoraFixture), LoraRefusal); 8] = [
        ("checksum before projections", |fixture| {
            fixture.adapter["base_checkpoint_sha256"] = json!("2".repeat(64));
            fixture.adapter["projections"] = json!(["q_proj"]);
        }, LoraRefusal::BaseChecksumMismatch { adapter: adapter(), expected: "1".repeat(64), found: "2".repeat(64) }),
        ("projection order before names", |fixture| {
            fixture.adapter["projections"] = json!(["v_proj", "q_proj"]);
            fixture.adapter["tensors"][0]["name"] = json!("extra");
        }, LoraRefusal::ProjectionListMismatch { adapter: adapter(),
            expected: vec!["q_proj".into(), "v_proj".into()], found: vec!["v_proj".into(), "q_proj".into()] }),
        ("names before dtype", |fixture| {
            fixture.adapter["tensors"][1]["name"] = json!("z.extra");
            fixture.adapter["tensors"][0]["name"] = json!("a.extra");
            fixture.adapter["tensors"][2]["dtype"] = json!("float32");
        }, LoraRefusal::TensorNamesMismatch { adapter: adapter(), missing: vec![first_a(), first_b()],
            unexpected: vec!["a.extra".into(), "z.extra".into()] }),
        ("dtype before shape", |fixture| {
            fixture.adapter["tensors"][1]["dtype"] = json!("float32");
            fixture.adapter["tensors"][1]["shape"] = json!([9, 9]);
        }, LoraRefusal::UnsupportedDType { adapter: adapter(), tensor: first_b(), dtype: "float32".into() }),
        ("base dtype before adapter dtype", |fixture| {
            fixture.base["adapter_inputs"][0]["dtype"] = json!("int8");
            fixture.adapter["tensors"][0]["dtype"] = json!("float32");
        }, LoraRefusal::UnsupportedDType { adapter: adapter(), tensor: first_a(), dtype: "int8".into() }),
        ("shape before rank", |fixture| {
            fixture.adapter["rank"] = json!(3);
            fixture.adapter["tensors"][7]["shape"] = json!([4, 3]);
        }, LoraRefusal::ShapeMismatch { adapter: adapter(), tensor: "layers.1.v_proj.b".into(),
            expected: vec![4, 2], found: vec![4, 3] }),
        ("rank of A", |fixture| fixture.adapter["rank"] = json!(3),
            LoraRefusal::RankMismatch { adapter: adapter(), tensor: first_a(), rank: 3 }),
        ("rank of B", |fixture| {
            fixture.base["adapter_inputs"][1]["shape"] = json!([2, 4]);
            fixture.adapter["tensors"][1]["shape"] = json!([2, 4]);
        }, LoraRefusal::RankMismatch { adapter: adapter(), tensor: first_b(), rank: 2 }),
    ];
    for (case, break_fields, expected) in rows {
        let mut fixture = LoraFixture::tiny();
        break_fields(&mut fixture);
        let refusal = check(&fixture).unwrap_err();
        assert_eq!(refusal, expected, "{case}");
    }
}
