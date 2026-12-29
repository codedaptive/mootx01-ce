use crate::StorageLayoutUpgradeReport;
use persistence_kit::STORAGE_LAYOUT_VERSION;

pub(crate) fn current_layout_report() -> StorageLayoutUpgradeReport {
    StorageLayoutUpgradeReport {
        from_version: STORAGE_LAYOUT_VERSION,
        to_version: STORAGE_LAYOUT_VERSION,
        archived_relations: Vec::new(),
    }
}
