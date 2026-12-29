use persistence_kit::Storage;
use std::sync::Arc;

/// Read/write surface over `encoder_models`.
pub struct EncoderModelStore {
    pub(super) storage: Arc<dyn Storage>,
}
