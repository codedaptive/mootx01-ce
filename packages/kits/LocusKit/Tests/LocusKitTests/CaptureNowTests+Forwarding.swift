import Foundation
import SubstrateTypes
import Testing
@testable import LocusKit

extension CaptureNowTests {
    @Test("source transactions forward the store caller's instant",
          arguments: ["mutateState", "reanchorGated", "mutateAdjective", "expungeGated"])
    func sourceTransactionForwardsCallerNow(_ operation: String) async throws {
        let log = InstantLog()
        let estate = try await observedSQLiteEstate(log)
        let drawer = try await estate.capture(captureFrame("forwarding"), now: captureNowCaller)
        let before = log.all.count

        switch operation {
        case "mutateState":
            try await estate.store.mutateState(drawerId: drawer.id, to: .contested, via: .contest,
                                               changedBy: "test", now: captureNowAuthored)
        case "reanchorGated":
            try await estate.store.reanchorGated(drawerId: drawer.id, toRoom: "forwarded-room",
                                                  changedBy: "test", now: captureNowAuthored)
        case "mutateAdjective":
            let adjective = drawer.adjectiveBitmap | (Int64(AdjectiveSensitivity.elevated.rawValue) << 6)
            try await estate.store.mutateAdjective(drawerId: drawer.id, newAdjective: adjective,
                                                    changedBy: "test", now: captureNowAuthored)
        case "expungeGated":
            try await estate.store.expungeGated(drawerId: drawer.id, changedBy: "test", now: captureNowAuthored)
        default:
            Issue.record("Unknown operation: \(operation)")
            return
        }

        let received = Array(log.all.dropFirst(before))
        #expect(received.count >= 2, "observe and finish must both receive an instant")
        #expect(received.allSatisfy { $0 == captureNowAuthored })
    }

    @Test("store writes forward the caller's instant",
          arguments: ["setSubjectRepresentation", "setAnomalousFlag", "patchDatasetHandleSignatures",
                      "insertRecallTraces", "setSSCFacts", "setSpanIndexed", "setFactsExtracted",
                      "setFactsExtractedIfContentMatches", "markFactExtractionRejected", "markFactExtractionSettled"])
    func storeWritesForwardCallerNow(_ operation: String) async throws {
        let log = InstantLog()
        let estate = try await observedSQLiteEstate(log)
        let drawer: Drawer
        if operation == "patchDatasetHandleSignatures" {
            drawer = try await estate.captureDatasetHandle(
                datasetId: UUID(), columns: [], rowCount: 0, sourceDescription: "test",
                wing: "Dataset Wing", room: "dataset-room", addedBy: "test",
                latticeAnchor: LatticeAnchor(udcCode: "004"), now: captureNowCaller)
        } else {
            drawer = try await estate.capture(captureFrame("store forwarding"), now: captureNowCaller)
        }
        if operation == "markFactExtractionRejected" || operation == "markFactExtractionSettled" {
            let registry = FactExtractorModelStore(storage: await estate.store.storage)
            try await registry.upsert(FactExtractorModelRow(
                recipeID: "test-recipe", providerID: "test-provider", modelID: "test-model",
                modelVersion: "r1", schemaVersion: "kgfact-extraction-v1", extractorKind: "closure",
                maximumInputCharacters: 16_384, maximumFactsPerSource: 16))
            _ = try await registry.activate(recipeID: "test-recipe")
        }
        let before = log.all.count

        switch operation {
        case "setSubjectRepresentation":
            try await estate.setSubjectRepresentation(drawerId: drawer.id, subject: "subject",
                                                      pipelineVersion: "v1", at: captureNowAuthored)
        case "setAnomalousFlag":
            try await estate.setAnomalousFlag(drawerId: drawer.id, anomalous: true, now: captureNowAuthored)
        case "patchDatasetHandleSignatures":
            _ = try await estate.patchDatasetHandleSignatures(rowID: drawer.id, tableSignature: "abc",
                                                             columnSignatures: [:], now: captureNowAuthored)
        case "insertRecallTraces":
            try await estate.insertRecallTraces(
                [RecallTraceItem(id: "trace", target: drawer.id, recalledAt: captureNowAuthored)], now: captureNowAuthored)
        case "setSSCFacts":
            try await estate.setSSCFacts("kind: note", for: drawer.id, now: captureNowAuthored)
        case "setSpanIndexed":
            try await estate.setSpanIndexed(drawerId: drawer.id, now: captureNowAuthored)
        case "setFactsExtracted":
            try await estate.setFactsExtracted(drawerId: drawer.id, now: captureNowAuthored)
        case "setFactsExtractedIfContentMatches":
            #expect(try await estate.setFactsExtracted(
                drawerId: drawer.id, ifContentMatches: drawer.content, now: captureNowAuthored) == 1)
        case "markFactExtractionRejected":
            #expect(try await estate.markFactExtractionRejected(
                sourceID: drawer.id, expectedContent: drawer.content, recipeID: "test-recipe",
                now: captureNowAuthored) == 1)
        case "markFactExtractionSettled":
            #expect(try await estate.markFactExtractionSettled(
                sourceID: drawer.id, expectedContent: drawer.content, recipeID: "test-recipe",
                now: captureNowAuthored) == 1)
        default:
            Issue.record("Unknown operation: \(operation)")
            return
        }

        let received = Array(log.all.dropFirst(before))
        #expect(received.count >= 1)
        #expect(received.allSatisfy { $0 == captureNowAuthored })
    }
}
