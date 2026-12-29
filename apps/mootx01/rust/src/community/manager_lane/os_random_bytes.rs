//! `os_random_bytes`: the gate's production random source.

/// `count` bytes from the operating system's generator (`getrandom`), or
/// none when it fails: the gate refuses a short draw as `Unavailable`, so a
/// failure never falls back to weaker bytes.
pub fn os_random_bytes(count: usize) -> Vec<u8> {
    let mut bytes = vec![0; count];
    match getrandom::fill(&mut bytes) {
        Ok(()) => bytes,
        Err(_) => Vec::new(),
    }
}

