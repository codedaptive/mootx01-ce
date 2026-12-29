use std::collections::BTreeSet;
use serde_json::{Map, Value};
use crate::{json_integer_literal, parse_first_wins_json};
use crate::is_digest::is_digest;
use super::{json_duplicate_key, LoraRefusal, LoraTensorSpec};

pub const LORA_MANIFEST_FORM: &str = "runtime-lora-v1";
pub(super) const FILE_NAME: &str = "adapter-manifest.json";

#[derive(Clone, Debug, PartialEq)]
pub struct LoraAdapterManifest {
    pub adapter_id: String,
    pub base_checkpoint_sha256: String,
    pub rank: u32,
    pub alpha: f64,
    pub projections: Vec<String>,
    pub tensors: Vec<LoraTensorSpec>,
    pub templates: Vec<String>,
}

impl LoraAdapterManifest {
    pub fn from_slice(package: &str, bytes: &[u8]) -> Result<Self, LoraRefusal> {
        let malformed = |adapter: &str, reason: &str| LoraRefusal::MalformedManifest {
            adapter: adapter.into(), reason: reason.into(),
        };
        let root = parse_first_wins_json(bytes)
            .ok_or_else(|| malformed(package, "not a JSON object"))?;
        let object = root.as_object()
            .ok_or_else(|| malformed(package, "not a JSON object"))?;
        if let Some(key) = json_duplicate_key(bytes) {
            return Err(malformed(package, &format!("key {key} appears twice")));
        }
        let adapter_id = object.get("adapter_id").and_then(Value::as_str).filter(|id| !id.is_empty())
            .ok_or_else(|| LoraRefusal::MissingAdapterId { package: package.into() })?;
        parse_fields(adapter_id, object).map_err(|reason| malformed(adapter_id, &reason))
    }
}

fn parse_fields(adapter_id: &str, object: &Map<String, Value>) -> Result<LoraAdapterManifest, String> {
    let form = object.get("form").and_then(Value::as_str).ok_or("form is missing")?;
    if form != LORA_MANIFEST_FORM { return Err(format!("form {form} is not {LORA_MANIFEST_FORM}")); }
    let base_checkpoint_sha256 = object.get("base_checkpoint_sha256").and_then(Value::as_str)
        .filter(|value| is_digest(value)).ok_or("base_checkpoint_sha256 is not 64 lowercase hex characters")?;
    let rank = json_integer_literal(object.get("rank")).and_then(|rank| u32::try_from(rank).ok())
        .filter(|rank| *rank > 0).ok_or("rank is not a positive integer")?;
    let alpha = object.get("alpha").filter(|v| json_integer_literal(Some(v)).is_some_and(|n| n > 0))
        .and_then(Value::as_f64).ok_or("alpha is not a positive integer")?;
    let projections = strings(object.get("projections")).ok_or("projections is not an array of strings")?;
    let entries = object.get("tensors").and_then(Value::as_array).ok_or("tensors is not an array")?;
    let mut names = BTreeSet::new();
    let mut tensors = Vec::with_capacity(entries.len());
    for (index, entry) in entries.iter().enumerate() {
        let tensor = parse_tensor(entry).ok_or_else(|| format!("tensors entry {index} is malformed"))?;
        if !names.insert(tensor.name.clone()) { return Err(format!("tensors lists {} twice", tensor.name)); }
        tensors.push(tensor);
    }
    let templates = strings(object.get("templates")).ok_or("templates is not an array of strings")?;
    Ok(LoraAdapterManifest {
        adapter_id: adapter_id.into(), base_checkpoint_sha256: base_checkpoint_sha256.into(),
        rank, alpha, projections, tensors, templates,
    })
}

fn strings(value: Option<&Value>) -> Option<Vec<String>> {
    value?.as_array()?.iter().map(|item| item.as_str().map(str::to_string)).collect()
}

fn parse_tensor(entry: &Value) -> Option<LoraTensorSpec> {
    let text = |key: &str| entry.get(key).and_then(Value::as_str);
    Some(LoraTensorSpec {
        name: text("name")?.into(),
        shape: LoraTensorSpec::shape_from_json(entry.get("shape"))?,
        dtype: text("dtype")?.into(),
    })
}
