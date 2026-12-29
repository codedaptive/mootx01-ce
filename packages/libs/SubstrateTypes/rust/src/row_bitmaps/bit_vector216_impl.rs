use super::{BitVector216, RowBitmaps};

impl BitVector216 {
    /// Bits in the view: `RowBitmaps::TOTAL_BITS` = 216.
    pub const BIT_COUNT:  usize = RowBitmaps::TOTAL_BITS;   // 216
    /// Bytes of storage: `(216 + 7) / 8` = 27.
    pub const BYTE_COUNT: usize = 27;                        // (216 + 7) / 8

    /// Build from a live substrate row. Each of the 36 fields' 6-bit
    /// values is read via `RowBitmaps::field`, and each set bit is
    /// mapped to absolute position `field * 6 + bit`.
    pub fn from_row_bitmaps(rb: &RowBitmaps) -> Self {
        let mut s = [0u8; Self::BYTE_COUNT];
        for field in 0..RowBitmaps::FIELD_COUNT {
            let v = rb.field(field);
            for b in 0..RowBitmaps::BITS_PER_FIELD {
                if (v >> b) & 1 == 1 {
                    let abs = field * RowBitmaps::BITS_PER_FIELD + b;
                    s[abs / 8] |= 1 << (abs % 8);
                }
            }
        }
        Self { storage: s }
    }

    /// Build from a raw 27-byte presence pattern (216 bits packed LSB-first).
    ///
    /// Panics if `presence_bytes.len() != 27`.
    pub fn from_presence_bytes(presence_bytes: &[u8]) -> Self {
        assert_eq!(
            presence_bytes.len(),
            Self::BYTE_COUNT,
            "BitVector216::from_presence_bytes: must be exactly 27 bytes"
        );
        let mut storage = [0u8; Self::BYTE_COUNT];
        storage.copy_from_slice(presence_bytes);
        Self { storage }
    }

    /// Expose the underlying 27-byte storage slice. Consumers that
    /// need raw bytes (e.g. harness wire serialization) use this.
    #[inline]
    pub fn as_bytes(&self) -> &[u8; 27] {
        &self.storage
    }

    /// Bit at absolute index 0..216.
    #[inline]
    pub fn bit_at(&self, index: usize) -> bool {
        assert!(index < Self::BIT_COUNT, "BitVector216::bit_at: index out of range");
        (self.storage[index / 8] >> (index % 8)) & 1 == 1
    }

    /// Bit at (field, bit) coordinates.
    #[inline]
    pub fn bit(&self, field: usize, bit: usize) -> bool {
        self.bit_at(field * RowBitmaps::BITS_PER_FIELD + bit)
    }
}
