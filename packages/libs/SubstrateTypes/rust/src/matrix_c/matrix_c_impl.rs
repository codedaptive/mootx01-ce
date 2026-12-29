use crate::matrix_f::MatrixF;
use crate::matrix_wire_error::MatrixWireError;

use super::MatrixC;

impl MatrixC {
    /// Number of cells: 36 fields × 6 bits.
    pub const CELL_COUNT: usize = MatrixF::CELL_COUNT; // 216
    /// Wire size in bytes: 4 per `f32` cell.
    pub const WIRE_BYTES: usize = Self::CELL_COUNT * 4;

    /// All-zero matrix.
    pub fn new() -> Self {
        Self {
            cells: vec![0.0; Self::CELL_COUNT],
        }
    }

    /// Wrap an existing buffer. Panics unless it holds exactly `CELL_COUNT` cells.
    pub fn from_cells(cells: Vec<f32>) -> Self {
        assert_eq!(
            cells.len(),
            Self::CELL_COUNT,
            "MatrixC requires exactly {} cells",
            Self::CELL_COUNT
        );
        Self { cells }
    }

    /// The flat cell buffer, `CELL_COUNT` long.
    pub fn cells(&self) -> &[f32] {
        &self.cells
    }

    /// Cell value at (field, bit). Panics on out-of-range indices.
    pub fn get(&self, field: usize, bit: usize) -> f32 {
        self.cells[MatrixF::cell_index(field, bit)]
    }

    /// Set the cell at (field, bit). Panics on out-of-range indices.
    pub fn set(&mut self, field: usize, bit: usize, value: f32) {
        self.cells[MatrixF::cell_index(field, bit)] = value;
    }

    /// Compute C from F and N_rows. If N_rows is zero, every cell
    /// is set to zero. Division is done in f64 and cast to f32; this
    /// order is required for bit-identical results across ports.
    pub fn derive(f: &MatrixF, n_rows: i64) -> Self {
        let mut out = Self::new();
        if n_rows == 0 {
            return out;
        }
        let denom = n_rows as f64;
        let f_cells = f.cells();
        for (out_cell, &f_cell) in out.cells.iter_mut().zip(f_cells.iter()) {
            let v = (f_cell as f64) / denom;
            *out_cell = v as f32;
        }
        out
    }

    // Canonical wire form: 216 × 4 bytes, IEEE-754 f32 LE.

    /// Append the canonical wire form to `out`.
    pub fn write_wire(&self, out: &mut Vec<u8>) {
        for cell in &self.cells {
            out.extend_from_slice(&cell.to_bits().to_le_bytes());
        }
    }

    /// Parse the canonical wire form, returning `MatrixWireError::LengthMismatch`
    /// unless `bytes` is exactly `WIRE_BYTES` long. Every bit pattern is accepted, including NaN.
    pub fn read_wire(bytes: &[u8]) -> Result<Self, MatrixWireError> {
        if bytes.len() != Self::WIRE_BYTES {
            return Err(MatrixWireError::LengthMismatch);
        }
        let mut cells = vec![0.0f32; Self::CELL_COUNT];
        for i in 0..Self::CELL_COUNT {
            let mut buf = [0u8; 4];
            buf.copy_from_slice(&bytes[i * 4..i * 4 + 4]);
            cells[i] = f32::from_bits(u32::from_le_bytes(buf));
        }
        Ok(Self { cells })
    }
}
