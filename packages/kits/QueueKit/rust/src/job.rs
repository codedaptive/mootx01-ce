// Wire format and supporting types (QUEUEKIT_SPEC § 2; shapes in
// QUEUEKIT_INTERFACE § 2).
//
// The substrate HLC type is consumed from substrate-lib; its field names match
// this kit's snake_case wire format (QUEUEKIT_INTERFACE § 2 `WireFormat`).
// QueueKit's hand-built JSON encoder (hlc_value) writes the spec's
// snake_case keys rather than substrate-lib's default camelCase Codable shape,
// so the wire format here is intentionally distinct from substrate-lib's
// canonical wire format. Byte-identity is checked
// by tests/conformance.rs against shared fixtures.

pub use substrate_types::hlc::HLC;

mod job_id;
mod stream_id;
mod session_id;
mod tool_name;
mod tool_name_impl;
mod observation_status;
mod observation_status_impl;
mod artifact_ref;
mod artifact_ref_impl;
mod codable_value;
mod job;
mod signal_file;

// -------------------------------------------------------------
// base64url, no padding (RFC 4648 §5)
// -------------------------------------------------------------

mod base64url_encode;
mod base64url_decode;

mod hlc_key;
mod sortable_hlc;
mod filename_for_job;

// -------------------------------------------------------------
// JSON encoding (SPEC C-7)
//
// We assemble a serde_json::Map manually and serialise with sorted
// keys (alphabetical) so the output is byte-identical to the shared fixtures.
// -------------------------------------------------------------

mod hlc_value;
mod sort_map_alpha;
mod encode_job;
mod encode_signal;
mod decode_job;

pub use artifact_ref::ArtifactRef;
pub use base64url_decode::base64url_decode;
pub use base64url_encode::base64url_encode;
pub use codable_value::CodableValue;
pub use decode_job::decode_job;
pub use encode_job::encode_job;
pub use encode_signal::encode_signal;
pub use filename_for_job::filename_for_job;
pub use job::Job;
pub use job_id::JobId;
pub use observation_status::ObservationStatus;
pub use session_id::SessionId;
pub use signal_file::SignalFile;
pub use sortable_hlc::sortable_hlc;
pub use stream_id::StreamId;
pub use tool_name::ToolName;
pub(crate) use hlc_key::hlc_key;
use hlc_value::hlc_value;
use sort_map_alpha::sort_map_alpha;

#[cfg(test)]
mod extension_refusal_tests;
