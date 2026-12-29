// codechi:test zut
use super::{LoraAdapter, LoraBaseManifest, LoraRefusal, lora_feed, lora_fixture::LoraFixture, lora_zero_adapter};

#[test]
fn feed_checks_step_names_then_order_then_shapes() {
    let fixture = LoraFixture::tiny();
    let base = LoraBaseManifest::from_slice(fixture.base.to_string().as_bytes()).unwrap();
    let zero = lora_zero_adapter(&base);
    assert_eq!(lora_feed(&zero, &base, &["tokens"]).unwrap().len(), 8);
    let mut adapter = LoraAdapter { adapter_id: "x".into(), tensors: fixture.tensors, ..zero };
    let feed = lora_feed(&adapter, &base, &[]).unwrap();
    assert_eq!(feed.iter().map(|t| t.bits[0]).collect::<Vec<_>>(),
        [0x3c00, 0x3c01, 0x3c02, 0x3c03, 0x3c04, 0x3c05, 0x3c06, 0x3c07]);
    adapter.tensors[0].shape = vec![9];
    assert_eq!(lora_feed(&adapter, &base, &[]), Err(LoraRefusal::ShapeMismatch {
        adapter: "x".into(), tensor: "layers.0.q_proj.a".into(), expected: vec![2, 3], found: vec![9],
    }));
    adapter.tensors.swap(0, 1);
    assert_eq!(lora_feed(&adapter, &base, &[]), Err(LoraRefusal::MalformedManifest {
        adapter: "x".into(), reason: "tensors are not in feed order".into(),
    }));
    adapter.tensors[0].name = "z".into();
    adapter.tensors[1].name = "a".into();
    assert_eq!(lora_feed(&adapter, &base, &[]), Err(LoraRefusal::TensorNamesMismatch {
        adapter: "x".into(), missing: vec!["layers.0.q_proj.a".into(), "layers.0.q_proj.b".into()],
        unexpected: vec!["a".into(), "z".into()],
    }));
    assert_eq!(lora_feed(&adapter, &base, &["tokens", "layers.0.q_proj.b", "layers.0.q_proj.a"]),
        Err(LoraRefusal::AdapterInputInStep { input: "layers.0.q_proj.b".into() }));
}
