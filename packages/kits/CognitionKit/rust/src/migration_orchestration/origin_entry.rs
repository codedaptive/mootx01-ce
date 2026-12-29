/// One origin reference entry — `(id, content)`, estate-free.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OriginEntry {
    pub id: String,
    pub content: String,
}
