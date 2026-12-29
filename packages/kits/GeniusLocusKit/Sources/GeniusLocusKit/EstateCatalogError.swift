// EstateCatalogError.swift
//
// Failures of the estate catalog.
// Part of the estate catalog; the overview is in EstateCatalog.swift.

import Foundation
import MootProductIdentity
import OSLog
import Synchronization

/// Failures of the catalog. Every case names the file or estate involved.
public enum EstateCatalogError: Error, Sendable, Equatable, CustomStringConvertible {
    /// `estatecatalog.json` could not be read or was not valid JSON of the expected shape.
    case unreadableCatalog(url: URL, detail: String)
    /// `estatecatalog.json` could not be written.
    case unwritableCatalog(url: URL, detail: String)
    /// The catalog lists no estates.
    case emptyCatalog(url: URL)
    /// A name that is not a valid estate name (empty, `.`, `..`, or containing a path separator).
    case invalidName(String)
    /// A record with this name is already registered.
    case duplicateName(String)
    /// No record with this name is registered.
    case unknownName(String)
    /// The inspected record is not registered or differs from the receiver's
    /// registered directory or full backend. Only the name and the two
    /// records' directories, as stored, are carried, never a backend or its
    /// connection string.
    case recordMismatch(name: String, expectedDirectory: URL, actualDirectory: URL)
    /// The active estate (index zero) cannot be removed; make another active first.
    case cannotRemoveActive(String)
    /// Removing this registered estate would leave the catalog with no registered
    /// record; a transient record at the head does not count.
    case cannotRemoveLastRegistered(String)
    /// The default estate (index zero) is always mounted and cannot be unmounted.
    case cannotUnmountDefault(String)
    /// `--db <value>` named an estate that is not registered and gave no path.
    case unregisteredWithoutPath(String)
    /// The operation exists in the interface but does nothing in this version.
    case notAvailableInThisVersion(operation: String)
    /// `estate.json` is missing, unreadable, or names a different estate.
    case unreadableEstateManifest(url: URL, detail: String)
    case migrationRequired(flat: URL)
    /// Something is at the estate's database path (a file, a directory or a
    /// symbolic link, dangling or not), so its manifest is kept.
    case databaseFilePresent(url: URL)
    /// The estate is not a SQLite estate, so the files in its directory cannot
    /// show whether it holds data; its manifest is kept.
    case notSQLiteEstate(String)
    case insideInstallTree(path: URL, tree: URL)

    public var description: String {
        switch self {
        case .unreadableCatalog(let url, let detail):
            return "estate catalog at \(url.path) is unreadable: \(detail)"
        case .unwritableCatalog(let url, let detail):
            return "estate catalog at \(url.path) could not be written: \(detail)"
        case .emptyCatalog(let url):
            return "estate catalog at \(url.path) lists no estates"
        case .invalidName(let name):
            return "'\(name)' is not a valid estate name"
        case .duplicateName(let name):
            return "an estate named '\(name)' is already registered"
        case .unknownName(let name):
            return "no estate named '\(name)' is registered"
        case .recordMismatch(let name, let expectedDirectory, let actualDirectory):
            return "estate '\(name)' does not match the inspected record (expected directory: \(expectedDirectory.path), registered directory: \(actualDirectory.path)); the manifest is kept"
        case .cannotRemoveActive(let name):
            return "'\(name)' is the active estate and cannot be removed; activate another estate first"
        case .cannotRemoveLastRegistered(let name):
            return "cannot remove '\(name)': it is the only registered estate"
        case .cannotUnmountDefault(let name):
            return "'\(name)' is the default estate and is always mounted; it cannot be unmounted"
        case .unregisteredWithoutPath(let value):
            return "'\(value)' is not a registered estate; an unregistered estate needs a path (<dir>/\(value))"
        case .notAvailableInThisVersion(let operation):
            return "\(operation) is not available in this version"
        case .unreadableEstateManifest(let url, let detail):
            return "estate manifest at \(url.path) is unreadable: \(detail)"
        case .migrationRequired(let flat):
            return "a pre-catalog estate at \(flat.path) is not adopted into the catalog; run mootx01 upgrade with the estate stopped"
        case .databaseFilePresent(let url):
            return "the estate database at \(url.path) is present; the manifest is kept"
        case .notSQLiteEstate(let name):
            return "'\(name)' is not a SQLite estate; the manifest is kept"
        case .insideInstallTree(let path, let tree):
            return "refused: \(path.path) is inside \(tree.path), which uninstall removes; choose a path outside it"
        }
    }
}
