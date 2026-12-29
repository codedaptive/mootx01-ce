/// Correlation matrix C (cookbook § 6.2): one `f32` per cell of the
/// 36-field × 6-bit grid, indexed the same way as `MatrixF`.
#[derive(Debug, Clone, PartialEq)]
pub struct MatrixC {
    /// Flat storage, indexed by `MatrixF::cell_index`.
    pub(super) cells: Vec<f32>,
}
