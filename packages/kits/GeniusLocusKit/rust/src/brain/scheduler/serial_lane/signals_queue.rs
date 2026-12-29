// `SignalsQueue`: the signals queue facade type.

use queuekit::{QueueBackend, QueueKit};

/// The signals queue facade: `QueueKit` over either backend, held as a
/// type-erased `Box<dyn QueueBackend>`. Aliased for readability at multiple
/// use sites; matches the CorpusKit `IngestQueue` aliasing pattern.
pub type SignalsQueue = QueueKit<Box<dyn QueueBackend>>;
