//! `judge_package`, a stub judge package fixture. Dev-only, not product API.

use std::path::{Path,PathBuf};
use serde_json::json;
use sha2::{Digest,Sha256};

/// A stub judge package over `template_sha256` whose table scores every
/// candidate `default_confidence`; two values give two package identities.
#[cfg(feature="arctic-selector")]
pub fn judge_package(root:&Path,name:&str,template_sha256:&str,default_confidence:f64)->PathBuf {
    let dir=root.join(name);
    std::fs::create_dir_all(&dir).unwrap();
    let table=serde_json::to_vec(&json!({"default_confidence":default_confidence,"entries":[]})).unwrap();
    std::fs::write(dir.join("stub_judge_table.json"),&table).unwrap();
    let manifest=json!({"schema_version":fact_extraction_kit_providers::JUDGE_MANIFEST_SCHEMA_VERSION,"architecture":"stub-judge-v1",
        "prompt_format":"judge-prompt-v1","template_sha256":template_sha256,
        "files_sha256":{"stub_judge_table.json":format!("{:x}",Sha256::digest(&table))}});
    std::fs::write(dir.join("judge_manifest.json"),serde_json::to_vec(&manifest).unwrap()).unwrap();
    dir
}
