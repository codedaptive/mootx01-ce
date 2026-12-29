//! One skipped mount, as `run_mounted_with` hands it to the installed
//! mount-skip reporter. Twin of Swift `MountSkip`
//! (`Sources/AriaResident/MountSkip.swift`).

use super::MountSkipReason;

/// A mount the serve skipped: it got no host and no marker, and the serve
/// went on with the others.
///
/// Every field is public API. Log privacy: `line` and `marker` are
/// privacy-sensitive (they carry the mount, its action, paths and the open's
/// error text); `reason` and `estate_uuid` name no path and no mount. A
/// reporter that writes a platform log logs `line` and `marker` private or
/// redacted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MountSkipReport {
    /// Exactly the line printed to stderr for this skip (`mount_skip_line`).
    pub line: String,
    /// For `ServedDirectory` and `ServedFile`, the UUID of the served estate
    /// (the default's or an admitted mount's) whose directory or file the
    /// mount repeats, which is the skipped mount's own estate. `None` for
    /// `OpenFailed`: the open returned no estate and the kit does not parse
    /// the error text.
    pub estate_uuid: Option<uuid::Uuid>,
    /// The mount spec's `marker.path`, `None` when the spec has no marker.
    /// The skipped mount never wrote it.
    pub marker: Option<std::path::PathBuf>,
    /// Why the mount was skipped.
    pub reason: MountSkipReason,
}
