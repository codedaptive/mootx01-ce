// test_support.rs: the estate_clock tests' shared setup: the clock and probe builders and the clock-vector decoder.

use super::*;
use crate::chunk::Chunk;
use serde::Deserialize;
use std::collections::BTreeMap;

pub(super) fn clock() -> EstateClocks {
    EstateClocks { chunk: Mutex::new(ChunkClock { seed: None, generator: None, pending_floor: None }), queue: Mutex::new(HLCGenerator::new(1)) }
}
pub(super) fn probe() -> Chunk {
    Chunk::content_addressed("probe", 0, 1, "x", HLC::new(0, 0, 1), BTreeMap::new())
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Seed { pub(super) physical: i64, pub(super) logical: i32 }
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Repeat { pub(super) now: i64, pub(super) count: usize }

// Missing optional fields are allowed, but explicit null is not a send
// input or expectation. Only seed uses null to name an empty estate.
fn present<'de, D, T>(decoder: D) -> Result<Option<T>, D::Error>
where D: serde::Deserializer<'de>, T: Deserialize<'de> {
    T::deserialize(decoder).map(Some)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Case {
    pub(super) name: String,
    pub(super) seed: Option<Seed>,
    #[serde(default, deserialize_with = "present")] pub(super) sends: Option<Vec<i64>>,
    #[serde(default)] pub(super) empty_calls: Vec<i64>,
    #[serde(default, deserialize_with = "present")] pub(super) expected: Option<Vec<[i64; 3]>>,
    #[serde(default, deserialize_with = "present")] pub(super) send_repeat: Option<Repeat>,
    #[serde(default, deserialize_with = "present")] pub(super) expected_tail: Option<Vec<[i64; 3]>>,
    #[serde(default)] pub(super) all_packed_distinct: bool,
    // The refusal the first send raises; only "counter_exhausted" is defined. A refused case
    // carries `expected: []` and no tail. Explicit null is not a refusal, so the key is present or absent.
    #[serde(default, deserialize_with = "present")] pub(super) expected_refusal: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Vectors {
    schema: String,
    #[serde(rename = "description")] _description: String,
    node_id: i32,
    max_logical: i32,
    pub(super) cases: Vec<Case>,
    pub(super) seed_selection: Vec<SeedCase>,
}

// A required key whose null value is meaningful (no seed): missing is an error.
fn nullable<'de, D, T>(decoder: D) -> Result<Option<T>, D::Error>
where D: serde::Deserializer<'de>, T: Deserialize<'de> {
    Option::<T>::deserialize(decoder)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SeedCase {
    pub(super) name: String,
    pub(super) rows: Vec<(i64, i32)>,
    #[serde(deserialize_with = "nullable")] pub(super) expected: Option<(i64, i32)>,
}

pub(super) fn decode_vectors(data: &str) -> Result<Vectors, String> {
    let vectors: Vectors = serde_json::from_str(data).map_err(|error| error.to_string())?;
    if vectors.schema != "chunk_clock_vectors_v2" || vectors.node_id != 1
        || vectors.max_logical != 65535 {
        return Err("unsupported clock vector metadata".into());
    }
    if vectors.cases.is_empty() { return Err("clock vectors need at least one case".into()); }
    for case in &vectors.cases {
        if case.name.trim().is_empty() { return Err("case needs a name".into()); }
        // A seed is the stored (physical, logical) used as it is. Its logical count is not
        // bounded by the packed field: a stored row may hold any non-negative i32.
        if let Some(seed) = &case.seed {
            if seed.physical < 0 || seed.logical < 0 {
                return Err(format!("{}: seed outside the clock domain", case.name));
            }
        }
        // Keep input modes exclusive: neither port may silently ignore or
        // append a sends list when the same case supplies send_repeat.
        let count = match (&case.sends, &case.send_repeat) {
            (Some(sends), None) => sends.len(),
            (None, Some(repeat)) => repeat.count,
            _ => return Err(format!("{}: needs exactly one send input", case.name)),
        };
        if count == 0 { return Err(format!("{}: needs nonempty sends", case.name)); }
        if let Some(refusal) = &case.expected_refusal {
            // A refused case names the error its first send raises. It has no stamps:
            // the expected list is empty and no tail follows it.
            if refusal != "counter_exhausted" {
                return Err(format!("{}: unknown refusal {refusal}", case.name));
            }
            if !matches!(&case.expected, Some(expected) if expected.is_empty()) || case.expected_tail.is_some() {
                return Err(format!("{}: a refusal needs an empty expected list and no tail", case.name));
            }
            continue;
        }
        if case.expected.is_none() && case.expected_tail.is_none() {
            return Err(format!("{}: needs an expected sequence or tail", case.name));
        }
        if let Some(expected) = &case.expected {
            if expected.len() != count { return Err(format!("{}: expected sequence must cover every send", case.name)); }
        }
        if let Some(tail) = &case.expected_tail {
            if tail.is_empty() || tail.len() > count { return Err(format!("{}: expected tail must be nonempty and bounded by sends", case.name)); }
        }
        for triple in case.expected.iter().chain(&case.expected_tail).flatten() {
            if triple[0] < 0 || !(0..=65535).contains(&triple[1]) || triple[2] != 1 {
                return Err(format!("{}: expected stamp outside the clock domain", case.name));
            }
        }
    }
    // Rows may hold out-of-domain values (they test dropping and clamping); an expected
    // seed may not be negative. A null expectation still asserts: the estate is empty.
    if vectors.seed_selection.is_empty() { return Err("seed selection needs at least one case".into()); }
    for case in &vectors.seed_selection {
        if case.name.trim().is_empty() { return Err("seed selection case needs a name".into()); }
        if let Some((physical, logical)) = case.expected {
            if physical < 0 || logical < 0 {
                return Err(format!("{}: expected seed outside the clock domain", case.name));
            }
        }
    }
    Ok(vectors)
}
