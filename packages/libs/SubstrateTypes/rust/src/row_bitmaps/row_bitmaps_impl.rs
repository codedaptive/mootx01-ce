use super::{BitVector216, RowBitmaps};

impl RowBitmaps {
    // Layout constants: the single source of truth for the layout.
    /// Fields in the abstract grid.
    pub const FIELD_COUNT:      usize = 36;
    /// Bits per grid field.
    pub const BITS_PER_FIELD:   usize = 6;
    /// Bitmap columns carrying the grid.
    pub const BITMAPS_COUNT:    usize = 3;
    /// Grid fields per column: `FIELD_COUNT / BITMAPS_COUNT` = 12.
    pub const FIELDS_PER_BITMAP: usize = 12; // 36 / 3
    /// Abstract BitVector216 grid: 36 × 6 = 216 cells, not the 192 storage bits.
    pub const TOTAL_BITS:       usize = 216; // 36 * 6
    /// Mask for one field value: `(1 << BITS_PER_FIELD) - 1` = 0x3F.
    pub const FIELD_VALUE_MASK: i64 = 0x3F;  // (1 << 6) - 1

    /// All three columns zero.
    pub const ZERO: RowBitmaps = RowBitmaps { adjective: 0, operational: 0, provenance: 0 };

    /// Construct from three raw i64 columns.
    #[inline]
    pub fn new(adjective: i64, operational: i64, provenance: i64) -> Self {
        Self { adjective, operational, provenance }
    }

    /// Returns the 6-bit value of field `idx` in 0..36.
    ///
    /// Panics if `idx` is out of range.
    ///
    /// Fields in the reserved high bits read as zero for any conforming
    /// row (cookbook §2.3/§2.4/§2.5: bits 28–63 / 28–63 / 42–63 are
    /// reserved). Field 11 of each column has shift 66, past the width
    /// of i64, so `field` returns zero for it without shifting.
    #[inline]
    pub fn field(&self, idx: usize) -> u8 {
        assert!(idx < Self::FIELD_COUNT, "RowBitmaps::field: index out of range");
        let (bitmap, local_field) = if idx < Self::FIELDS_PER_BITMAP {
            (self.adjective, idx)
        } else if idx < 2 * Self::FIELDS_PER_BITMAP {
            (self.operational, idx - Self::FIELDS_PER_BITMAP)
        } else {
            (self.provenance, idx - 2 * Self::FIELDS_PER_BITMAP)
        };
        let shift = local_field * Self::BITS_PER_FIELD;
        // Guard against shift overflow (fields 10/11 hit shift=60/66).
        // Any shift >= 64 means the value is in reserved bits and is
        // defined to be zero per the cookbook.
        if shift >= 64 {
            return 0;
        }
        // Cast bitmap to u64 before right-shifting: `bitmap` is i64, and
        // Rust arithmetic-shifts signed integers (fills with the sign bit).
        // When bit 63 of an i64 is set, `bitmap >> shift` floods the result
        // with 1-bits, making field(10) (shift=60) return 0x38 instead of 8
        // for i64::MIN.
        // Bits 60-63 of all three bitmap columns are reserved (cookbook §2.3
        // /§2.4/§2.5), so a conforming row always has them zero and would
        // never have bit 63 set — but the guard is needed for defensive
        // correctness against non-conforming inputs (e.g. from fuzz callers).
        ((bitmap as u64 >> shift) & Self::FIELD_VALUE_MASK as u64) as u8
    }

    /// Returns true when bit `bit` of field `field_idx` is set.
    /// `field_idx` in 0..36, `bit` in 0..6.
    #[inline]
    pub fn bit(&self, field_idx: usize, bit: usize) -> bool {
        assert!(bit < Self::BITS_PER_FIELD, "RowBitmaps::bit: bit index out of range");
        (self.field(field_idx) >> bit) & 1 == 1
    }

    /// Yields all (field, value) pairs in field-index order.
    pub fn field_values(&self) -> Vec<(u8, u8)> {
        (0..Self::FIELD_COUNT)
            .map(|f| (f as u8, self.field(f)))
            .collect()
    }

    /// Dense 216-bit view suitable for MatrixF consumers.
    #[inline]
    pub fn bit_vector(&self) -> BitVector216 {
        BitVector216::from_row_bitmaps(self)
    }
}
