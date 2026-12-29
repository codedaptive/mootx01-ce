// preferred_worker/record_revision_json.rs — the PackedHLC serde adapter for record revisions
// on the estate wire.

use convergence_kit::PackedHLC;
use queuekit::HLC;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

pub fn serialize<S: Serializer>(value: &HLC, serializer: S) -> Result<S::Ok, S::Error> {
    PackedHLC::from(*value).serialize(serializer)
}
pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<HLC, D::Error> {
    PackedHLC::deserialize(deserializer).map(HLC::from)
}
pub fn bytes(value: HLC) -> Result<Vec<u8>, String> {
    serde_json::to_vec(&PackedHLC::from(value)).map_err(|error| error.to_string())
}
