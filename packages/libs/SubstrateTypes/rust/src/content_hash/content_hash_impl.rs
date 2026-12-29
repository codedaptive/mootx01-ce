use super::{ContentHash, ContentHashError};

impl ContentHash {
    /// Creates a ContentHash from exactly 32 bytes.
    pub const fn new(bytes: [u8; 32]) -> Self {
        Self { bytes }
    }

    /// The raw 32 bytes of the hash.
    pub const fn bytes(&self) -> &[u8; 32] {
        &self.bytes
    }

    /// Sentinel hash for a tombstoned (expunged) drawer payload.
    ///
    /// SHA-256 of the bare TOMBSTONE domain tag byte (0x02).
    /// Under the node-tree model and the I-30 layering constraint, this is
    /// a byte literal — substrate-types (layer 1) cannot depend on
    /// substrate-kernel (layer 2) to compute it at runtime.
    /// No SHA-256 runs in this crate, so the literal was computed outside
    /// it. The test `tombstone_constant_bytes` compares against the same
    /// bytes and does not recompute the digest.
    pub const TOMBSTONE: ContentHash = ContentHash {
        bytes: [
            0xdb, 0xc1, 0xb4, 0xc9, 0x00, 0xff, 0xe4, 0x8d,
            0x57, 0x5b, 0x5d, 0xa5, 0xc6, 0x38, 0x04, 0x01,
            0x25, 0xf6, 0x5d, 0xb0, 0xfe, 0x3e, 0x24, 0x49,
            0x4b, 0x76, 0xea, 0x98, 0x64, 0x57, 0xd9, 0x86,
        ],
    };

    /// Lowercase hex string representation of the 32 bytes.
    pub fn hex_string(&self) -> String {
        self.bytes.iter().map(|b| format!("{:02x}", b)).collect()
    }

    /// Construct from exactly 64 UTF-8 bytes, each an ASCII hex digit in either case.
    ///
    /// Checks byte length first (`InvalidHexLength`), then digits
    /// (`InvalidHexCharacter`); signs, whitespace and non-ASCII are rejected.
    pub fn from_hex(hex: &str) -> Result<Self, ContentHashError> {
        if hex.len() != 64 {
            return Err(ContentHashError::InvalidHexLength(hex.len()));
        }
        // Validate each digit before parsing pairs: radix parsing accepts a
        // leading '+', and non-ASCII would make byte-index slicing unsafe.
        if !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(ContentHashError::InvalidHexCharacter);
        }
        let mut bytes = [0u8; 32];
        for i in 0..32 {
            bytes[i] = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16)
                .map_err(|_| ContentHashError::InvalidHexCharacter)?;
        }
        Ok(Self { bytes })
    }
}
