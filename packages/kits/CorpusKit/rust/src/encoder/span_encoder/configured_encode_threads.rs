// configured_encode_threads.rs: `configured_encode_threads`, the encode thread count the environment sets.

use super::ENCODE_THREADS_ENVIRONMENT_KEY;

/// `MOOTX01_ENCODE_THREADS` from the environment, or the machine's
/// available parallelism when the key is absent, empty or not a positive
/// integer; the fallback is reported once per call on stderr with the
/// value it chose, so a run never silently paces itself on an implied
/// number. This port applies the value. The Swift port reads it for the provenance
/// line only, because its span encoder runs on the Neural Engine.
pub fn configured_encode_threads() -> usize {
    let fallback = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    let raw = std::env::var(ENCODE_THREADS_ENVIRONMENT_KEY).unwrap_or_default();
    match raw.trim().parse::<usize>() {
        Ok(n) if n > 0 => n,
        _ => {
            eprintln!(
                "mootx01 encoder: {ENCODE_THREADS_ENVIRONMENT_KEY}={raw:?} is not a positive integer; using {fallback} (available parallelism)"
            );
            fallback
        }
    }
}
