// EstateRecord.swift
//
// One estate: its name, its directory and the spelling of its on-disk files.
// Part of the estate catalog; the overview is in EstateCatalog.swift.

import Foundation
import MootProductIdentity
import OSLog
import Synchronization

/// One estate: its name and the directory that holds it.
public struct EstateRecord: Sendable, Codable, Equatable {
    /// The name, one path component.
    public let name: String

    /// The directory holding every file of the estate.
    public let directory: URL

    /// Registered (in the file) or transient (this invocation only).
    public let kind: EstateRecordKind

    /// Where the database lives: in the directory (SQLite) or at a PostgreSQL
    /// connection string. Transient records are always SQLite: `--db` names a
    /// directory and nothing else.
    public let backend: EstateBackend

    public init(name: String, directory: URL, kind: EstateRecordKind = .registered,
                backend: EstateBackend = .sqlite) {
        self.name = name
        self.directory = directory.standardizedFileURL
        self.kind = kind
        self.backend = backend
    }

    /// The estate's own manifest, `estate.json` (`EstateManifest`).
    public var manifestURL: URL { directory.appendingPathComponent(EstateCatalogNames.manifest) }

    /// The process marker written by whichever process is serving the estate.
    public var pidURL: URL { directory.appendingPathComponent(EstateCatalogNames.pid) }

    /// The estate database.
    public var databaseURL: URL { directory.appendingPathComponent(EstateCatalogNames.database) }

    /// SQLite write-ahead log and shared-memory sidecars of the database.
    public var databaseWALURL: URL { directory.appendingPathComponent(EstateCatalogNames.databaseWAL) }
    public var databaseSHMURL: URL { directory.appendingPathComponent(EstateCatalogNames.databaseSHM) }

    /// The dreaming and encode queue database and its SQLite sidecars.
    public var queueURL: URL { directory.appendingPathComponent(EstateCatalogNames.queue) }
    public var queueWALURL: URL { directory.appendingPathComponent(EstateCatalogNames.queueWAL) }
    public var queueSHMURL: URL { directory.appendingPathComponent(EstateCatalogNames.queueSHM) }

    /// The resident vector arrays (binary fingerprints and float vectors).
    public var vectorsURL: URL { directory.appendingPathComponent(EstateCatalogNames.vectors) }

    /// The encode-drain lease that serialises drainers on this estate.
    public var drainLeaseURL: URL { directory.appendingPathComponent(EstateCatalogNames.drainLease) }

    /// The pre-manifest plaintext marker, if an older estate still carries it.
    /// Read only by `mootx01 upgrade`, which folds it into the manifest.
    public var legacyEncryptionOptOutURL: URL { directory.appendingPathComponent(EstateCatalogNames.legacyEncryptionOptOut) }

    /// The `--db <value>` that selects this estate again in another process:
    /// the name for a registered estate, the directory path for a transient
    /// one. Detached children (drain, dream) are launched with this.
    public var selectorArgument: String {
        kind == .registered ? name : directory.path
    }

    public var ownedFileURLs: [URL] {
        [manifestURL, pidURL,
         databaseURL, databaseWALURL, databaseSHMURL,
         queueURL, queueWALURL, queueSHMURL,
         vectorsURL, drainLeaseURL]
    }
}
