// SensitivityTierCleanupTests+AddKGFact.swift
//
// addKGFact refuses undeclared access values, part of SensitivityTierCleanupTests.

import Foundation
import Testing
import PersistenceKit
import SubstrateTypes
@testable import LocusKit

extension SensitivityTierCleanupTests {

    // MARK: - addKGFact (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Receiver, addKGFact)

    @Test("addKGFact refuses sensitivity raws 8, 17 and 50, a trust raw above 6 and secret with public, naming the field and never the value; it files the four tiers")
    func addKGFactRefusesUndeclaredAccess() async throws {
        let f = try await fixture()
        let store = await f.estate.store
        // (adjective, the field the refusal names)
        let refused: [(Int64, String)] = [
            (8 << 6, "sensitivity"), (17 << 6, "sensitivity"), (50 << 6, "sensitivity"),
            (7 << 18, "trust"), (63 << 18, "trust"),
            // Secret (48) with public exportability (32): I-22.
            (48 << 6 | 32 << 12, "I-22"),
        ]
        for (index, (adjective, field)) in refused.enumerated() {
            let id = String(format: "00000000-0000-4000-8000-0000000fb%03d", index)
            do {
                try await store.addKGFact(fact(id, f.source, adjective: adjective))
                Issue.record("\(adjective): filed")
            } catch LocusKitError.invalidContent(let detail) {
                #expect(detail.contains("adjectiveBitmap") && detail.contains(field), "\(adjective): names the field")
                #expect(!detail.contains("\(adjective)") && !detail.contains("\((adjective >> 6) & 63)"),
                        "\(adjective): names no value")
            }
            #expect(try await f.storage.rowStore.count(table: "kg_facts",
                where: .eq(Column(table: "kg_facts", name: "id"), .text(id))) == 0, "\(adjective): nothing written")
        }
        for (index, tier) in [Int64(0), 16, 32, 48].enumerated() {
            let id = String(format: "00000000-0000-4000-8000-0000000fc%03d", index)
            // Trust 6 (ambient), the least trusted declared raw.
            try await store.addKGFact(fact(id, f.source, adjective: tier << 6 | 6 << 18))
            #expect(bits(try await record(f.storage, "kg_facts", id)) == tier << 6 | 6 << 18)
        }
    }
}
