// WatchHandler: the boxed closure a backend's `watch` calls for each job.

use crate::error::QueueError;
use crate::job::{Job, SessionId};

/// The `watch` handler, as a boxed closure rather than a generic type parameter.
/// A boxed (non-generic) handler keeps `QueueBackend` dyn-compatible, so a
/// backend can be held behind `Box<dyn QueueBackend>` and driven through the
/// `QueueKit` facade.
pub type WatchHandler = Box<dyn Fn(Job, SessionId) -> Result<(), QueueError> + Send + Sync>;
