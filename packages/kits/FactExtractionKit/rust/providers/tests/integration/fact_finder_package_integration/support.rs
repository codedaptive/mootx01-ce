use crate::onnx_member_keys::with_onnx_member_keys;
use fact_extraction_kit::FactFinderMember;
use model_runtime_kit::{ClassificationRequest, RuntimeClassification, RuntimeScore};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
    sync::{Arc, Mutex},
};

pub(super) fn conformance() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Tests/Conformance")
}

pub(crate) fn package_vector() -> Value {
    let vector: Value =
        serde_json::from_slice(&std::fs::read(conformance().join("kgf_finders_v2.json")).unwrap()).unwrap();
    vector["package"].clone()
}

/// Sets (or, with `None`, deletes) the value at `path` inside `object`.
fn edit(object: &mut Value, path: &[Value], value: Option<Value>) {
    let key = path[0].as_str().unwrap();
    if path.len() == 1 {
        match value {
            Some(value) => object[key] = value,
            None => {
                object.as_object_mut().unwrap().remove(key);
            }
        }
        return;
    }
    if object.get(key).is_none() {
        object[key] = json!({});
    }
    edit(&mut object[key], &path[1..], value);
}

pub(crate) fn package(edits: &[Value], runtime: &str) -> tempfile::TempDir {
    let vector = package_vector();
    let mut templates = vector["templates"].as_object().unwrap().clone();
    let mut manifest = vector["manifest"].clone();
    let mut members = vector["members"].as_object().unwrap().clone();
    let mut router = Some(vector["router"].as_str().unwrap().to_string());
    let mut manifest_text: Option<String> = None;
    let mut level_map: Option<String> = None;
    let mut member_files: BTreeMap<String, Option<String>> = BTreeMap::new();
    for member in members.values_mut() {
        if member.get("runtime").is_some() {
            member["runtime"] = json!(runtime);
            if runtime == "gliclass-onnx" {
                with_onnx_member_keys(member);
            }
        }
    }
    let mut removed = BTreeSet::new();
    for item in edits {
        let target = item["target"].as_str().unwrap();
        let path = item.get("path").and_then(Value::as_array).cloned().unwrap_or_default();
        let value = if item.get("delete") == Some(&Value::Bool(true)) { None } else { item.get("value").cloned() };
        if target == "manifest" {
            edit(&mut manifest, &path, value);
        } else if let Some(name) = target.strip_prefix("member:") {
            edit(members.get_mut(name).unwrap(), &path, value);
        } else if let Some(name) = target.strip_prefix("member_dir:") {
            removed.insert(name.to_string());
        } else if let Some(name) = target.strip_prefix("template:") {
            templates.insert(name.into(), value.unwrap());
        } else if target == "router" {
            router = value.map(|v| v.as_str().unwrap().to_string());
        } else if target == "manifest_text" {
            manifest_text = value.map(|v| v.as_str().unwrap().to_string());
        } else if target == "level_map" {
            level_map = value.map(|v| v.as_str().unwrap().to_string());
        } else if let Some(file) = target.strip_prefix("gliclass_member_file:") {
            member_files.insert(file.into(), value.map(|v| v.as_str().unwrap().to_string()));
        }
    }
    let root = tempfile::tempdir().unwrap();
    std::fs::create_dir(root.path().join("templates")).unwrap();
    for (name, text) in &templates {
        std::fs::write(root.path().join("templates").join(name), text.as_str().unwrap()).unwrap();
    }
    std::fs::write(root.path().join("vocab.txt"), vector["vocab"].as_str().unwrap()).unwrap();
    let manifest_bytes = manifest_text.map(String::into_bytes).unwrap_or_else(|| serde_json::to_vec(&manifest).unwrap());
    std::fs::write(root.path().join("selector_manifest.json"), manifest_bytes).unwrap();
    if let Some(router) = router {
        std::fs::write(root.path().join("router_config.json"), router).unwrap();
    }
    if let Some(level_map) = level_map {
        std::fs::write(root.path().join(fact_extraction_kit_providers::fact_finders::LEVEL_MAP_FILE), level_map).unwrap();
    }
    for (name, member) in &members {
        if removed.contains(name) {
            continue;
        }
        std::fs::create_dir(root.path().join(name)).unwrap();
        std::fs::write(root.path().join(name).join("member_manifest.json"), serde_json::to_vec(member).unwrap()).unwrap();
        if vector["members"][name]["architecture"] != "gliclass-finder-member-v1" {
            continue;
        }
        let files = vector["gliclass_member_files"].as_object().unwrap().iter()
            .map(|(file, text)| (file.as_str(), text.as_str().unwrap()))
            .chain([("model.onnx", "")]);
        for (file, text) in files {
            let text = member_files.get(&format!("{name}/{file}")).cloned().unwrap_or_else(|| Some(text.into()));
            if let Some(text) = text {
                std::fs::write(root.path().join(name).join(file), text).unwrap();
            }
        }
    }
    root
}

pub(super) type Seen = Arc<Mutex<Vec<(String, FactFinderMember, ClassificationRequest)>>>;
pub(super) type Table = BTreeMap<&'static str, BTreeMap<&'static str, BTreeMap<&'static str, f64>>>;

/// Answers each member request from fixed probabilities per span and records
/// it: `values[member][span text][template]`.
pub(crate) fn stub(values: Table, seen: Seen) -> FactFinderSelectorClassify {
    Arc::new(move |member: &str, kind: FactFinderMember, request: &ClassificationRequest| {
        seen.lock().unwrap().push((member.into(), kind, request.clone()));
        let table = &values[member][request.text.as_str()];
        let scores = request
            .labels
            .iter()
            .map(|label| {
                let template = if kind == FactFinderMember::Arctic {
                    serde_json::from_str::<(String, String)>(&label.id).unwrap().1
                } else {
                    label.id.clone()
                };
                RuntimeScore { label_id: label.id.clone(), value: table[template.as_str()] }
            })
            .collect::<Vec<_>>();
        Ok(RuntimeClassification { request_id: request.request_id, covered_labels: scores.len(), scores, truncated: false })
    })
}
type FactFinderSelectorClassify = Arc<fact_extraction_kit_providers::fact_finders::FinderClassify>;
