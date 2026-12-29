use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs, path::{Path, PathBuf}};

fn read_json(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Tests/Conformance")
}

fn templates(root: &Path) -> (BTreeMap<String, String>, BTreeMap<String, Vec<String>>) {
    let mut hashes = BTreeMap::new();
    let mut labels: BTreeMap<String, Vec<String>> = BTreeMap::new();
    fs::create_dir(root.join("templates")).unwrap();
    for entry in fs::read_dir(fixture().join("template_projection_v2_templates")).unwrap() {
        let entry = entry.unwrap();
        let bytes = fs::read(entry.path()).unwrap();
        let template: Value = serde_json::from_slice(&bytes).unwrap();
        let name = entry.file_name().into_string().unwrap();
        hashes.insert(name.clone(), format!("{:x}", Sha256::digest(&bytes)));
        fs::write(root.join("templates").join(name), bytes).unwrap();
        labels.entry(template["shape"].as_str().unwrap().to_string()).or_default()
            .push(template["template"].as_str().unwrap().to_string());
    }
    for names in labels.values_mut() {
        names.sort();
    }
    (hashes, labels)
}

fn router(labels: &BTreeMap<String, Vec<String>>) -> Vec<u8> {
    let mut router = read_json(&fixture().join("kgf_router_config_v2.json"));
    for shape in ["fact", "factoid"] {
        let group = &mut router["groups"][shape];
        let variant = format!("{shape}_gliclass_plain");
        group["templates"] = json!(labels[shape]);
        group["variants"].as_array_mut().unwrap().retain(|v| v["id"] == variant);
        for value in group["trusted"].as_object_mut().unwrap().values_mut() {
            *value = json!(variant);
        }
        group["cut"].as_object_mut().unwrap().retain(|key, _| key == &variant);
        for key in ["ab", "L_table", "cut_at_floor_byte", "cut_at_target"] {
            group["curves"][key].as_object_mut().unwrap().retain(|key, _| key == &variant);
        }
        if shape == "fact" {
            group["trusted"]["pattern"] = json!(variant);
            group["trusted_is_group_best_too_few_gold"]["pattern"] =
                group["trusted_is_group_best_too_few_gold"]["assignment"].clone();
            group["cut"][&variant]["pattern"] = group["cut"][&variant]["assignment"].clone();
            for key in ["ab", "L_table", "cut_at_floor_byte", "cut_at_target"] {
                group["curves"][key][&variant]["pattern"] = group["curves"][key][&variant]["assignment"].clone();
            }
        }
    }
    serde_json::to_vec(&router).unwrap()
}

pub(super) fn package(member: &Path) -> (tempfile::TempDir, String, Vec<String>, bool) {
    let root = tempfile::tempdir().unwrap();
    let (hashes, labels) = templates(root.path());
    let identity: String = hashes.iter().map(|(name, hash)| format!("{name}\t{hash}\n")).collect();
    let router = router(&labels);
    fs::write(root.path().join("router_config.json"), &router).unwrap();
    let fixture = read_json(&fixture().join("kgf_finders_v2.json"));
    fs::write(root.path().join("vocab.txt"), fixture["package"]["vocab"].as_str().unwrap()).unwrap();
    let reference = read_json(&member.join("reference.json"));
    let member_labels: Vec<String> = serde_json::from_value(reference["labels"].clone()).unwrap();
    let texts: Vec<String> = serde_json::from_value(reference["label_texts"].clone()).unwrap();
    assert_eq!(member_labels.len(), texts.len());
    let texts: BTreeMap<_, _> = member_labels.iter().cloned().zip(texts).collect();
    let selected = if member_labels == labels["factoid"] { "factoid" } else { "fact" };
    let should_load = member_labels == labels[selected];
    let mut finders = serde_json::Map::new();
    let member_manifest = read_json(&member.join("member_manifest.json"));
    for shape in ["fact", "factoid"] {
        let variant = format!("{shape}_gliclass_plain");
        let seed = format!("{shape}_seed");
        let label_texts: BTreeMap<_, _> = labels[shape].iter().map(|label| {
            (label.clone(), texts.get(label).cloned().unwrap_or_else(|| format!("{label}: {label}")))
        }).collect();
        finders.insert(shape.into(), json!({"labels": labels[shape], "label_texts": label_texts, "variants": {variant: [seed]}}));
        let seed_dir = root.path().join(&seed);
        fs::create_dir(&seed_dir).unwrap();
        fs::copy(member.join("tokenizer.json"), seed_dir.join("tokenizer.json")).unwrap();
        for entry in fs::read_dir(member).unwrap() {
            let entry = entry.unwrap();
            let name = entry.file_name();
            if name == "model.onnx" || entry.path().extension().is_some_and(|ext| ext == "weights") {
                std::os::unix::fs::symlink(fs::canonicalize(entry.path()).unwrap(), seed_dir.join(name)).unwrap();
            }
        }
        if shape == selected {
            fs::copy(member.join("member_manifest.json"), seed_dir.join("member_manifest.json")).unwrap();
        } else {
            let mut manifest = member_manifest.clone();
            manifest["labels"] = json!(labels[shape]);
            manifest["max_labels"] = json!(labels[shape].len());
            fs::write(seed_dir.join("member_manifest.json"), serde_json::to_vec(&manifest).unwrap()).unwrap();
        }
    }
    let manifest = json!({
        "schema_version": 3, "architecture": "kgf-finders-v2", "span_budget": 510,
        "template_identity_format": "filename-tab-sha256-newline-v1",
        "template_files_sha256": hashes, "template_sha256": format!("{:x}", Sha256::digest(identity.as_bytes())),
        "router_config_sha256": format!("{:x}", Sha256::digest(&router)), "finders": finders
    });
    fs::write(root.path().join("selector_manifest.json"), serde_json::to_vec(&manifest).unwrap()).unwrap();
    (root, selected.into(), member_labels, should_load)
}
