use std::sync::OnceLock;
use std::time::Instant;

pub(super) fn monotonic_seconds() -> f64 {
    static ANCHOR: OnceLock<Instant> = OnceLock::new();
    ANCHOR.get_or_init(Instant::now).elapsed().as_secs_f64()
}
