use std::convert::TryInto;

use super::{Fingerprint256, Fingerprint256Error};

impl Fingerprint256 {
    /// The all-zeros fingerprint. Used as the OR-reduce identity
    /// and as the null fingerprint for absent blocks.
    pub const ZERO: Fingerprint256 = Fingerprint256 {
        block0: 0,
        block1: 0,
        block2: 0,
        block3: 0,
    };

    /// Build from the four 64-bit blocks, in block order.
    pub const fn new(block0: u64, block1: u64, block2: u64, block3: u64) -> Self {
        Self { block0, block1, block2, block3 }
    }

    /// Bit-indexed access. `index` in 0..256. Bit 0 is the
    /// least-significant bit of `block0`.
    #[inline]
    pub fn bit(&self, index: usize) -> bool {
        assert!(index < 256, "fingerprint bit index out of range");
        let block = match index / 64 {
            0 => self.block0,
            1 => self.block1,
            2 => self.block2,
            _ => self.block3,
        };
        (block >> (index % 64)) & 1 == 1
    }

    /// Returns the `u64` for block `index` in 0..4. Panics otherwise.
    #[inline]
    pub fn block(&self, index: usize) -> u64 {
        match index {
            0 => self.block0,
            1 => self.block1,
            2 => self.block2,
            3 => self.block3,
            _ => panic!("fingerprint block index out of range"),
        }
    }

    /// Constructs a `Fingerprint256` from a 256-element bit slice.
    /// Bit `n` of input lands at index `n` of the fingerprint.
    pub fn from_bits(bits: &[bool]) -> Self {
        assert_eq!(bits.len(), 256, "fingerprint requires exactly 256 bits");
        let mut b = [0u64; 4];
        for (i, &bit) in bits.iter().enumerate() {
            if bit {
                b[i / 64] |= 1u64 << (i % 64);
            }
        }
        Self::new(b[0], b[1], b[2], b[3])
    }

    /// 32-byte little-endian wire encoding. Block 0 first, byte
    /// order within each block is little-endian.
    pub fn wire_bytes(&self) -> [u8; 32] {
        let mut out = [0u8; 32];
        for (i, &word) in [self.block0, self.block1, self.block2, self.block3]
            .iter()
            .enumerate()
        {
            out[i * 8..(i + 1) * 8].copy_from_slice(&word.to_le_bytes());
        }
        out
    }

    /// Inverse of `wire_bytes`. Returns error on incorrect length.
    pub fn from_wire_bytes(bytes: &[u8]) -> Result<Self, Fingerprint256Error> {
        if bytes.len() != 32 {
            return Err(Fingerprint256Error::InvalidWireLength(bytes.len()));
        }
        let word = |offset: usize| -> u64 {
            u64::from_le_bytes(bytes[offset..offset + 8].try_into().unwrap())
        };
        Ok(Self::new(word(0), word(8), word(16), word(24)))
    }
}
