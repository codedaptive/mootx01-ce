use std::collections::BTreeMap;
use serde_json::Value;
use crate::{json_integer_literal, parse_first_wins_json};
use super::{json_duplicate_key, lora_element_count, LoraRefusal, LoraTensor, LoraTensorSpec};

const MAXIMUM_HEADER_BYTES: u64 = 16 << 20;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoraTensorFile { pub tensors: BTreeMap<String, LoraTensor> }

impl LoraTensorFile {
    pub fn from_slice(adapter: &str, bytes: &[u8]) -> Result<Self, LoraRefusal> {
        let malformed = |reason: &str| malformed(adapter, reason);
        let (length, rest) = bytes.split_first_chunk::<8>()
            .ok_or_else(|| malformed("shorter than 8 bytes"))?;
        let length = u64::from_le_bytes(*length);
        let bounds = || malformed(&format!("header length {length} is out of bounds"));
        let (header, data) = usize::try_from(length).ok().filter(|_| length <= MAXIMUM_HEADER_BYTES)
            .and_then(|size| rest.split_at_checked(size)).ok_or_else(bounds)?;
        if let Some(key) = json_duplicate_key(header) {
            return Err(malformed(&format!("key {key} appears twice")));
        }
        let root = parse_first_wins_json(header);
        let entries: BTreeMap<&String, &Value> = root.as_ref().and_then(Value::as_object)
            .ok_or_else(|| malformed("header is not a JSON object"))?
            .iter().filter(|(name, _)| *name != "__metadata__").collect();
        let mut tensors = BTreeMap::new();
        for (name, entry) in entries { tensors.insert(name.clone(), read_tensor(adapter, name, entry, data)?); }
        Ok(Self { tensors })
    }
}

fn read_tensor(adapter: &str, name: &str, entry: &Value, data: &[u8]) -> Result<LoraTensor, LoraRefusal> {
    let (dtype, shape, [begin, end]) = parse_entry(entry)
        .ok_or_else(|| malformed(adapter, &format!("header entry {name} is malformed")))?;
    let region = data.get(begin..end)
        .ok_or_else(|| malformed(adapter, &format!("data_offsets of {name} are out of bounds")))?;
    if dtype != "F16" {
        return Err(LoraRefusal::UnsupportedDType { adapter: adapter.into(), tensor: name.into(), dtype: dtype.into() });
    }
    if lora_element_count(&shape).and_then(|count| count.checked_mul(2)) != Some(region.len()) {
        return Err(LoraRefusal::TensorSizeMismatch { adapter: adapter.into(), tensor: name.into() });
    }
    let bits = region.chunks_exact(2).map(|pair| u16::from_le_bytes([pair[0], pair[1]])).collect();
    Ok(LoraTensor { name: name.into(), shape, bits })
}

fn parse_entry(entry: &Value) -> Option<(&str, Vec<usize>, [usize; 2])> {
    let [begin, end] = entry.get("data_offsets")?.as_array()?.as_slice() else { return None };
    let offset = |value: &Value| usize::try_from(json_integer_literal(Some(value))?).ok();
    Some((entry.get("dtype")?.as_str()?, LoraTensorSpec::shape_from_json(entry.get("shape"))?,
        [offset(begin)?, offset(end)?]))
}

fn malformed(adapter: &str, reason: &str) -> LoraRefusal {
    LoraRefusal::MalformedTensorFile { adapter: adapter.into(), reason: reason.into() }
}
