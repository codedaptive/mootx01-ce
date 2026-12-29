// CommunityBookmarkResolution.swift
//
// The one bookmark decode shared by the Obsidian and transfer coordinators.

import Foundation

/// Resolves the bookmark bytes an endpoint received (dispatch has already
/// base64-decoded them) to a file URL.
///
/// A plain bookmark (no security scope, which a separate process cannot
/// resolve; S-492) is tried first. If the bytes are not a bookmark, they are
/// read as UTF-8 text holding a file URL. Only file URLs are accepted.
///
/// A stale bookmark still resolves: the resolved URL is used as is, through
/// each endpoint's existing checks, so outcomes stay within the contract's
/// existing states. Nothing re-bookmarks it and nothing reports needsRenewal,
/// because the daemon cannot refresh the bookmark the app stores.
enum CommunityBookmarkResolution {

    /// The file URL the bookmark names and whether the bookmark is stale, or
    /// nil when the bytes name no file URL.
    static func resolve(_ bookmark: Data) -> (url: URL, isStale: Bool)? {
        var stale = false
        if let url = try? URL(
            resolvingBookmarkData: bookmark,
            options: [.withoutUI],
            relativeTo: nil,
            bookmarkDataIsStale: &stale
        ) {
            return url.isFileURL ? (url, stale) : nil
        }
        guard let urlString = String(data: bookmark, encoding: .utf8),
              let url = URL(string: urlString),
              url.isFileURL else {
            return nil
        }
        return (url, false)
    }
}
