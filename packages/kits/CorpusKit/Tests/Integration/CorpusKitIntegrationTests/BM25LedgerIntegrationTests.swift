import Foundation
import PersistenceKit
import Testing
import CorpusKitTestSupport
@testable import CorpusKit

@Suite(.serialized, .scratchDirectory) struct BM25LedgerIntegrationTests {
    @Test(arguments: [["common", "red"], ["blue"], ["missing", "red"]], [1, 3, 10])
    func refusedAnswersEqualResident(terms: [String], k: Int) async throws {
        let (residentStorage, resident, _) = try await estate(hint: .ramResident, cap: 4096)
        let (refusedStorage, refused, ledger) = try await estate(hint: .ramResident, cap: 0)
        defer { Task { await residentStorage.close(); await refusedStorage.close() } }
        _ = try await resident.topK(queryTerms: ["common"], k: 10)
        _ = try await refused.topK(queryTerms: ["common"], k: 10)
        try await overlay(resident)
        try await overlay(refused)
        for algorithm in [InvertedIndex.Algorithm.wand, .blockMaxWand] {
            let expected = try await resident.topK(queryTerms: terms, k: k, algorithm: algorithm)
            #expect(try await refused.topK(queryTerms: terms, k: k, algorithm: algorithm) == expected)
        }
        let allowed: Set<String> = ["a", "c", "e"]
        #expect(try await refused.topK(queryTerms: terms, k: k, isAllowed: { allowed.contains($0) }) ==
                resident.topK(queryTerms: terms, k: k, isAllowed: { allowed.contains($0) }))
        #expect(await refused.resident == nil)
        #expect(ledger.reservedBytes == 0)
        #expect(try await resident.topK(queryTerms: ["common", "red"], k: 10).map(\.itemID).prefix(3) == ["a", "b", "e"])
    }

    @Test func diskBackedCachesNothing() async throws {
        let (residentStorage, resident, _) = try await estate(hint: .ramResident, cap: 4096)
        let (diskStorage, disk, ledger) = try await estate(hint: .diskBacked, cap: 4096)
        defer { Task { await residentStorage.close(); await diskStorage.close() } }
        #expect(try await disk.topK(queryTerms: ["common", "red"], k: 10) ==
                resident.topK(queryTerms: ["common", "red"], k: 10))
        #expect(await disk.resident == nil)
        #expect(ledger.reservedBytes == 0)
        #expect(ledger.refusalCount == 0)
        #expect(await disk.residency == .nonResident(.diskBacked))
    }

    @Test(arguments: [false, true])
    func engineReportsResidency(disk: Bool) async throws {
        let (engine, storage) = try await engine(disk: disk)
        defer { Task { await storage.close() } }
        #expect(try await engine.bm25TopK(query: "red", limit: 10).map { $0.id } == ["a"])
        #expect(await engine.keywordIndexResidency == (disk ? .nonResident(.diskBacked) : .resident))
    }

}
