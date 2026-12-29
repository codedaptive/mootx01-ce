// EstatePreferenceTableTests+QualityLevels.swift
// EstatePreferenceTableTests: the per-kind fact quality level rows and the known kinds (suite declared in EstatePreferenceTableTests.swift).

import Foundation
import Testing
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

extension EstatePreferenceTableTests {
    @Test("A quality level row per kind is set, read back and overwritten; an unknown kind or level is refused with nothing written")
    func qualityLevelRows() async throws {
        let table = EstatePreferenceTable(storage: InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)))
        #expect(try await table.qualityLevelRows().isEmpty)
        try await table.setQualityLevel(kind: "age", level: "95", now: fixedNow)
        try await table.setQualityLevel(kind: "event", level: "75", now: fixedNow)
        try await table.setQualityLevel(kind: "age", level: "80", now: fixedNow)
        #expect(try await table.qualityLevelRows() == ["age": "80", "event": "75"])
        await #expect(throws: FactQualityLevelError.unknownKind("not_a_kind")) {
            try await table.setQualityLevel(kind: "not_a_kind", level: "90", now: fixedNow)
        }
        for bad in ["70", "090", "90.0", "", "high"] {
            await #expect(throws: FactQualityLevelError.invalidLevel(kind: "age", value: bad)) {
                try await table.setQualityLevel(kind: "age", level: bad, now: fixedNow)
            }
        }
        #expect(FactQualityLevelError.invalidLevel(kind: "age", value: "70").description
            == "invalid level '70' for fact kind 'age'; allowed: 95, 90, 85, 80, 75")
        #expect(try await table.qualityLevelRows() == ["age": "80", "event": "75"])
        // The level rows are not closed rows, and a closed row is not a level row.
        try await table.set(.factThresholdMode, to: "bins", now: fixedNow)
        #expect(try await table.values() == [.factThresholdMode: "bins"])
        #expect(try await table.qualityLevelRows().count == 2)
    }

    @Test("The known fact kinds are exactly the shipped router config's templates")
    func qualityLevelKindsAreTheRouterTemplates() throws {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()
            .deletingLastPathComponent().appendingPathComponent("FactExtractionKit/Tests/Conformance/kgf_router_config_v2.json")
        let config = try #require(try JSONSerialization.jsonObject(with: Data(contentsOf: url)) as? [String: Any])
        let groups = try #require(config["groups"] as? [String: [String: Any]])
        let templates = groups.values.flatMap { $0["templates"] as! [String] }.sorted()
        #expect(FactQualityLevelSetting.kinds == templates)
        #expect(FactQualityLevelSetting.levels == [95, 90, 85, 80, 75] && FactQualityLevelSetting.defaultLevel == 90)
    }
}
