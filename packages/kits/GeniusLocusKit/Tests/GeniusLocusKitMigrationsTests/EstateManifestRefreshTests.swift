import Foundation
import GeniusLocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import Testing
@testable import GeniusLocusKitSchemaMigrations

@Suite("EstateManifestRefresh — created preserved, no rewrite on equal, refused manifests untouched")
struct EstateManifestRefreshTests {

    private func scratchRecord(kind: EstateRecordKind = .transient) throws -> EstateRecord {
        let base = URL(fileURLWithPath: NSTemporaryDirectory(), isDirectory: true)
            .appendingPathComponent("estate-manifest-refresh-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: base, withIntermediateDirectories: true)
        return EstateRecord(name: "scratch", directory: base.appendingPathComponent("scratch", isDirectory: true), kind: kind)
    }

    private func cleanup(_ record: EstateRecord) {
        try? FileManager.default.removeItem(at: record.directory.deletingLastPathComponent())
    }

    @Test("The declared encryption is the manifest's value; a refused manifest throws", arguments: [
        ("absent", nil, false),
        ("encrypted", .encrypted, false),
        ("plaintext", .plaintext, true),
        ("off", .off, false),
        ("foreign name", nil, false),
    ] as [(String, EstateManifest.Encryption?, Bool)])
    func declaredEncryptionReadsTheManifest(manifest: String, expected: EstateManifest.Encryption?, plaintext: Bool) throws {
        let record = try scratchRecord()
        defer { cleanup(record) }
        if manifest != "absent" {
            let foreign = manifest == "foreign name"
            let json = #"{"fileVersion":1,"name":"\#(foreign ? "other" : "scratch")","schemaVersion":1,"formatVersion":{"major":1,"minor":8},"encryption":"\#(foreign ? "plaintext" : manifest)","created":"2020-01-01T00:00:00Z"}"#
            try FileManager.default.createDirectory(at: record.directory, withIntermediateDirectories: true)
            try json.write(to: record.manifestURL, atomically: true, encoding: .utf8)
        }
        if manifest == "foreign name" {
            let declaredError = #expect(throws: EstateCatalogError.self) {
                _ = try EstateManifestRefresh.declaredEncryption(record)
            }
            if case .unreadableEstateManifest? = declaredError {} else {
                Issue.record("declaredEncryption: expected unreadableEstateManifest, got \(String(describing: declaredError))")
            }
            let plaintextError = #expect(throws: EstateCatalogError.self) {
                _ = try EstateManifestRefresh.declaresPlaintext(record)
            }
            guard case .unreadableEstateManifest? = plaintextError else {
                Issue.record("declaresPlaintext: expected unreadableEstateManifest, got \(String(describing: plaintextError))")
                return
            }
        } else {
            #expect(try EstateManifestRefresh.declaredEncryption(record) == expected)
            #expect(try EstateManifestRefresh.declaresPlaintext(record) == plaintext)
        }
    }

    @Test("A manifest the catalog refuses is thrown, never overwritten")
    func refreshRefusesToOverwriteAManifestItCouldNotRead() throws {
        let record = try scratchRecord()
        defer { cleanup(record) }
        try FileManager.default.createDirectory(at: record.directory, withIntermediateDirectories: true)
        let rogue = #"{"fileVersion":1,"name":"scratch","schemaVersion":1,"formatVersion":{"major":1,"minor":8},"encryption":"plaintext","created":"2020-01-01T00:00:00Z","path":"/elsewhere"}"#
        try rogue.write(to: record.manifestURL, atomically: true, encoding: .utf8)
        var thrown: EstateCatalogError?
        do {
            _ = try EstateManifestRefresh.refreshCurrent(estate: record, encryption: .encrypted, declaration: nil, admission: nil,
                                                         now: Date(timeIntervalSince1970: 1_788_825_600))
        } catch let e as EstateCatalogError { thrown = e }
        guard case .unreadableEstateManifest(_, let detail)? = thrown, detail.contains("path") else {
            Issue.record("expected the catalog's refusal, got \(String(describing: thrown))"); return
        }
        #expect(try String(contentsOf: record.manifestURL, encoding: .utf8) == rogue, "the refused file is untouched")
        try #"{"fileVersion":1,"name":"other","schemaVersion":1,"formatVersion":{"major":1,"minor":8},"encryption":"plaintext","created":"2020-01-01T00:00:00Z"}"#
            .write(to: record.manifestURL, atomically: true, encoding: .utf8)
        #expect(throws: EstateCatalogError.self) {
            _ = try EstateManifestRefresh.refreshCurrent(estate: record, encryption: .encrypted, declaration: nil, admission: nil,
                                                         now: Date(timeIntervalSince1970: 0))
        }
    }
}
