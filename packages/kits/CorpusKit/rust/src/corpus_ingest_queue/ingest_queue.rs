// ingest_queue.rs: `IngestQueue`, the ingest queue facade type.

use super::*;

/// The ingest queue facade type: a `QueueKit` over either backend held as
/// `Box<dyn QueueBackend>`. Aliased for readability at the many use sites.
pub(super) type IngestQueue = QueueKit<Box<dyn QueueBackend>>;
