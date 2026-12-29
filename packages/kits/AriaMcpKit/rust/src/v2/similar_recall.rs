//! Typed v2 similar recall boundary: the paraphrase door.  It calls
//! CognitionKit's similar-recall recipe directly and never passes through a
//! tool runner or reparses a rendered result.

mod execute;
mod project_success;
mod similar_recall_limits;
mod similar_recall_tool;
mod v2_similar_recall_request;
mod v2_similar_recall_request_impl;

pub use execute::execute;
pub use project_success::project_success;
pub use similar_recall_limits::{SIMILAR_RECALL_DEFAULT_LIMIT, SIMILAR_RECALL_MAX_LIMIT, SIMILAR_RECALL_MIN_LIMIT};
pub use similar_recall_tool::SIMILAR_RECALL_TOOL;
pub use v2_similar_recall_request::V2SimilarRecallRequest;
