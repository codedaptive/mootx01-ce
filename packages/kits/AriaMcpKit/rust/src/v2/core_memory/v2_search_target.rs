use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum V2SearchTarget { Query(String), Near(Uuid) }
