//! Typed v2 transcript recall boundary.  It calls CognitionKit's specialised
//! recipe directly and never reparses a rendered result.

mod admit_transcript_matches;
mod backend_unavailable;
mod execute;
mod project_success;
mod transcript_recall_tool;
mod v2_transcript_recall_request;
mod v2_transcript_recall_request_impl;

pub use execute::execute;
pub use project_success::project_success;
pub use transcript_recall_tool::TRANSCRIPT_RECALL_TOOL;
pub use v2_transcript_recall_request::V2TranscriptRecallRequest;
