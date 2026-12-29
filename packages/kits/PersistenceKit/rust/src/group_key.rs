#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GroupKey {
    Column(String),
    AsciiLowercased(String),
}

impl GroupKey {
    pub fn column(&self) -> &str {
        match self {
            GroupKey::Column(column) | GroupKey::AsciiLowercased(column) => column,
        }
    }
}
