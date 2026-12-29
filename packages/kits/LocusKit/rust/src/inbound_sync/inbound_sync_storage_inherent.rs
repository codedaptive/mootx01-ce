use super::*;

impl InboundSyncStorage {
    pub fn new(base: Arc<dyn Storage>, now: Arc<dyn Fn() -> i64 + Send + Sync>) -> Self {
        Self { base, now }
    }
}
