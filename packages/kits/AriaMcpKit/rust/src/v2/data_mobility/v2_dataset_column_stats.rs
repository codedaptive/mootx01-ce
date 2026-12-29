//! `V2DatasetColumnStats`: one column's dataset statistics.

use serving_lib::JsonValue;

#[derive(Debug, Clone, PartialEq)] pub struct V2DatasetColumnStats { pub count: u64, pub distinct_count: u64, pub null_count: u64, pub min: JsonValue, pub max: JsonValue }
