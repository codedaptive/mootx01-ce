//! `FIXTURE_DIGEST`: the digest of the community-1.1 contract's fixture
//! bundle, recomputed from the files and read from fixture-bundle.sha256.
//!
//! Integration group: it reads the contract folder from disk.

use mootx01_cli::test_support::community::root;
use mootx01_cli::community::contract::FIXTURE_DIGEST;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fs;

fn canonical(value: &Value) -> String {
    match value {
        Value::Object(map) => {
            let mut keys: Vec<_> = map.keys().collect();
            keys.sort();
            let fields: Vec<_> = keys.into_iter().map(|k| {
                format!("{}:{}", serde_json::to_string(k).unwrap(), canonical(&map[k]))
            }).collect();
            format!("{{{}}}", fields.join(","))
        }
        Value::Array(items) => format!("[{}]", items.iter().map(canonical).collect::<Vec<_>>().join(",")),
        _ => serde_json::to_string(value).unwrap(),
    }
}

#[test]
fn a1b_ct1_fixture_bundle_digest() {
    let root = root();
    let mut files: Vec<_> = fs::read_dir(root.join("fixtures")).unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.ends_with(".json"))
        .map(|name| format!("fixtures/{name}"))
        .collect();
    files.sort();
    files.insert(0, "contract.json".into());
    let mut hash = Sha256::new();
    for path in files {
        let value: Value = serde_json::from_slice(&fs::read(root.join(&path)).unwrap()).unwrap();
        hash.update(path.as_bytes());
        hash.update(b"\n");
        hash.update(canonical(&value).as_bytes());
        hash.update(b"\n");
    }
    let digest = format!("{:x}", hash.finalize());
    assert_eq!(digest, FIXTURE_DIGEST);
    assert_eq!(digest, fs::read_to_string(root.join("fixture-bundle.sha256")).unwrap().trim());
}
