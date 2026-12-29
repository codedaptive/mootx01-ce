#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoraGraphInput {
    pub name: String,
    pub shape: Vec<i64>,
    pub is_float16: bool,
}
