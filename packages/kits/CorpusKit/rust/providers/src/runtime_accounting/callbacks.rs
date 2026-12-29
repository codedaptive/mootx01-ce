//! The process owner's registration and release callbacks, shared by the
//! accounting context and the allocation lease.

use super::ExternalModelResourceEstimate;

pub(super) type Register = dyn Fn(ExternalModelResourceEstimate) -> Result<(), String> + Send + Sync;
pub(super) type Release = dyn Fn(String) + Send + Sync;
