/// Field-presence matrix F: 216 signed counts, one per (field, bit) cell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatrixF {
    /// Flat storage. cells[field * 6 + bit] = count of rows where
    /// that bit is set in field's encoding.
    pub(super) cells: Vec<i64>,
}
