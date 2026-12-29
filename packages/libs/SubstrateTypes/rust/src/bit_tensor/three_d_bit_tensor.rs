/// Six bit-plane buffers holding a 6-bit value for every (row, field) cell.
#[derive(Debug, Clone)]
pub struct ThreeDBitTensor {
    /// Rows currently allocated.
    pub row_count: usize,
    /// `slices[b]` holds bit `b` of every cell, packed LSB-first; each slice is ceil(N*36/8) bytes.
    pub slices: Vec<Vec<u8>>,    // 6 slices, each ceil(N*36/8) bytes
}
