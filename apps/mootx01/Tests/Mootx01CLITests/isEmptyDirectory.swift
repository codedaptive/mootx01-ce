// isEmptyDirectory.swift
//
// The empty-directory check shared by the db create key-order suite and the db
// delete authentication suite.

#if os(macOS)
import Foundation

/// True only when `url` is a directory with no entries: the state in which the
/// estate's key is disposed of, after the entries are gone and before the
/// emptied directory is removed.
func isEmptyDirectory(_ url: URL) -> Bool {
    guard let entries = try? FileManager.default.contentsOfDirectory(atPath: url.path) else { return false }
    return entries.isEmpty
}
#endif
