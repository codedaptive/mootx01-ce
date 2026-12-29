use crate::StorageLayoutUpgradeReport;
use persistence_kit::StorageResult;

pub(crate) trait LayoutHopTarget {
    fn stored_layout_version(&self) -> StorageResult<i32>;
    fn run_layout_hop(&self, stored: i32) -> StorageResult<StorageLayoutUpgradeReport>;
}
