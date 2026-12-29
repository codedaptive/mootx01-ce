import Foundation
import PersistenceKit
import PersistenceKitSQLite
import CorpusKitTestSupport
import Testing
@testable import CorpusKit

@Suite(.serialized, .scratchDirectory)
struct ShardedImportKeyTests {
    /// SPEC I-23; PERSISTENCEKIT_SPEC B-29; twin: sharded_import_key_tests.rs:69.
    @Test func shardedImportMergesOnAnEstateWithAnExplicitWholeFileKey() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let directory = TestScratch.directory.appendingPathComponent(UUID().uuidString)
            try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
            defer { try? FileManager.default.removeItem(at: directory) }
            let url = directory.appendingPathComponent("estate.sqlite")
            let storage = try SQLiteStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5),
                encryptionConfig: .fullDatabase(key: Data(repeating: 7, count: 32))))
            let corpus = try await Corpus(storage: storage)
            let instant = Date(timeIntervalSince1970: 1_000)
            let items = (0..<40).map { n in
                (text: "shard keyed document number \(n) quokka\(n)", sourceID: "drawer-\(n)", now: instant)
            }
            try await corpus.ingestBatchImport(items)
            for n in [0, 17, 39] {
                let hits = try await corpus.bm25TopKBySource(query: "quokka\(n)", limit: 3)
                #expect(hits.first?.sourceID == "drawer-\(n)")
            }
            let files = try FileManager.default.contentsOfDirectory(atPath: directory.path)
            #expect(files.filter { $0.hasPrefix("import-shard-") }.isEmpty)
            await storage.close()
        }
    }
}
