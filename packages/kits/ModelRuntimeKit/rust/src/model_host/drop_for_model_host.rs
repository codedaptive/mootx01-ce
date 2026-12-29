use std::sync::PoisonError;
use super::ModelHost;

impl Drop for ModelHost {
    fn drop(&mut self) {
        for (queue, id) in self.registrations.get_mut().unwrap_or_else(PoisonError::into_inner).drain(..) {
            queue.remove_on_compiled(id);
        }
    }
}
