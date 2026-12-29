import Foundation

/// Plain bookmarks for every location sent to the daemon: the daemon is a separate process and cannot
/// resolve a security-scoped bookmark, which only the app that made it can resolve.
let daemonBookmarkOptions: URL.BookmarkCreationOptions = []
