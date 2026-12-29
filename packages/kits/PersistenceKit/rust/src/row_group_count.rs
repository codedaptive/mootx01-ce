#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowGroupCount {
    pub key: Option<String>,
    pub count: usize,
}
