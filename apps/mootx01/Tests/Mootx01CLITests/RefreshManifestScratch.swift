// RefreshManifestScratch.swift
//
// UpgradeRefreshManifestKeyOrderTests' scratch catalog, the declaration it writes, and the
// readers its checks use.

#if os(macOS)
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

/// A comparable rendering of a refresh outcome. `ManifestRefreshOutcome` retains the owner's
/// error existentials and so is not Equatable; the reason text of a failed declaration repair
/// is compared exactly, and a retained error by its description.
func outcomeLabel(_ outcome: UpgradeCommand.ManifestRefreshOutcome) -> String {
    switch outcome {
    case .refreshed: return "refreshed"
    case .unchanged: return "unchanged"
    case .pending: return "pending"
    case .declarationRepairFailed(let reason): return "declarationRepairFailed(\(reason))"
    case .declarationRemovalFailed(let error): return "declarationRemovalFailed(\(error))"
    case .insideInstallTree(let error): return "insideInstallTree(\(error))"
    case .keyProvisionFailed(let error): return "keyProvisionFailed(\(error))"
    case .writeFailed(let error): return "writeFailed(\(error))"
    }
}

/// The manifest's bytes on disk, or nil when there is no manifest.
func refreshManifestBytes(of record: EstateRecord) throws -> Data? {
    guard FileManager.default.fileExists(atPath: record.manifestURL.path) else { return nil }
    return try Data(contentsOf: record.manifestURL)
}

/// Write the declaration `estate.json` carries, at the format and posture given.
func writeDeclaration(
    for record: EstateRecord, encryption: EstateManifest.Encryption, format: EstateFormatVersion
) throws {
    try EstateCatalog.writeManifest(EstateManifest(name: record.name,
        schemaVersion: GeniusLocusKitSchema.version, formatVersion: format,
        encryption: encryption, created: "2026-10-26T00:00:00Z"), to: record)
}

/// A scratch catalog and one estate directory under it, with no manifest and no
/// database. Each test writes the database file it needs.
struct RefreshManifestScratch {
    let root: URL
    let previousOverride: URL?
    let record: EstateRecord

    init(kind: EstateRecordKind = .registered) throws {
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent("mootx01-refresh-key-order-\(UUID().uuidString)", isDirectory: true)
        let previous = EstateCatalog.configurationDirectoryOverride
        do {
            let configuration = root.appendingPathComponent("config", isDirectory: true)
            try FileManager.default.createDirectory(at: configuration, withIntermediateDirectories: true)
            EstateCatalog.configurationDirectoryOverride = configuration
            try #require(EstateCatalog.catalogURL.path.hasPrefix(root.path + "/"),
                         "the catalog must be the scratch one before creation")
            let catalog = try EstateCatalog.create()
            let record = EstateRecord(name: catalog.active.name, directory: catalog.active.directory, kind: kind)
            try #require(record.directory.path.hasPrefix(root.path + "/"),
                         "the estate directory must stay under the scratch catalog")
            try FileManager.default.createDirectory(at: record.directory, withIntermediateDirectories: true)
            self.root = root
            previousOverride = previous
            self.record = record
        } catch {
            EstateCatalog.configurationDirectoryOverride = previous
            try? FileManager.default.removeItem(at: root)
            throw error
        }
    }

    var catalogIsScratch: Bool { EstateCatalog.catalogURL.path.hasPrefix(root.path + "/") }

    /// Restore the process-wide redirect even when a test throws.
    func tearDown() {
        EstateCatalog.configurationDirectoryOverride = previousOverride
        try? FileManager.default.removeItem(at: root)
    }
}

#endif
