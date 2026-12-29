// codechi:test zit
#![cfg(feature = "test-support")]
use crate::common::{ScratchDir, Scratched};
use crate::maintenance_volume_available_bytes_support::statvfs_total_bytes;
use persistence_kit::test_support::maintenance_volume_available_bytes;
use std::os::unix::ffi::OsStrExt;

#[test]
fn maintenance_volume_available_bytes_is_positive_and_within_volume_total() {
    let dir = ScratchDir::new("pk-maintenance-volume");
    let path = Scratched::new(dir.file("estate.sqlite"), dir);
    let dir_bytes = path.scratch().path().as_os_str().as_bytes();
    let value = maintenance_volume_available_bytes(&path).expect("capacity for scratch estate");
    let total = statvfs_total_bytes(dir_bytes);
    assert!(value > 0, "capacity {value} must be positive; volume total {total}");
    assert!(i128::from(value) <= total, "capacity {value} exceeds volume total {total}");
}
