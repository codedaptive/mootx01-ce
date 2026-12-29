// codechi:test zut
use serde_json::{Value, json};
use super::lora_fixture::LoraFixture;
use super::{LoraBaseManifest, LoraInputSpec, LoraRefusal, LoraRole};

fn input(name: &str, layer: usize,projection: &str, role: LoraRole, shape: [usize; 2]) -> LoraInputSpec {
    LoraInputSpec { name: name.into(), layer, projection: projection.into(), role, shape: shape.to_vec(),
        dtype: "float16".into() }
}

#[test]
fn base_manifest_keeps_the_array_order_as_the_feed_order() {
    let json = format!(r#"{{"checkpoint_sha256":"{}","adapter_inputs":[
        {{"name":"layers.1.v_proj.b","layer":1,"projection":"v_proj","role":"B","shape":[16,4],"dtype":"float16"}},
        {{"name":"layers.0.q_proj.a","layer":0,"projection":"q_proj","role":"A","shape":[4,8],"dtype":"float16"}},
        {{"name":"layers.0.v_proj.a","layer":0,"projection":"v_proj","role":"A","shape":[4,8],"dtype":"float16"}}
    ]}}"#, "0a".repeat(32));
    let manifest = LoraBaseManifest::from_slice(json.as_bytes()).unwrap();
    assert_eq!(manifest, LoraBaseManifest {
        checkpoint_sha256: "0a".repeat(32),
        adapter_inputs: vec![
            input("layers.1.v_proj.b", 1, "v_proj", LoraRole::B, [16, 4]),
            input("layers.0.q_proj.a", 0, "q_proj", LoraRole::A, [4, 8]),
            input("layers.0.v_proj.a", 0, "v_proj", LoraRole::A, [4, 8]),
        ],
    });
    assert_eq!(manifest.projections(), ["v_proj", "q_proj"]);
}

#[test]
fn malformed_base_manifest_is_refused() {
    let rows: [(&str, fn(&mut Value)); 15] = [
        ("negative layer", |base| base["adapter_inputs"][0]["layer"] = json!(-1)),
        ("not an object", |base| *base = json!([])),
        ("no checkpoint", |base| { base.as_object_mut().unwrap().remove("checkpoint_sha256"); }),
        ("short checkpoint", |base| base["checkpoint_sha256"] = json!("1".repeat(63))),
        ("uppercase checkpoint", |base| base["checkpoint_sha256"] = json!("A".repeat(64))),
        ("no inputs key", |base| { base.as_object_mut().unwrap().remove("adapter_inputs"); }),
        ("empty inputs", |base| base["adapter_inputs"] = json!([])),
        ("duplicate name", |base| base["adapter_inputs"][1]["name"] = json!("layers.0.q_proj.a")),
        ("role", |base| base["adapter_inputs"][0]["role"] = json!("C")),
        ("layer type", |base| base["adapter_inputs"][0]["layer"] = json!("0")),
        ("empty shape", |base| base["adapter_inputs"][0]["shape"] = json!([])),
        ("zero dimension", |base| base["adapter_inputs"][0]["shape"] = json!([2, 0])),
        ("negative dimension", |base| base["adapter_inputs"][0]["shape"] = json!([2, -3])),
        ("float dimension", |base| base["adapter_inputs"][0]["shape"] = json!([2.0, 3])),
        ("dtype type", |base| base["adapter_inputs"][0]["dtype"] = json!(16)),
    ];
    for (case, break_field) in rows {
        let mut base = LoraFixture::tiny().base;
        break_field(&mut base);
        let read = LoraBaseManifest::from_slice(base.to_string().as_bytes());
        assert!(matches!(read, Err(LoraRefusal::MalformedBaseManifest { .. })), "{case}: {read:?}");
    }
    assert!(matches!(LoraBaseManifest::from_slice(b"{"), Err(LoraRefusal::MalformedBaseManifest { .. })));
}

#[test]
fn base_manifest_refuses_duplicate_keys_and_oversized_inputs() {
    assert_eq!(LoraBaseManifest::from_slice(br#"{"a":[{"k":1,"k":2}]}"#),
        Err(LoraRefusal::MalformedBaseManifest { reason: "key k appears twice".into() }));
    for shape in [json!([4611686018427387904_i64, 4]), json!([4611686018427387904_i64])] {
        let mut base = LoraFixture::tiny().base;
        base["adapter_inputs"][1]["shape"] = shape;
        assert_eq!(LoraBaseManifest::from_slice(base.to_string().as_bytes()),
            Err(LoraRefusal::MalformedBaseManifest { reason: "adapter_inputs entry 1 is malformed".into() }));
    }
}
