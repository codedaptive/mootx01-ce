use queuekit::QueueBackend;

use super::a;

#[allow(dead_code)]
pub fn claim_a(b: &impl QueueBackend) {
    b.drain_available_for_stream(&a(), 100).expect("claim");
}
