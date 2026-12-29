use super::{MerkleRoot, MerkleRootError};

impl MerkleRoot {
    /// Creates a MerkleRoot from exactly 32 bytes.
    pub const fn new(bytes: [u8; 32]) -> Self {
        Self { bytes }
    }

    /// The raw 32 bytes of the root hash.
    pub const fn bytes(&self) -> &[u8; 32] {
        &self.bytes
    }

    /// Root hash of an empty subtree (a node with no live children).
    ///
    /// SHA-256 of the bare INTERIOR domain tag byte (0x01).
    /// Per the I-30 layering constraint, this is a byte literal:
    /// substrate-types (layer 1) cannot depend on substrate-kernel
    /// (layer 2) to compute it at runtime. No SHA-256 runs in this crate,
    /// so the literal was computed outside it. The test `empty_constant_bytes`
    /// compares against the same bytes and does not recompute the digest.
    pub const EMPTY: MerkleRoot = MerkleRoot {
        bytes: [
            0x4b, 0xf5, 0x12, 0x2f, 0x34, 0x45, 0x54, 0xc5,
            0x3b, 0xde, 0x2e, 0xbb, 0x8c, 0xd2, 0xb7, 0xe3,
            0xd1, 0x60, 0x0a, 0xd6, 0x31, 0xc3, 0x85, 0xa5,
            0xd7, 0xcc, 0xe2, 0x3c, 0x77, 0x85, 0x45, 0x9a,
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
    pub fn from_hex(hex: &str) -> Result<Self, MerkleRootError> {
        if hex.len() != 64 {
            return Err(MerkleRootError::InvalidHexLength(hex.len()));
        }
        // Validate each digit before parsing pairs: radix parsing accepts a
        // leading '+', and non-ASCII would make byte-index slicing unsafe.
        if !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(MerkleRootError::InvalidHexCharacter);
        }
        let mut bytes = [0u8; 32];
        for i in 0..32 {
            bytes[i] = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16)
                .map_err(|_| MerkleRootError::InvalidHexCharacter)?;
        }
        Ok(Self { bytes })
    }
}
