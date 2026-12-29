#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BelowCurrentSchema {
    pub reason: String,
    pub stored: i32,
    pub required: i32,
}
