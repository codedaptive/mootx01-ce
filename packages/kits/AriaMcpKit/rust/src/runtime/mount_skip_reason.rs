//! Why `run_mounted_with` skipped a mount: one variant per skip site.
//!
//! Twin note: Swift's `MountSkipReason` (`defaultEstate`, `repeatsMount`,
//! `Sources/AriaResident/EstateHost.swift`) names Swift's own skip causes,
//! because Swift decides after the host app opened the mount. These are the
//! Rust serve's causes, decided before or by the mount's open.

/// The cause of one skipped mount, carried by `MountSkipReport::reason`. It
/// names no path and no mount, so it may be logged in public.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MountSkipReason {
    /// The mount's SQLite directory is already served (by the default estate
    /// or an admitted mount); checked first, before the open.
    ServedDirectory,
    /// The mount's `estate.sqlite` is a served estate's file: the same
    /// canonical path or, on Unix, the same device and inode. Checked after
    /// the directory, before the open.
    ServedFile,
    /// The mount's open failed: `EstateRegistry::open_mount` returned an
    /// error, which includes the coordinator's refusal of a repeated estate
    /// UUID.
    OpenFailed,
}
