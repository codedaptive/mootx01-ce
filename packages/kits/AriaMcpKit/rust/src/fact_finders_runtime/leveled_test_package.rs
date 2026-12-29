//! `leveled_test_package`: `test_package` with a second factoid variant and a level map.
use super::{test_package, MEMBER_RECEIPT};
use sha2::{Digest, Sha256};
use std::path::Path;

/// `test_package` with a second factoid variant (Arctic, seed
/// `factoid_arctic`, cut byte 128) and a pinned `level-map.json` over `age`:
/// at 90 its bins cut (the GLiClass variant at 128, the Arctic one weak at
/// 128, no band); at 80 the Arctic variant strong at 120 with a band from 100.
#[cfg(test)]
pub(in crate::process_model_runtime) fn leveled_test_package(root: &Path) -> (std::path::PathBuf, String) {
    let (dir, digest) = test_package(root);
    let sha = |bytes: &[u8]| format!("{:x}", Sha256::digest(bytes));
    let mut router: serde_json::Value = serde_json::from_slice(&std::fs::read(dir.join("router_config.json")).unwrap()).unwrap();
    let factoid = &mut router["groups"]["factoid"];
    factoid["variants"] = serde_json::json!([{"id": "factoid_gliclass_plain", "model": "gliclass"}, {"id": "factoid_arctic_plain", "model": "arctic"}]);
    factoid["cut"]["factoid_arctic_plain"] = serde_json::json!({"age": {"byte": 128}});
    factoid["curves"]["L_table"]["factoid_arctic_plain"] = serde_json::json!({"age": (0..256).collect::<Vec<u16>>()});
    let router = serde_json::to_vec(&router).unwrap();
    std::fs::write(dir.join("router_config.json"), &router).unwrap();
    let level_map = br#"{"schema_version":1,"kinds":{"age":{"90":{"strong":"factoid_gliclass_plain","tA":128,"bA":0,"tB":{"factoid_arctic_plain":128}},"80":{"strong":"factoid_arctic_plain","tA":120,"bA":100,"tB":{"factoid_gliclass_plain":128}}}}}"#;
    std::fs::write(dir.join("level-map.json"), level_map).unwrap();
    let mut manifest: serde_json::Value = serde_json::from_slice(&std::fs::read(dir.join("selector_manifest.json")).unwrap()).unwrap();
    manifest["router_config_sha256"] = sha(&router).into();
    manifest["level_map_sha256"] = sha(level_map).into();
    manifest["finders"]["factoid"]["variants"]["factoid_arctic_plain"] = serde_json::json!(["factoid_arctic"]);
    std::fs::write(dir.join("selector_manifest.json"), serde_json::to_vec(&manifest).unwrap()).unwrap();
    let member = dir.join("factoid_arctic");
    std::fs::create_dir_all(&member).unwrap();
    let arctic = dir.join("fact_arctic");
    let mut member_manifest: serde_json::Value = serde_json::from_slice(&std::fs::read(arctic.join("member_manifest.json")).unwrap()).unwrap();
    member_manifest["heads"]["categories"]["labels"] = serde_json::json!(["age"]);
    std::fs::write(member.join("member_manifest.json"), serde_json::to_vec(&member_manifest).unwrap()).unwrap();
    for file in ["model.onnx", "model.onnx.data", "vocab.txt"] {
        std::fs::copy(arctic.join(file), member.join(file)).unwrap();
    }
    std::fs::write(member.join("export-receipt.json"), MEMBER_RECEIPT).unwrap();
    (dir, digest)
}
