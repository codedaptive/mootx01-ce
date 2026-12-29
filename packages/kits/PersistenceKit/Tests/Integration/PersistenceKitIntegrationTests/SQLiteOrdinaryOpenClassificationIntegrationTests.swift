import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitSQLiteTestSupport
import PersistenceKitTestSupport
import Testing

@Suite("SQLite ordinary open classification", .persistenceScratchDirectory)
struct SQLiteOrdinaryOpenClassificationIntegrationTests {
    private func configuration(_ url: URL) -> EstateConfiguration {
        EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5))
    }

    private func expectNotPlaintext(_ url: URL) {
        do {
            _ = try SQLiteStorage(configuration: configuration(url))
            Issue.record("An estate without a key must refuse non-plaintext data at \(url.path)")
        } catch StorageError.backendUnavailable(let reason) {
            #expect(reason.contains("is not a plaintext SQLite file"), "refusal: \(reason)")
            #expect(reason.contains("no whole-file key"), "refusal: \(reason)")
        } catch {
            Issue.record("Expected backendUnavailable, got \(error)")
        }
    }

    @Test(arguments: 1...15)
    func shortRegularFileWithoutKeyIsRefused(length: Int) throws {
        let url = PersistenceScratchDirectory.url("short-\(length).sqlite")
        let bytes = Data(repeating: 0x53, count: length)
        try bytes.write(to: url)

        expectNotPlaintext(url)
        #expect(try Data(contentsOf: url) == bytes)
    }

    @Test func emptyMainWithNonemptyJournalWithoutKeyIsRefused() throws {
        let url = PersistenceScratchDirectory.url("journal.sqlite")
        let journal = URL(fileURLWithPath: url.path + "-journal")
        let journalBytes = Data("journal data".utf8)
        try Data().write(to: url)
        try journalBytes.write(to: journal)

        expectNotPlaintext(url)
        #expect(try Data(contentsOf: url).isEmpty)
        #expect(try Data(contentsOf: journal) == journalBytes)
    }

    @Test func initializationRefusalOnExistingPlaintextEstateIsPreserved() async throws {
        let url = PersistenceScratchDirectory.url("existing-plaintext.sqlite")
        let config = configuration(url)
        let initial = try SQLiteStorage(configuration: config)
        let schema = SchemaDeclaration(
            kitID: "OrdinaryOpenClassification", version: 1,
            tables: [TableDeclaration(name: "items", columns: [.text("id")], primaryKey: ["id"])])
        try await initial.open(schema: schema)
        await initial.close()
        try #require(try Data(contentsOf: url).prefix(16) == Data("SQLite format 3\0".utf8))

        let seam = SQLiteInitializeOverride { 21 }
        let thrown: (any Error)? = withSQLiteInitializeOverride(seam) {
            do {
                _ = try SQLiteStorage(configuration: config)
                return nil
            } catch {
                return error
            }
        }

        #expect((thrown as? StorageError) == .sqliteInitializeFailed(rc: 21), "thrown: \(String(describing: thrown))")
    }
}
