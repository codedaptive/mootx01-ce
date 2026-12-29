// EstateCatalogNames.swift
//
// Every name the catalog and the estate layout use.
// Part of the estate catalog; the overview is in EstateCatalog.swift.

import Foundation
import MootProductIdentity
import OSLog
import Synchronization

/// Every name the catalog and the estate layout use, in one place.
public enum EstateCatalogNames {
    /// The catalog file inside the configuration directory. Spelled in
    /// MootProductIdentity so the daemon provider's census, which cannot
    /// depend on this kit, names the same files.
    public static let catalogFile = MootProductIdentity.Storage.catalogFile
    /// The folder under the configuration directory that is the default
    /// database location on first run.
    public static let databasesFolder = MootProductIdentity.Storage.databasesFolder
    /// The primary estate's name.
    public static let defaultEstate = MootProductIdentity.Storage.defaultEstateName

    /// The files one estate owns, inside its directory.
    public static let manifest = "estate.json"
    public static let pid = "estate.pid"
    public static let database = MootProductIdentity.Storage.estateDatabaseFile
    public static let databaseWAL = "estate.sqlite-wal"
    public static let databaseSHM = "estate.sqlite-shm"
    public static let queue = "estate.queue.sqlite"
    public static let queueWAL = "estate.queue.sqlite-wal"
    public static let queueSHM = "estate.queue.sqlite-shm"
    public static let vectors = "estate.vectors.vec"
    public static let drainLease = "encode.drain.lease"
    /// The pre-manifest plaintext marker. Not an owned file: `mootx01 upgrade`
    /// folds it into the manifest's `encryption` and deletes it.
    public static let legacyEncryptionOptOut = "no-encrypt"
}
