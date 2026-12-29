//! The mgr control token.

/// 32 hex chars for the mgr control token. Unix: /dev/urandom. Windows (no
/// /dev/urandom): 128 bits derived from std's `RandomState`, whose SipHash
/// keys are seeded from OS entropy — unpredictable to other processes,
/// unlike a time-derived value, which anyone who knows the task's registration
/// time could guess. Not a substitute for a real CSPRNG in a network
/// context, but the token only gates a loopback UDS/HTTP control channel.
pub fn random_token() -> String {
    let mut bytes = [0u8; 16];
    if std::fs::File::open("/dev/urandom")
        .and_then(|mut f| std::io::Read::read_exact(&mut f, &mut bytes))
        .is_err()
    {
        use std::collections::hash_map::RandomState;
        use std::hash::{BuildHasher, Hasher};
        let h1 = RandomState::new().build_hasher().finish();
        let mut second = RandomState::new().build_hasher();
        second.write_u128(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0),
        );
        let h2 = second.finish();
        bytes[..8].copy_from_slice(&h1.to_le_bytes());
        bytes[8..].copy_from_slice(&h2.to_le_bytes());
    }
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
#[path = "random_token_tests.rs"]
mod tests;
