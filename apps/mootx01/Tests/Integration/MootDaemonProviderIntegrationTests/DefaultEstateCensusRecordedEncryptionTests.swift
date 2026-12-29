import Foundation
@_spi(Testing) import GeniusLocusKit
import MootDaemonProvider
import Testing

@Suite("DefaultEstateCensus.recordedEncryption")
struct DefaultEstateCensusRecordedEncryptionTests {
    enum Row: String, CaseIterable, Sendable {
        case renamedRegisteredOff, unregisteredPlaintext, noManifest
    }

    @Test("reads the manifest under the estate's catalog name, else its directory name", arguments: Row.allCases)
    func recordedEncryption(_ row: Row) throws {
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent("census-recorded-encryption-\(UUID().uuidString)", isDirectory: true)
        defer { try? FileManager.default.removeItem(at: root) }
        let directory = root.appendingPathComponent("estates/work", isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        let main = directory.appendingPathComponent("estate.sqlite")

        try EstateCatalog.$scopedConfigurationDirectory.withValue(root.appendingPathComponent("config", isDirectory: true)) {
            switch row {
            case .renamedRegisteredOff:
                var catalog = try EstateCatalog.create()
                try catalog.register(name: "work", directory: directory)
                try catalog.rename("work", to: "renamed")
                try writeManifest(name: "renamed", encryption: .off, in: directory)
                #expect(DefaultEstateCensus.recordedEncryption(ofMainAt: main) == .off)
            case .unregisteredPlaintext:
                try writeManifest(name: "work", encryption: .plaintext, in: directory)
                #expect(DefaultEstateCensus.recordedEncryption(ofMainAt: main) == .plaintext)
            case .noManifest:
                #expect(DefaultEstateCensus.recordedEncryption(ofMainAt: main) == nil)
            }
        }
    }

    private func writeManifest(name: String, encryption: EstateManifest.Encryption, in directory: URL) throws {
        try EstateCatalog.writeManifest(EstateManifest(
            name: name, schemaVersion: GeniusLocusKitSchema.version, formatVersion: .current,
            encryption: encryption, created: "2026-10-26T00:00:00Z"),
            to: EstateRecord(name: name, directory: directory))
    }
}
