import Foundation
import Testing
@testable import GeniusLocusKit

@Suite("Fact extraction off")
struct FactExtractionOffTests {
@Test(arguments: ["fresh", "migrated", "on", "rowDisabled"])
func factExtractionIsOffForEveryEstate(_ estate: String) async throws {
    let (kit, handle) = try await factOffEstate(migrated: estate == "migrated")
    if estate == "on" {
        try await kit.provisionPreference(.factExtraction, .on, for: handle, now: factOffNow)
    }
    if estate == "rowDisabled" {
        try await kit.setWorkerPreferenceJSON(key: "feature_preference.fact-extraction",
            value: #"{"taskId":"fact-extraction","enabled":false}"#, for: handle, now: factOffNow)
    }
    if estate == "migrated" {
        #expect(try await kit.preferenceTable(for: handle).setting("fact_extraction") == "off")
    }
    _ = try await factOffCapture(kit, handle)
    let calls = FactOffCalls()
    _ = try await kit.activateFactExtractor(FactOffExtractor(calls: calls), recipeID: "fact-off", for: handle)
    let initialFacts = try await kit.recallKGFacts(handle).count
    let status = try await kit.factExtractionWorkStatus(handle, now: factOffNow)
    #expect(status.disabled == 1)
    #expect(status.runnable == 0)
    #expect(status.workerReason == "featureDisabled")
    #expect(try await kit.dutyDebt(.factExtraction, in: handle, now: factOffNow) == 0)
    if let _ = try await kit.prepareFactExtractionBatch(handle, limit: 16, now: factOffNow) {
        Issue.record("fact extraction must not prepare work")
    }
    _ = try await kit.enqueueDuty(.factExtraction, in: handle, now: factOffNow)
    let report = try await kit.drainDuty(.factExtraction, in: handle, now: factOffNow)
    #expect(report.unitsPaid == 0)
    #expect(await calls.count == 0)
    #expect(try await kit.recallKGFacts(handle).count == initialFacts)
    try await kit.close(handle)
}

@Test
func factExtractionOpensWhenTheSetterEnablesIt() async throws {
    let (kit, handle) = try await factOffEstate(migrated: false)
    try await kit.setFactExtractionEnabled(true, for: handle, now: factOffNow)
    _ = try await factOffCapture(kit, handle)
    _ = try await kit.activateFactExtractor(FactOffExtractor(calls: FactOffCalls()), recipeID: "fact-off", for: handle)
    let status = try await kit.factExtractionWorkStatus(handle, now: factOffNow)
    #expect(status.disabled == 0)
    #expect(status.workerReason != "featureDisabled")
    try await kit.close(handle)
}

@Test(arguments: [false, true])
func latticeScoresWithFactExtractionOff(_ storedOff: Bool) async throws {
    let (kit, handle) = try await factOffEstate(migrated: false)
    if storedOff { try await kit.provisionPreference(.factExtraction, .off, for: handle, now: factOffNow) }
    let source = try await factOffCapture(kit, handle)
    try await activateFactOffScorer(kit, handle)
    #expect(try await kit.enqueueDuty(.latticeScore, in: handle, now: factOffNow))
    let report = try await kit.drainDuty(.latticeScore, in: handle, now: factOffNow)
    #expect(report.unitsPaid == 1)
    let scores = try await kit.reviewActiveLatticeScores(handle, sourceIDs: [source.id])
    #expect(scores.map(\.suggestedCode) == ["600"])
    try await kit.close(handle)
}
}
