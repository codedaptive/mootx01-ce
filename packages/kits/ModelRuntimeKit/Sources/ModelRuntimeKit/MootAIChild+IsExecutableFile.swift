#if os(macOS)
import Darwin
import Foundation

extension MootAIChild {
    /// Whether `url` names a regular file with at least one exec bit set (owner,
    /// group or other), following symlinks. This mirrors the Rust twin
    /// `is_executable_file`, which reads `fs::metadata` (a `stat`, not an
    /// `lstat`) and checks `is_file()` and `mode & 0o111`.
    ///
    /// `FileManager.isExecutableFile(atPath:)` is not used: it accepts a
    /// directory (its search bit counts as executable) and asks only whether the
    /// current user may run it, so the two ports would accept different paths.
    nonisolated static func isExecutableFile(_ url: URL) -> Bool {
        var status = stat()
        guard stat(url.path, &status) == 0 else { return false }
        return status.st_mode & S_IFMT == S_IFREG && status.st_mode & 0o111 != 0
    }
}
#endif
