// EstateManifest.swift
//
// The estate's own manifest, `estate.json`.
// Part of the estate catalog; the overview is in EstateCatalog.swift.

import Foundation
import MootProductIdentity
import OSLog
import Synchronization

/// The estate's own manifest, stored as `estate.json` in its directory.
/// Written when the estate is created and whenever a recorded fact changes;
/// read by anything that needs to know about the estate without opening it.
public struct EstateManifest: Sendable, Codable, Equatable {
    /// The `estate.json` file format version.
    public static let currentFileVersion = 1

    /// At-rest encryption posture.
    public enum Encryption: String, Sendable, Codable, Equatable {
        case encrypted
        case plaintext
        /// Encryption off: the estate stores in clear and has no key.
        case off
    }

    /// The only keys `estate.json` may carry. A manifest with any other key
    /// is refused: a path, a redirect or any field this version does not know
    /// could hide a rogue database under a manifest that looks right.
    public static let allowedKeys: Set<String> =
        ["fileVersion", "name", "schemaVersion", "formatVersion", "encryption", "created"]

    public let fileVersion: Int
    /// The estate's name; the same word as its directory.
    public let name: String
    /// The composite schema version the estate was last written at
    /// (`GeniusLocusKitSchema.version`).
    public let schemaVersion: Int
    /// The estate format the estate was last written at (`EstateFormatVersion`).
    public let formatVersion: EstateFormatVersion
    public let encryption: Encryption
    /// ISO8601, UTC. Passed in; the catalog never reads the clock.
    public let created: String

    public init(name: String, schemaVersion: Int, formatVersion: EstateFormatVersion,
                encryption: Encryption, created: String) {
        self.fileVersion = Self.currentFileVersion
        self.name = name
        self.schemaVersion = schemaVersion
        self.formatVersion = formatVersion
        self.encryption = encryption
        self.created = created
    }
}
