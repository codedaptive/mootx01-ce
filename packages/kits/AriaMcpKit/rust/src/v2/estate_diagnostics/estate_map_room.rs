use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EstateMapRoom {
    pub name: String,
    pub memory_count: u64,
}
