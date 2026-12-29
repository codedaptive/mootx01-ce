//! `MemoryListProjection`: the public JSON object of one listed memory.

use serde_json::{Map, Value};

pub type MemoryListProjection = Map<String, Value>;
