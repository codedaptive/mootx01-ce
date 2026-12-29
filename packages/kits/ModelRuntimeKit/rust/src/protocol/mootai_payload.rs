use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

/// A payload another kit owns (the fact chain's extraction request, shaped
/// prompt and result), carried as its JSON text exactly as that kit wrote it,
/// so the envelope's bytes on the pipe do not change. Two payloads are equal
/// when their texts are. Swift twin: `MootAIPayload`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(transparent)]
pub struct MootAIPayload(pub(super) Box<RawValue>);
