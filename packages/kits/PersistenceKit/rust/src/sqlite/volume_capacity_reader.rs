use std::path::Path;

pub(crate) trait VolumeCapacityReader {
    fn important_usage_capacity(&self, dir: &Path) -> Option<i64>;
    fn statvfs_available_bytes(&self, dir: &Path) -> Option<i64>;
}
