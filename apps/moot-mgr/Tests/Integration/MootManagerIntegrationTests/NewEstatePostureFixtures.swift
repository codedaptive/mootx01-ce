// NewEstatePostureFixtures.swift
//
// Shared fixtures of the new-estate posture suites: the plaintext magic, the control
// token, the gate f scenarios, and the catalog and manifest writers.

#if canImport(Security)
import Testing
import Foundation
import Synchronization
@testable import MootManager
@testable import MootManagerTestSupport
@_spi(Testing) import GeniusLocusKit
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitSQLiteTestSupport

// MARK: - Fixtures

/// The 16 bytes a plaintext SQLite file begins with: "SQLite format 3", then NUL.
let plaintextMagic = Data("SQLite format 3".utf8) + Data([0x00])

/// Thirty-two characters, clearing the 16-character minimum for a control token.
let postureToken = "0123456789abcdef0123456789abcdef"

/// Counts custody-factory invocations across the test and the admin actor.
final class GateFCustodyFactoryCounter: Sendable {
    private let invocations = Mutex<Int>(0)

    func recordInvocation() {
        invocations.withLock { $0 += 1 }
    }

    var count: Int {
        invocations.withLock { $0 }
    }
}

/// The scenarios gate f runs under: the default estate's declaration and the posture
/// source. Each case's `testDescription` is the suffix its Rust twin carries after
/// `gate_f_in_memory_ignores_broken_custody_` (R-14).
enum GateFScenario: CaseIterable, Sendable, CustomTestStringConvertible {
    /// A plaintext default estate under the default source.
    case plaintextDefault
    case offDefault
    /// An encrypted default estate under the default source.
    case encryptedDefault
    /// An encrypted default estate under the encrypted source.
    case encryptedSource

    /// The encryption the default estate's manifest declares.
    var defaultEncryption: EstateManifest.Encryption {
        switch self {
        case .plaintextDefault: return .plaintext
        case .offDefault: return .off
        case .encryptedDefault, .encryptedSource: return .encrypted
        }
    }

    /// The posture source the admin engine is given.
    var source: NewEstatePostureSource {
        switch self {
        case .plaintextDefault, .offDefault, .encryptedDefault: return .defaultEstate
        case .encryptedSource: return .encrypted
        }
    }

    var testDescription: String {
        switch self {
        case .plaintextDefault: return "plaintext_default"
        case .offDefault: return "off_default"
        case .encryptedDefault: return "encrypted_default"
        case .encryptedSource: return "encrypted_source"
        }
    }
}

// MARK: - Catalog and manifest fixtures

/// The name of the second registered estate in the S-222 fixtures.
let otherEstateName = "other"

/// Writes `record`'s estate.json through the kit's writer, declaring `encryption`.
func writeManifest(_ encryption: EstateManifest.Encryption, for record: EstateRecord) throws {
    try EstateCatalog.writeManifest(
        EstateManifest(
            name: record.name,
            schemaVersion: GeniusLocusKitSchema.version,
            formatVersion: .current,
            encryption: encryption,
            created: fixtureCreated),
        to: record)
}

/// Builds, through the kit's own calls, a catalog in which the record named
/// `default` is NOT the active one (S-222). It creates the catalog, writes the
/// `default` record's estate.json declaring `defaultEncryption`, registers a second
/// estate named `other` under the default location, writes its estate.json declaring
/// `activeEncryption`, and activates `other`, which moves it to index zero. The
/// returned catalog is the saved one: `other` active, `default` registered behind it.
func writeCatalogWithOtherActive(
    defaultEncryption: EstateManifest.Encryption,
    activeEncryption: EstateManifest.Encryption
) throws -> EstateCatalog {
    var catalog = try EstateCatalog.create()
    let defaultRecord = try #require(catalog.record(named: EstateCatalog.defaultName))
    try writeManifest(defaultEncryption, for: defaultRecord)
    try catalog.register(otherEstateName)
    let other = try #require(catalog.record(named: otherEstateName))
    try writeManifest(activeEncryption, for: other)
    try catalog.activate(name: otherEstateName)
    return catalog
}
#endif
