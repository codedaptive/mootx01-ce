// EstateDirectoryRemoval.swift
//
// The estate-directory helpers `DbDeleteCommand.performDelete` uses, and
// `DbCreateCommand.performCreate` uses for minted-key cleanup: the directory
// guard, entry removal, the empty re-list, empty-directory removal and their
// two error types. Kept together in one file because they are one removal
// sequence.

import Foundation
import GeniusLocusKit
#if canImport(Darwin)
import Darwin
#elseif canImport(Glibc)
import Glibc
#endif

/// Refuse a link, other non-directory or any inspection failure, including
/// not-found, before estate removal. Inspect the standardized path without
/// following its final link or a trailing separator. Refusal reasons have no
/// command-specific framing.
func refuseUnlessEstateDirectory(_ directory: URL) throws {
    let directoryPath = directory.standardizedFileURL.path
    var status = stat()
    guard lstat(directoryPath, &status) == 0 else {
        let code = errno
        throw EstateDirectoryRefusal(reason: "could not inspect '\(directoryPath)': \(String(cString: strerror(code))); nothing was removed")
    }
    let type = status.st_mode & S_IFMT
    if type == S_IFLNK {
        throw EstateDirectoryRefusal(reason: "'\(directoryPath)' is a symbolic link, not an estate directory; nothing was removed and the link is left in place")
    }
    if type != S_IFDIR {
        throw EstateDirectoryRefusal(reason: "'\(directoryPath)' is not a directory; nothing was removed")
    }
}

/// Remove the guarded estate directory's entries before disposing its key,
/// leaving the directory itself in place. Listing and removal use the same
/// standardized directory as the guard. The default remover unlinks symbolic
/// links without following them and removes subdirectories recursively.
func removeEstateEntries(
    _ directory: URL,
    removeEntry: (URL) throws -> Void = { try FileManager.default.removeItem(at: $0) }
) throws {
    let standardizedDirectory = directory.standardizedFileURL
    let entries: [String]
    do {
        entries = try FileManager.default.contentsOfDirectory(atPath: standardizedDirectory.path)
    } catch {
        throw EstateDirectoryRemovalFailure(reason: "could not list '\(standardizedDirectory.path)': \(error)")
    }
    for name in entries {
        let entry = standardizedDirectory.appendingPathComponent(name)
        do {
            try removeEntry(entry)
        } catch {
            throw EstateDirectoryRemovalFailure(reason: "could not remove '\(entry.path)': \(error)")
        }
    }
}

/// Re-list the standardized estate directory immediately before key disposal,
/// refusing any entry or listing error except ENOENT. Compare raw name bytes so
/// the reported entry matches Rust's ordering; the Swift key is in the Keychain,
/// so no directory entry is exempt.
func refuseUnlessKeyDirectoryIsEmpty(_ record: EstateRecord) throws {
    let directoryPath = record.directory.standardizedFileURL.path
    let prefix = "the estate's files are removed, but its key could not be removed: "
    let unavailable = "\(prefix)install key at \(directoryPath) is unavailable: list the key directory: "
    guard let stream = opendir(directoryPath) else {
        let code = errno
        if code == ENOENT { return }
        throw EstateDirectoryRemovalFailure(reason: unavailable + String(cString: strerror(code)))
    }
    defer { closedir(stream) }

    var firstEntry: [UInt8]?
    while true {
        errno = 0
        guard let entry = readdir(stream) else {
            let code = errno
            if code != 0 {
                throw EstateDirectoryRemovalFailure(reason: unavailable + String(cString: strerror(code)))
            }
            break
        }
        let bytes = withUnsafeBytes(of: entry.pointee.d_name) {
            Array($0.prefix { $0 != 0 })
        }
        if bytes == [0x2E] || bytes == [0x2E, 0x2E] { continue }
        if let lowest = firstEntry, !bytes.lexicographicallyPrecedes(lowest) { continue }
        firstEntry = bytes
    }
    if let firstEntry {
        let name = String(decoding: firstEntry, as: UTF8.self)
        throw EstateDirectoryRemovalFailure(reason: "\(prefix)install key at \(record.databaseURL.path) was not removed: its directory still holds \(name). Nothing was changed. Remove the estate's files first, then remove the key.")
    }
}

/// Remove only the empty estate directory after key disposal. Any remaining
/// or newly added entry makes removal fail rather than recursively deleting it.
func removeEmptyEstateDirectory(_ directory: URL) throws {
    let directoryPath = directory.standardizedFileURL.path
    guard rmdir(directoryPath) == 0 else {
        let error = NSError(domain: NSPOSIXErrorDomain, code: Int(errno))
        throw EstateDirectoryRemovalFailure(reason: "could not remove the empty directory '\(directoryPath)': \(error)")
    }
}

/// A shared removal helper's unframed failure reason.
struct EstateDirectoryRemovalFailure: Error, CustomStringConvertible {
    let reason: String
    var description: String { reason }
}

/// The shared directory guard's unframed refusal reason.
struct EstateDirectoryRefusal: Error, CustomStringConvertible {
    let reason: String
    var description: String { reason }
}
