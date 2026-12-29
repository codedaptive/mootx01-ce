// matrix/matrix/matrix_temporal_key.rs — a T key: source, target and lag bucket.

use super::MatrixValueCoord;

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct MatrixTemporalKey {
    pub source: MatrixValueCoord,
    pub target: MatrixValueCoord,
    pub lag_bucket: u32,
}
