//! `HttpReadApi::is_authorized`: the bearer-token check, and its constant-time compare.

use super::server::HttpReadApi;

impl HttpReadApi {
    // MARK: - Auth helpers

    /// Bearer-token check. Rejects a nil token, and every token while the control
    /// token is shorter than 16 bytes (a short token is not a credential — treat
    /// the surface as closed). The presented token goes to `constant_time_eq`
    /// with no length check first.
    pub fn is_authorized(&self, presented: Option<&str>) -> bool {
        if self.control_token.len() < 16 {
            return false;
        }
        match presented {
            Some(p) => constant_time_eq(p.as_bytes(), self.control_token.as_bytes()),
            None => false,
        }
    }
}

/// Byte equality whose time depends only on the length of `presented`. It loops
/// once over `presented`, comparing each byte with `secret`'s byte at the same
/// index modulo `secret`'s length, and folds the byte differences and the length
/// difference into one accumulator, with no early return. An empty `secret`
/// equals only an empty `presented`.
fn constant_time_eq(presented: &[u8], secret: &[u8]) -> bool {
    if secret.is_empty() {
        return presented.is_empty();
    }
    let mut diff = presented.len() ^ secret.len();
    for (i, byte) in presented.iter().enumerate() {
        diff |= usize::from(byte ^ secret[i % secret.len()]);
    }
    diff == 0
}
