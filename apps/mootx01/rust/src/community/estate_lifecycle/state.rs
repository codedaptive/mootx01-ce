//! Builders for the `EstateLifecycleState` variants the lifecycle endpoints
//! return (Swift `LifecycleStateBuilder`), one per file under `state/`.
//!
//! No test file of its own: it holds only module declarations and re-exports.

mod blocked;
mod cancelled;
mod corrupt;
mod migrating;
mod migration_required;
mod needs_creation;
mod object;
mod ready;
mod summary;
mod summary_or_unknown;

pub(crate) use blocked::blocked;
pub(crate) use cancelled::cancelled;
pub(crate) use corrupt::corrupt;
pub(crate) use migrating::migrating;
pub(crate) use migration_required::migration_required;
pub(crate) use needs_creation::needs_creation;
pub(crate) use ready::ready;
pub(crate) use summary::summary;
pub(crate) use summary_or_unknown::summary_or_unknown;
