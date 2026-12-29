// EstateCatalog+LstatState.swift
//
// What an lstat of one path shows.
// Part of the estate catalog; the overview is in EstateCatalog.swift.

import Foundation

extension EstateCatalog {

    /// What an lstat of one path shows.
    enum LstatState: Equatable {
        /// lstat failed with "no such file" (ENOENT): nothing is at the path.
        case absent
        /// Something is at the path; `isRegularFile` is false for a directory,
        /// a symbolic link (dangling or not) or any other type.
        case present(isRegularFile: Bool)
        /// lstat failed for another reason (for example "not a directory" or
        /// "permission denied"), which proves neither presence nor absence.
        case unknown(String)
    }

    /// lstat of `url`, without following a link at its last component. Only
    /// ENOENT counts as absent, matching the Rust port's `NotFound`.
    static func lstatState(of url: URL) -> LstatState {
        var info = stat()
        if lstat(url.path, &info) == 0 {
            return .present(isRegularFile: info.st_mode & S_IFMT == S_IFREG)
        }
        let code = errno
        if code == ENOENT { return .absent }
        return .unknown(String(cString: strerror(code)))
    }
}
