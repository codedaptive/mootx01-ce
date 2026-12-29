//! commands/serve/runtime_mount_private_paths.rs — `RUNTIME_MOUNT_PRIVATE_PATHS`, the current serve's mount path spellings for the runtime skip reporter.

/// All potential mounts' path spellings for the current serve. The runtime accepts
/// a function pointer, so its reporter's per-serve redaction context lives here.
pub(super) static RUNTIME_MOUNT_PRIVATE_PATHS: std::sync::RwLock<Vec<String>> = std::sync::RwLock::new(Vec::new());
