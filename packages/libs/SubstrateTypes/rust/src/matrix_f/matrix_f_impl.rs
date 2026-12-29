use crate::matrix_wire_error::MatrixWireError;

use super::MatrixF;

impl MatrixF {
    /// Fields per row.
    pub const FIELD_COUNT: usize = 36;
    /// Bit columns per field.
    pub const BITS_PER_FIELD: usize = 6;
    /// Total cells: `FIELD_COUNT * BITS_PER_FIELD` = 216.
    pub const CELL_COUNT: usize = Self::FIELD_COUNT * Self::BITS_PER_FIELD; // 216
    /// Wire size in bytes: one 8-byte count per cell.
    pub const WIRE_BYTES: usize = Self::CELL_COUNT * 8;

    /// All-zero matrix.
    pub fn new() -> Self {
        Self {
            cells: vec![0; Self::CELL_COUNT],
        }
    }

    /// Wrap an existing buffer. Panics unless it holds exactly `CELL_COUNT` cells.
    pub fn from_cells(cells: Vec<i64>) -> Self {
        assert_eq!(
            cells.len(),
            Self::CELL_COUNT,
            "MatrixF requires exactly {} cells",
            Self::CELL_COUNT
        );
        Self { cells }
    }

    /// The flat cell buffer, `CELL_COUNT` long.
    pub fn cells(&self) -> &[i64] {
        &self.cells
    }

    // Indexing

    /// Flat index of `(field, bit)`. Panics if either is out of range.
    #[inline]
    pub fn cell_index(field: usize, bit: usize) -> usize {
        assert!(field < Self::FIELD_COUNT, "field {field} out of range");
        assert!(bit < Self::BITS_PER_FIELD, "bit {bit} out of range");
        field * Self::BITS_PER_FIELD + bit
    }

    /// Count for one (field, bit) cell.
    pub fn get(&self, field: usize, bit: usize) -> i64 {
        self.cells[Self::cell_index(field, bit)]
    }

    /// Overwrite one (field, bit) cell. Other cells are unchanged.
    pub fn set(&mut self, field: usize, bit: usize, value: i64) {
        self.cells[Self::cell_index(field, bit)] = value;
    }

    // Update rules

    /// Apply a row's bitmap-tier presence to the matrix.
    /// `delta` is +1 on capture, -1 on expunge. For mutate, call
    /// twice: once with -1 against the old bitmap, once with +1
    /// against the new bitmap.
    pub fn apply_row<F>(&mut self, delta: i64, bit_presence: F)
    where
        F: Fn(usize, usize) -> bool,
    {
        if delta == 0 {
            return;
        }
        for field in 0..Self::FIELD_COUNT {
            for bit in 0..Self::BITS_PER_FIELD {
                if bit_presence(field, bit) {
                    let idx = Self::cell_index(field, bit);
                    self.cells[idx] = self.cells[idx].wrapping_add(delta);
                }
            }
        }
    }

    /// Sum of all cell counts (wrapping).
    pub fn total_count(&self) -> i64 {
        let mut sum: i64 = 0;
        for c in &self.cells {
            sum = sum.wrapping_add(*c);
        }
        sum
    }

    /// Zero every cell.
    pub fn reset(&mut self) {
        for c in self.cells.iter_mut() {
            *c = 0;
        }
    }

    // Canonical wire form: 216 × 8 bytes, all LE.

    /// Append the canonical wire form to `out`.
    pub fn write_wire(&self, out: &mut Vec<u8>) {
        for c in &self.cells {
            out.extend_from_slice(&c.to_le_bytes());
        }
    }

    /// Parse the canonical wire form, returning `MatrixWireError::LengthMismatch`
    /// unless `bytes` is exactly `WIRE_BYTES` long.
    pub fn read_wire(bytes: &[u8]) -> Result<Self, MatrixWireError> {
        if bytes.len() != Self::WIRE_BYTES {
            return Err(MatrixWireError::LengthMismatch);
        }
        let mut cells = vec![0i64; Self::CELL_COUNT];
        for i in 0..Self::CELL_COUNT {
            let mut buf = [0u8; 8];
            buf.copy_from_slice(&bytes[i * 8..i * 8 + 8]);
            cells[i] = i64::from_le_bytes(buf);
        }
        Ok(Self { cells })
    }
}
