//! The wire bodies of a shaped (raw-template) request and its answer, inside the runtime's structured generation.

#[derive(serde::Serialize)]
#[serde(rename_all="camelCase")]
pub(super) struct RawTemplateEnvelope<'a> { pub(super) prompt:&'a str, pub(super) maximum_input_tokens:usize,
    pub(super) maximum_chunks:usize, pub(super) maximum_facts:usize, pub(super) deadline_unix_milliseconds:Option<i64> }
#[derive(serde::Serialize,serde::Deserialize)]
#[serde(rename_all="camelCase")]
pub(super) struct RawTemplateOutput { pub(super) raw_output:String }
#[derive(serde::Deserialize)]
#[serde(rename_all="camelCase")]
pub(super) struct RawTemplateEnvelopeOwned { pub(super) prompt:String, pub(super) maximum_input_tokens:usize,
    pub(super) maximum_chunks:usize, pub(super) maximum_facts:usize, pub(super) deadline_unix_milliseconds:Option<i64> }
