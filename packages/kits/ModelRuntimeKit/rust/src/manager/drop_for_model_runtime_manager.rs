use std::sync::atomic::Ordering;
use super::ModelRuntimeManager;

impl Drop for ModelRuntimeManager {
    fn drop(&mut self) {
        self.shutdown.store(true,Ordering::Release);
        self.wake.notify_all();
    }
}
