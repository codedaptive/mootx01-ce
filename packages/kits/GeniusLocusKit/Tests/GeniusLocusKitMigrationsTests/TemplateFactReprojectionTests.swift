import FactExtractionKit
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitSQLite
import Testing

/// Template-fact re-projection (CONTRACT C15, contract 2.0.0 C1b) over a
/// fixture estate. Every fact is stored as `other_fact` / shape `other`: four
/// v3 payloads the pass converts to v4 fields and re-projects (two generic
/// templates, a work template that gains a named predicate and shape, and
/// purchase, which gains its fixed action and keeps its price as an extra), one
/// v4 payload whose stored triple is stale (re-projected, not converted), one
/// v4 payload already carrying its projection, and the facts the pass must
/// leave alone. A converted payload takes the installed library's digest; a
/// payload only re-projected keeps its own. Rust twin:
/// `rust/schema-migrations/tests/template_fact_reprojection_tests.rs`.
@Suite("Template fact re-projection", .serialized)
struct TemplateFactReprojectionTests {
    let now = Date(timeIntervalSince1970: 1_790_200_000)
    let owner = OwnerCredentials(ownerIdentifier: "template-reprojection")

    @Test("corrected triples, every left-alone case counted, and a second run changes nothing")
    func reprojectsOnceAndIsIdempotent() async throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let storage = try await estate(directory.appendingPathComponent("estate.sqlite"))
        let library = try Self.library()
        let before = try await read(storage)

        #expect(try await TemplateFactReprojection.run(storage: storage, library: library) == Self.expectedFirst)
        let after = try await read(storage)
        try expectCorrected(after, before: before)

        var expected = Self.expectedFirst
        expected.rewritten = 0; expected.converted = 0; expected.unchanged = 6
        #expect(try await TemplateFactReprojection.run(storage: storage, library: library) == expected)
        let again = try await read(storage)
        for fact in Self.stored {
            #expect(again[fact.id]!.0 == after[fact.id]!.0)
            #expect(again[fact.id]!.1 == after[fact.id]!.1)
        }
        await storage.close()
    }

    /// The path `mootx01 upgrade` takes: open the estate in the kit, prepare it,
    /// re-project through the catalog entry point, close; the rewritten triple
    /// is what a fresh open reads.
    @Test("through GLKMigrationCatalog.reprojectTemplateFacts on an opened estate, surviving reopen")
    func reprojectsThroughTheCatalogEntryPoint() async throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let url = directory.appendingPathComponent("estate.sqlite")
        let fixture = try await estate(url)
        let before = try await read(fixture)
        // The fixture holds the current layout; stamping it current makes it the
        // current estate `mootx01 upgrade` opens (prepare refuses an unstamped one).
        try await EstateFormatStore(storage: fixture).stamp(.current, now: now)
        await fixture.close()

        let storage = try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5)))
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        _ = try await GLKMigrationCatalog.prepare(kit: kit, handle: handle, now: now)
        let report = try await GLKMigrationCatalog.reprojectTemplateFacts(
            kit: kit, handle: handle, admission: mintSchemaUpgradeAdmission(), library: try Self.library())
        #expect(report == Self.expectedFirst)
        try await kit.close(handle)
        await storage.close()

        let reopened = try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5)))
        try await GeniusLocusKitSchema.openEstateLayout(on: reopened)
        try expectCorrected(try await read(reopened), before: before)
        await reopened.close()
    }
}
