use super::*;

pub fn maintenance_volume_available_bytes(path: &str) -> Option<i64> {
    volume_capacity_at(path, &SystemVolumeCapacityReader)
}

fn volume_capacity_at(path: &str, reader: &impl VolumeCapacityReader) -> Option<i64> {
    let dir = volume_directory(path)?;
    if cfg!(target_os = "macos") {
        reader.important_usage_capacity(dir)
    } else {
        reader.statvfs_available_bytes(dir)
    }
}

#[cfg(test)]
#[path = "maintenance_volume_available_bytes_tests.rs"]
mod tests;
