use super::KeyedCommitmentValue;

impl KeyedCommitmentValue {
    pub fn new(hmac_bytes: [u8; 32], key_version: i64) -> Self {
        Self { hmac_bytes, key_version }
    }

    /// Lowercase hex string of the HMAC bytes.
    pub fn hex_string(&self) -> String {
        self.hmac_bytes.iter().map(|b| format!("{:02x}", b)).collect()
    }
}
