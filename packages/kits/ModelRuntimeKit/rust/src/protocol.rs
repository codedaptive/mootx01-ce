//! The framed worker protocol the workers and `mootai` speak: a 4-byte
//! big-endian length, then one JSON envelope. One envelope serves the Tiny
//! worker (`extraction`, `shapedPrompt`), the classifier worker
//! (`classifierLoad`, `classify`, `generate`, `classifierUnload`) and the model
//! operations only `mootai` serves (`encode`, `score`, `health`); a request
//! selects exactly one operation, and a worker refuses the operations it does
//! not serve. `requestId` is the parent's exchange counter, echoed by the
//! child. The version is `PROTOCOL_VERSION` (6): a parent and a child of different
//! versions refuse each other (MODELRUNTIMEKIT_SPEC § The mootai wire). The
//! payloads another kit owns (`extraction`, `shapedPrompt`, `result`) cross as
//! `MootAIPayload`, their JSON text as that kit wrote it. Swift twin: `MootAIProtocol`.

mod mootai_payload;
mod mootai_payload_impl;
mod partial_eq_for_mootai_payload;
mod worker_request;
mod worker_request_impl;
mod worker_response;
mod worker_response_impl;
mod classifier_load;
mod classifier_label;
mod classifier_request;
mod generate_request;
mod generation_output;
mod classifier_unload;
mod classifier_score;
mod classifier_output;
mod encode_request;
mod encode_output;
mod score_request;
mod score_output;
mod health_request;
mod runtime_failure_name;
mod runtime_failure_named;
mod frame_fault;
mod frame_fault_impl;
mod read_frame;
mod read_frame_or_eof;
mod read_frame_or_fault;
mod write_frame;
#[cfg(test)]
mod tests;

pub use mootai_payload::*;
pub use worker_request::*;
pub use worker_response::*;
pub use classifier_load::*;
pub use classifier_label::*;
pub use classifier_request::*;
pub use generate_request::*;
pub use generation_output::*;
pub use classifier_unload::*;
pub use classifier_score::*;
pub use classifier_output::*;
pub use encode_request::*;
pub use encode_output::*;
pub use score_request::*;
pub use score_output::*;
pub use health_request::*;
pub use runtime_failure_name::*;
pub use runtime_failure_named::*;
pub use frame_fault::*;
pub use read_frame::*;
pub use read_frame_or_eof::*;
pub use read_frame_or_fault::*;
pub use write_frame::*;

/// The worker protocol version both ends speak.
pub const PROTOCOL_VERSION: u32 = 6;
/// The largest frame body either end reads or writes.
pub const MAXIMUM_FRAME_BYTES: usize = 16 * 1024 * 1024;
