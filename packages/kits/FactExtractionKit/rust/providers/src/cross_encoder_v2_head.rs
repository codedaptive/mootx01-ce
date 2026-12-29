#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CrossEncoderV2Head {
    pub scores_columns: usize,
    pub labels: usize,
    pub support_index: usize,
}
