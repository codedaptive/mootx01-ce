//! `Drop for OnDrop`: runs the guard's closure once.

use super::on_drop::OnDrop;

impl<F: FnOnce()> Drop for OnDrop<F> {
    fn drop(&mut self) {
        if let Some(f) = self.0.take() {
            f();
        }
    }
}
