import Foundation
import Testing
import PersistenceKit
import SubstrateTypes
@testable import LocusKit

@Suite("Sensitivity tier cleanup", .scratchDirectory)
struct SensitivityTierCleanupTests {

    struct Fixture {
        let estate: Estate
        let storage: any Storage
        let url: URL
        let source: Drawer
    }

    func fixture() async throws -> Fixture {
        let url = TestStorage.tempURL()
        let storage = TestStorage.sqlite(url)
        let estate = try await Estate.create(storage: storage, owner: OwnerCredentials(ownerIdentifier: "tier-owner"),
            now: TestInstant.now)
        let source = try await estate.capture(CaptureFrame(content: "Jacke works at Kohler.", channel: .typed,
            room: "tiers", latticeAnchor: LatticeAnchor(udcCode: "004"), addedBy: "test-agent",
            embeddingModelID: "minilm-v6"), now: Date(timeIntervalSince1970: 1_700_000_000))
        return Fixture(estate: estate, storage: storage, url: url, source: source)
    }

    func fact(_ id: String, _ source: Drawer, adjective: Int64) -> KGFact {
        KGFact(id: id, subject: "Jacke", predicate: "works at", object: "Kohler", sourceDrawerID: source.id,
               adjectiveBitmap: adjective, filedAt: Date(timeIntervalSince1970: 1_790_000_000))
    }

    func record(_ storage: any Storage, _ table: String, _ id: String) async throws -> [String: TypedValue] {
        var values = try #require(try await storage.rowStore.query(table: table,
            where: .eq(Column(table: table, name: "id"), .text(id)), orderBy: [], limit: 1, offset: nil).first).values
        for key in values.keys where key.hasPrefix("g_") { values[key] = nil }
        return values
    }

    func bits(_ values: [String: TypedValue]) -> Int64 {
        switch values["adjectiveBitmap"] { case .bitmap(let v)?, .int(let v)?: return v; default: return 0 }
    }
}
