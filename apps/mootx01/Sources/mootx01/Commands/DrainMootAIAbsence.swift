// DrainMootAIAbsence.swift
//
// macOS-only for the same reason as DrainCommand.

#if os(macOS)
import Foundation
import MootProductIdentity

enum DrainMootAIAbsence {
    /// True when the `mootai` beside `executableURL` is one the child launcher
    /// can start, by the Rust ModelRuntimeKit predicate (`is_executable_file.rs`):
    /// following symlinks, a regular file with any exec bit (owner, group or
    /// other) set. Not access(X_OK),
    /// which counts a directory and depends on who runs the drain.
    static func mootaiPresent(executableURL: URL?) -> Bool {
        guard let executableURL else { return false }
        let mootai = MootProductIdentity.InstalledShare.mootaiExecutable(executableURL: executableURL)
        var info = stat()
        guard stat(mootai.path(percentEncoded: false), &info) == 0 else { return false }
        return info.st_mode & S_IFMT == S_IFREG && info.st_mode & 0o111 != 0
    }

    static func line(executableURL: URL?, factLaneOwed: Bool) -> String {
        let cause = executableURL == nil
            ? "could not resolve the current executable" : "no mootai beside the current executable"
        let owed = factLaneOwed
            ? "the lattice-score and fact-extraction lanes stay owed" : "the lattice-score lane stays owed"
        return "mootx01 drain: \(cause); recall compression stays off, and \(owed)"
    }
}
#endif
