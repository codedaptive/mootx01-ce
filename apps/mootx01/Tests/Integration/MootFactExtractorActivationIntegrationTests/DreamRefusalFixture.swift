#if os(macOS) && canImport(CoreAI)
import FactExtractionKitProviders
import Foundation
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import GeniusLocusKit
@testable import MootFactExtractorActivation
@testable import Mootx01TestSupport

enum DreamRefusalFixture {
    static let now = Date(timeIntervalSince1970: 1_790_000_000)

    static func layout() throws -> (root: URL, binary: URL) {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("dream-refusal-\(UUID().uuidString)")
        do {
            let bin = root.appendingPathComponent("bin")
            let models = root.appendingPathComponent("models")
            try FileManager.default.createDirectory(at: bin, withIntermediateDirectories: true)
            try FileManager.default.createDirectory(at: models, withIntermediateDirectories: true)
            // Records each launch in mootai.launches beside the stub, then exits 0.
            let mootai = bin.appendingPathComponent("mootai")
            try "#!/bin/sh\nprintf '%s\\t%s\\t%s\\n' \"$0\" \"$1\" \"$$\" >> \"$0.launches\"\nexit 0\n"
                .write(to: mootai, atomically: true, encoding: .utf8)
            try FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: mootai.path)
            _ = try otherCoreAIDescriptors(in: models)
            let tiny = models.appendingPathComponent("tiny-q4.aimodel")
            try FileManager.default.createDirectory(at: tiny, withIntermediateDirectories: true)
            try Data("placeholder".utf8).write(to: tiny.appendingPathComponent("weights.bin"))
            try Data(#"{"schema_version":1,"precision":"q4","prefill_tokens":1024,"measured_peak_bytes":1095761920}"#.utf8)
                .write(to: models.appendingPathComponent(NuExtractExportReceipt.fileName))
            let config: [String: Any] = ["fact_extraction": [
                "coreai_asset": tiny.path, "coreai_tokenizer": models.appendingPathComponent("tokenizer.json").path,
                "model_version": "test", "classifier_coreai_asset": models.appendingPathComponent("gliclass-edge-fp32.aimodel").path,
                "classifier_tokenizer": models.appendingPathComponent("tokenizer.json").path, "classifier_version": "v1"],
                "fdc_scoring": ["enabled": true, "profile_id": "p", "policy_revision": "r", "minimum_score": 0.5, "quality_rank": 1]]
            try JSONSerialization.data(withJSONObject: config).write(to: root.appendingPathComponent("config.json"))
            return (root, bin.appendingPathComponent("mootx01"))
        } catch {
            try? FileManager.default.removeItem(at: root)
            throw error
        }
    }

    static func withEstate(root: URL, _ body: (GeniusLocusKit, EstateHandle) async throws -> Void) async throws {
        let url = root.appendingPathComponent("estate.sqlite")
        let newDatabase = try #require(try EstateDatabaseClassifier.sqliteFile(at: url))
        let storage = try SQLiteStorage(configuration: .init(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
        let owner = OwnerCredentials(ownerIdentifier: "dream-refusal")
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        do {
            _ = try await GLKMigrationCatalog.createCurrentLayout(kit: kit, handle: handle, newDatabase: newDatabase, now: now)
            _ = try await kit.capture(handle, CaptureFrame(content: "A circuit analysis note.", channel: .typed,
                room: "facts", latticeAnchor: LatticeAnchor(udcCode: "500"), addedBy: "test",
                embeddingModelID: "test-v1", eventTime: now), now: now)
            try await body(kit, handle)
        } catch {
            try? await kit.close(handle)
            throw error
        }
        try await kit.close(handle)
    }
}
#endif
