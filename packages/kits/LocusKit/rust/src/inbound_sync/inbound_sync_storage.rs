use super::*;

pub struct InboundSyncStorage {
    pub(super) base: Arc<dyn Storage>,
    pub(super) now: Arc<dyn Fn() -> i64 + Send + Sync>,
}
