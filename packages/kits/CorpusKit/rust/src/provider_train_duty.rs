//! Keyed provider training requests. The marker carries no content; the drain
//! uses the mounted engine's slots and canonical content source.

mod enqueue;
mod has_live_marker;
mod mount;
mod run_provider_train_duty;

use queuekit::{PersistenceKitBackend, QueueKit, StreamId};
use std::sync::LazyLock;

static STREAM: LazyLock<StreamId> = LazyLock::new(|| StreamId("corpus-provider-train".into()));

pub(crate) struct CorpusProviderTrainDuty {
    queue: QueueKit<PersistenceKitBackend>,
}
