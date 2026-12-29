// encode_threads_environment_key.rs: `ENCODE_THREADS_ENVIRONMENT_KEY`, the encode-thread setting's environment key.

/// The value is set, never implied: the harness and the service unit write
/// it out, and `configured_encode_threads` reports on stderr when it falls
/// back to the core count because the key is absent or malformed.
pub const ENCODE_THREADS_ENVIRONMENT_KEY: &str = "MOOTX01_ENCODE_THREADS";
