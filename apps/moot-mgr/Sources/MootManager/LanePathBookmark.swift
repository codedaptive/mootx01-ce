// LanePathBookmark.swift
//
// How a path typed on the page reaches the daemon (MOOT_MGR_SPEC §17.5): the
// Swift server makes a plain bookmark (no security scope, S-492) and sends it
// base64-encoded (community-1.1 wire rule 2), with the path's last component as
// the display name. The path itself is never sent, logged or echoed.

import Foundation

/// Turns a typed path into the bookmark and display name a lane call carries.
enum LanePathBookmark {
    /// The plain bookmark `make` returns for `path`, base64-encoded, and the
    /// display name (the path's last component). Nil when `path` is not
    /// absolute (no leading "/"), names nothing that exists, has a last
    /// component that is "", "." or "..", when `make` throws, or when it returns
    /// empty data. `make` is the seam tests replace; by default it is
    /// `bookmarkData(options: [])`.
    static func encoded(forPath path: String,
                        make: (URL) throws -> Data = {
                            try $0.bookmarkData(options: [], includingResourceValuesForKeys: nil, relativeTo: nil)
                        }) -> (bookmark: String, displayName: String)? {
        guard path.hasPrefix("/"), FileManager.default.fileExists(atPath: path) else { return nil }
        let url = URL(fileURLWithPath: path)
        let displayName = url.lastPathComponent
        guard !["", ".", ".."].contains(displayName), let data = try? make(url), !data.isEmpty else { return nil }
        return (data.base64EncodedString(), displayName)
    }
}
