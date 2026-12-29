// autonomic_governor/panic_message.rs
//
// The `panic_message` function.

use std::any::Any;

/// Extract a readable message from a thread panic payload.
pub(super) fn panic_message(payload: &(dyn Any + Send)) -> String {
    if let Some(message) = payload.downcast_ref::<&str>() {
        return (*message).to_string();
    }
    if let Some(message) = payload.downcast_ref::<String>() {
        return message.clone();
    }
    "governor thread panicked".to_string()
}
