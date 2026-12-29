use super::{SnapshotId, SnapshotIdError};

impl SnapshotId {
    /// Creates a SnapshotId from 16 raw UUID bytes.
    pub const fn from_bytes(bytes: [u8; 16]) -> Self {
        Self { bytes }
    }

    /// The raw 16-byte UUID.
    pub const fn bytes(&self) -> &[u8; 16] {
        &self.bytes
    }

    /// Parse exactly 36 ASCII bytes in 8-4-4-4-12 UUID form.
    ///
    /// Hex digits accept either case; dashes must be at offsets 8, 13, 18, 23.
    /// Returns `InvalidUUID` for any other form.
    pub fn from_uuid_string(s: &str) -> Result<Self, SnapshotIdError> {
        if s.len() != 36 || !s.bytes().enumerate().all(|(offset, byte)| {
            if matches!(offset, 8 | 13 | 18 | 23) {
                byte == b'-'
            } else {
                byte.is_ascii_hexdigit()
            }
        }) {
            return Err(SnapshotIdError::InvalidUUID(s.to_string()));
        }
        // The validated ASCII layout makes dash removal and byte slicing safe.
        let hex = s.replace('-', "");
        let mut bytes = [0u8; 16];
        for i in 0..16 {
            bytes[i] = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16)
                .map_err(|_| SnapshotIdError::InvalidUUID(s.to_string()))?;
        }
        Ok(Self { bytes })
    }

    /// UUID string representation (uppercase, hyphenated).
    pub fn uuid_string(&self) -> String {
        format!(
            "{:02X}{:02X}{:02X}{:02X}-{:02X}{:02X}-{:02X}{:02X}-{:02X}{:02X}-{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}",
            self.bytes[0], self.bytes[1], self.bytes[2], self.bytes[3],
            self.bytes[4], self.bytes[5],
            self.bytes[6], self.bytes[7],
            self.bytes[8], self.bytes[9],
            self.bytes[10], self.bytes[11], self.bytes[12], self.bytes[13],
            self.bytes[14], self.bytes[15],
        )
    }
}
