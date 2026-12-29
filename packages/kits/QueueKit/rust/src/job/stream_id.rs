// StreamId: a job's stream, refused at write when not a valid identifier.

use serde::{Deserialize, Serialize};

/// Stream identifier. It is a filename component on the Filesystem backend
/// and names the drain lease file. Every backend refuses, at write, an empty
/// id, a dot component, a path separator, a control character, or a stream id
/// and job id together longer than
/// [`MAX_CLAIM_IDENTIFIER_UTF8_BYTES`](crate::MAX_CLAIM_IDENTIFIER_UTF8_BYTES)
/// UTF-8 bytes (`identifier::validate_job_identifiers`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct StreamId(pub String);
