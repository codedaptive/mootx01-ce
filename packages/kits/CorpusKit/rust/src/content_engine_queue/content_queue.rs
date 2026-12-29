// content_queue.rs: `ContentQueue`, the engine's queue facade type.

use super::*;

pub(super) type ContentQueue = QueueKit<Box<dyn QueueBackend>>;
