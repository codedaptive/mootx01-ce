// MountSkipLogLine.swift

import AriaMCP
import OSLog

/// A mount-skip line split into the parts the unified log marks private or
/// public. `text` is the stderr line; `writeToUnifiedLog()` writes the same
/// line with each part's privacy.
struct MountSkipLogLine: Equatable, Sendable {
    /// The mount: its recorded name, its `--mount` argument, or its UUID.
    /// Private because a `--mount` argument can carry a filesystem path.
    let privateMount: String
    /// Why the mount was skipped. Public: it names only the estate UUID and
    /// the rule, never a path.
    let publicReason: String
    /// The command that clears the skip, or empty. Private because it repeats
    /// the mount (its recorded name or `--mount` argument).
    let privateAction: String

    /// The skip line's one format literal, mirrored in the Rust twin
    /// (`mount_skip_line` in rust/src/runtime.rs): a reword is an edit here,
    /// in `writeToUnifiedLog()` below and in the Rust twin, nowhere else.
    var text: String {
        "mootx01 serve: mount '\(privateMount)' skipped: \(publicReason)\(privateAction)."
    }

    /// Writes `text` to the unified log at warning level. `Logger` needs the
    /// privacy of each interpolation at the call site, so this repeats the
    /// literal of `text` part for part; the two must match. The unified log
    /// shows the private parts as `<private>` unless private-data logging is
    /// enabled.
    func writeToUnifiedLog() {
        Logging.osLog.warning("mootx01 serve: mount '\(privateMount, privacy: .private)' skipped: \(publicReason, privacy: .public)\(privateAction, privacy: .private).")
    }
}
