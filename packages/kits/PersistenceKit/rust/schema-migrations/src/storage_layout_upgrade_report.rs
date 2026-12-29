use crate::ArchivedRelation;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageLayoutUpgradeReport {
    pub from_version: i32,
    pub to_version: i32,
    pub archived_relations: Vec<ArchivedRelation>,
}
