//! The exchange export's exclusive publish: the staged file becomes `path`
//! only if nothing is there, so an existing entry is never replaced.

mod publish_by_link;
mod publish_exclusive_with;

pub(crate) use publish_by_link::publish_exclusive;
pub(crate) use publish_exclusive_with::publish_exclusive_with;
