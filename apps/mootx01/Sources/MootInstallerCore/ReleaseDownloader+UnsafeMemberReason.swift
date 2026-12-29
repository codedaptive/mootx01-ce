// ReleaseDownloader+UnsafeMemberReason.swift
//
// The path-safety rule for one archive member.

import Foundation

extension ReleaseDownloader {

    /// Check whether a single archive member path (one line from `tar -tf`) is safe
    /// to extract into a destination directory. Returns a non-nil reason string when
    /// the member is unsafe — an absolute/rooted path or any `..` component — and
    /// `nil` when the member is safe.
    ///
    /// Checks both Unix and Windows absolute-path forms explicitly at the string
    /// level (bsdtar member names may carry Windows-style paths):
    ///   - leading `/`  — Unix absolute
    ///   - leading `\`  — Windows rooted-to-current-drive (including UNC `\\server`)
    ///   - leading `[A-Za-z]:` — Windows drive-letter prefix (C:\, C:/, C:relative)
    ///
    /// `..` traversal splits on BOTH `/` and `\` so Windows-style `a\..\..` paths
    /// are caught. `NSString.pathComponents` splits on `/` only and would miss
    /// backslash-separated traversal on non-Windows hosts.
    ///
    /// Separated from `validateTarballMembers` so the path-safety logic can be
    /// unit-tested without requiring a real tar archive on disk.
    internal static func unsafeMemberReason(_ memberPath: String) -> String? {
        // Reject absolute or rooted paths. Check raw string forms explicitly:
        //   - leading / or \ catches Unix absolute and Windows rooted paths
        //     (including UNC \\server\share whose first char is \)
        //   - leading [A-Za-z]: catches all Windows drive-letter forms:
        //     C:\path, C:/path, C:relative (drive-relative, still unsafe)
        let scalars = memberPath.unicodeScalars
        if let first = scalars.first {
            if first == "/" || first == "\\" {
                return "absolute/rooted path in archive member: \(memberPath.debugDescription)"
            }
        }
        // Drive-letter prefix: two or more chars, first is ASCII letter, second is ':'.
        if memberPath.count >= 2 {
            let idx0 = memberPath.unicodeScalars.startIndex
            let idx1 = memberPath.unicodeScalars.index(after: idx0)
            let c0 = memberPath.unicodeScalars[idx0]
            let c1 = memberPath.unicodeScalars[idx1]
            if c1 == ":" && ((c0 >= "A" && c0 <= "Z") || (c0 >= "a" && c0 <= "z")) {
                return "absolute/rooted path in archive member: \(memberPath.debugDescription)"
            }
        }
        // Reject any `..` path component at any depth — `foo/../../etc/passwd`
        // is a traversal even though it does not start with `..`. Split on both
        // `/` and `\` so Windows-style `a\..\..` paths are caught (NSString
        // pathComponents splits on `/` only and misses backslash separators).
        let segments = memberPath.components(separatedBy: CharacterSet(charactersIn: "/\\"))
        if segments.contains("..") {
            return "directory traversal component '..' in archive member: \(memberPath.debugDescription)"
        }
        return nil
    }
}
