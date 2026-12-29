use super::*;
use std::path::Path;

pub(crate) struct SystemVolumeCapacityReader;

impl VolumeCapacityReader for SystemVolumeCapacityReader {
    #[cfg(target_os = "macos")]
    fn important_usage_capacity(&self, dir: &Path) -> Option<i64> {
        volume_available_capacity_for_important_usage(dir)
    }

    #[cfg(not(target_os = "macos"))]
    fn important_usage_capacity(&self, _dir: &Path) -> Option<i64> {
        None
    }

    #[cfg(unix)]
    fn statvfs_available_bytes(&self, dir: &Path) -> Option<i64> {
        use std::os::unix::ffi::OsStrExt;
        let dir = std::ffi::CString::new(dir.as_os_str().as_bytes()).ok()?;
        let mut stat: libc::statvfs = unsafe { std::mem::zeroed() };
        let rc = unsafe { libc::statvfs(dir.as_ptr(), &mut stat) };
        if rc != 0 {
            return None;
        }
        Some(bytes_from_blocks(u64::from(stat.f_bavail), u64::from(stat.f_frsize)))
    }

    #[cfg(not(unix))]
    fn statvfs_available_bytes(&self, _dir: &Path) -> Option<i64> {
        None
    }
}
