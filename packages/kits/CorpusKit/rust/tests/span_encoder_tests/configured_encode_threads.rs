// codechi:test zut
// configured_encode_threads: MOOTX01_ENCODE_THREADS parses, or falls back to the machine's parallelism.

/// `MOOTX01_ENCODE_THREADS` parses as a positive integer; anything else
/// falls back to the machine's parallelism, never to zero.
#[test]
fn configured_encode_threads_parses_or_falls_back() {
    let _serial = crate::serial::global_lock(); // changes MOOTX01_ENCODE_THREADS for the process
    use corpus_kit::encoder::{configured_encode_threads, ENCODE_THREADS_ENVIRONMENT_KEY};
    let fallback = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    let previous = std::env::var(ENCODE_THREADS_ENVIRONMENT_KEY).ok();
    std::env::set_var(ENCODE_THREADS_ENVIRONMENT_KEY, "6");
    assert_eq!(configured_encode_threads(), 6);
    std::env::set_var(ENCODE_THREADS_ENVIRONMENT_KEY, "0");
    assert_eq!(configured_encode_threads(), fallback);
    std::env::set_var(ENCODE_THREADS_ENVIRONMENT_KEY, "many");
    assert_eq!(configured_encode_threads(), fallback);
    std::env::remove_var(ENCODE_THREADS_ENVIRONMENT_KEY);
    assert_eq!(configured_encode_threads(), fallback);
    if let Some(value) = previous {
        std::env::set_var(ENCODE_THREADS_ENVIRONMENT_KEY, value);
    }
}
