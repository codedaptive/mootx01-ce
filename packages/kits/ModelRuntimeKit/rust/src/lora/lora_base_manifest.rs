use std::collections::BTreeSet;
use serde_json::Value;
use crate::is_digest::is_digest;
use crate::{json_integer_literal, parse_first_wins_json};
use super::{json_duplicate_key, lora_element_count, LoraInputSpec, LoraRefusal, LoraRole, LoraTensorSpec};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoraBaseManifest { pub checkpoint_sha256: String, pub adapter_inputs: Vec<LoraInputSpec> }

impl LoraBaseManifest {
    pub fn from_slice(bytes: &[u8]) -> Result<Self, LoraRefusal> {
        parse(bytes).map_err(|reason| LoraRefusal::MalformedBaseManifest { reason })
    }

    pub fn projections(&self) -> Vec<String> {
        let mut projections: Vec<String> = Vec::new();
        for input in &self.adapter_inputs {
            if !projections.contains(&input.projection) { projections.push(input.projection.clone()); }
        }
        projections
    }
}

fn parse(bytes: &[u8]) -> Result<LoraBaseManifest, String> {
    if let Some(key) = json_duplicate_key(bytes) { return Err(format!("key {key} appears twice")); }
    let root = parse_first_wins_json(bytes).ok_or("not a JSON object")?;
    let object = root.as_object().ok_or("not a JSON object")?;
    let checkpoint_sha256 = object.get("checkpoint_sha256").and_then(Value::as_str)
        .filter(|value| is_digest(value)).ok_or("checkpoint_sha256 is not 64 lowercase hex characters")?;
    let entries = object.get("adapter_inputs").and_then(Value::as_array)
        .filter(|entries| !entries.is_empty()).ok_or("adapter_inputs is not a non-empty array")?;
    let mut names = BTreeSet::new();
    let mut adapter_inputs = Vec::with_capacity(entries.len());
    for (index, entry) in entries.iter().enumerate() {
        let input = parse_input(entry).ok_or_else(|| format!("adapter_inputs entry {index} is malformed"))?;
        if !names.insert(input.name.clone()) { return Err(format!("adapter_inputs lists {} twice", input.name)); }
        adapter_inputs.push(input);
    }
    Ok(LoraBaseManifest { checkpoint_sha256: checkpoint_sha256.into(), adapter_inputs })
}

fn parse_input(entry: &Value) -> Option<LoraInputSpec> {
    let text = |key: &str| entry.get(key).and_then(Value::as_str);
    let shape = LoraTensorSpec::shape_from_json(entry.get("shape"))
        .filter(|shape| !shape.is_empty() && !shape.contains(&0))?;
    isize::try_from(lora_element_count(&shape)?.checked_mul(2)?).ok()?;
    Some(LoraInputSpec {
        name: text("name")?.into(),
        layer: usize::try_from(json_integer_literal(entry.get("layer"))?).ok()?,
        projection: text("projection")?.into(),
        role: match text("role")? {
            "A" => LoraRole::A,
            "B" => LoraRole::B,
            _ => return None,
        },
        shape,
        dtype: text("dtype")?.into(),
    })
}
