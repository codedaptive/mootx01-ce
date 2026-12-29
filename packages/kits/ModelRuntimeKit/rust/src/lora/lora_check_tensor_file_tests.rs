// codechi:test zut
use serde_json::json;
use super::lora_fixture::LoraFixture;
use super::{LoraAdapterManifest, LoraRefusal, LoraTensorFile, lora_check_tensor_file};

#[test]
fn tensor_file_matches_manifest_in_contract_order() {
    let missing = || Err(LoraRefusal::TensorNamesMismatch {
        adapter: "contact-v1".into(), missing: vec!["layers.0.q_proj.b".into()], unexpected: vec![],
    });
    let dtype = || Err(LoraRefusal::UnsupportedDType {
        adapter: "contact-v1".into(), tensor: "layers.0.q_proj.a".into(), dtype: "float32".into(),
    });
    let shape = || Err(LoraRefusal::ShapeMismatch {
        adapter: "contact-v1".into(), tensor: "layers.0.q_proj.b".into(), expected: vec![4, 2], found: vec![2, 4],
    });
    type Row = (&'static str, fn(&mut LoraFixture), Result<(), LoraRefusal>);
    let rows: [Row; 8] = [
        ("matching file", |_| {}, Ok(())),
        ("missing name", |f| { f.tensors.remove(1); }, missing()),
        ("unexpected name", |f| {
            let mut extra = f.tensors[0].clone();
            extra.name = "extra".into();
            f.tensors.push(extra);
        }, Err(LoraRefusal::TensorNamesMismatch {
            adapter: "contact-v1".into(), missing: vec![], unexpected: vec!["extra".into()],
        })),
        ("manifest dtype", |f| f.adapter["tensors"][0]["dtype"] = json!("float32"), dtype()),
        ("file shape", |f| f.tensors[1].shape = vec![2, 4], shape()),
        ("names before dtype", |f| {
            f.tensors.remove(1);
            f.adapter["tensors"][0]["dtype"] = json!("float32");
        }, missing()),
        ("dtype before same tensor shape", |f| {
            f.adapter["tensors"][0]["dtype"] = json!("float32");
            f.tensors[0].shape = vec![3, 2];
        }, dtype()),
        ("first manifest shape before next dtype", |f| {
            f.adapter["tensors"][0]["dtype"] = json!("float32");
            f.adapter["tensors"].as_array_mut().unwrap().swap(0, 1);
            f.tensors[1].shape = vec![2, 4];
        }, shape()),
    ];
    for (case, mutate, expected) in rows {
        let mut fixture = LoraFixture::tiny();
        mutate(&mut fixture);
        let manifest = LoraAdapterManifest::from_slice("pkg", fixture.adapter.to_string().as_bytes()).expect(case);
        let file = LoraTensorFile::from_slice("contact-v1", &fixture.tensor_file()).expect(case);
        assert_eq!(lora_check_tensor_file(&manifest, &file), expected, "{case}");
    }
}
