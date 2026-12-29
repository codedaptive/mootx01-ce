// AriaV2DreamTests.swift: the direct dream lower lane: strict request, receipts, dreamed tunnel pairs, scheduler status and lower refusal.
import AriaMCPWire
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
// LocusKit declares a ProposeFrame too; the dream report carries this one.
import struct GeniusLocusKit.ProposeFrame
import LocusKit
import NeuronKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
import Testing
@testable import AriaMCP

/// A cycle report with fixed values, standing in for NeuronKit's
/// `DreamingCycleReport`, which has no public initializer.
private struct FakeDreamCycleReport: DreamCycleReportFields {
    let candidatesConsidered: Int
    let proposalsEmitted: [ProposeFrame]
    let dreamedTunnelPairs: [DreamTunnelPair]
    let suppressedDuplicates: Int
    let belowThreshold: Int
}

@Suite("ARIA v2 direct dream lower lane")
struct AriaV2DreamTests {
    @Test("request accepts estate_id, now, and associates; rejects unknown keys and malformed values")
    func strictRequest() throws {
        let estateID = UUID()
        let request = try AriaV2Dream.Request(arguments: .object([
            "estate_id": .string(estateID.uuidString),
        ]))
        #expect(request.estateID == estateID)

        // now and associates are admitted; verify they are accepted
        let withNow = try AriaV2Dream.Request(arguments: .object([
            "now": .string("2026-01-01T00:00:00Z"),
        ]))
        #expect(withNow.now != nil)

        let withAssociates = try AriaV2Dream.Request(arguments: .object([
            "associates": .string("all"),
        ]))
        #expect(withAssociates.associates == "all")

        for value in [
            // unknown key
            JSONValue.object(["estateID": .string(estateID.uuidString)]),
            // malformed uuid
            .object(["estate_id": .string("not-a-uuid")]),
            // malformed now — not a valid ISO 8601 string
            .object(["now": .string("not-a-date")]),
            // unknown associates value — only "off" and "all" are valid
            .object(["associates": .string("banana")]),
        ] {
            #expect(throws: JSONRPCError.self) {
                _ = try AriaV2Dream.Request(arguments: value)
            }
        }
    }

    @Test("completed receipt projects the frozen dream data shape")
    func completedReceipt() async throws {
        let authority = try await dreamAuthority()
        let service = AriaV2Dream.Service(
            authority: authority,
            lower: DreamLower(outcome: .completed(.init(
                candidatesConsidered: 7, proposalsEmitted: ["drawer-a", "drawer-b"],
                suppressedDuplicates: 2, belowThreshold: 1,
                contradictionsProposed: 4, contradictionCandidatesBorderline: 5,
                subjectsBackfilled: 6, associationsWritten: 7,
                associationsNonUniqueProbes: 8))))
        let result = try await service.execute(arguments: .object([:]))
        let data = try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        #expect(data["candidatesConsidered"] == .integer(7))
        #expect(data["proposalsEmitted"] == .array([.string("drawer-a"), .string("drawer-b")]))
        #expect(data["suppressedDuplicates"] == .integer(2))
        #expect(data["belowThreshold"] == .integer(1))
        #expect(data["contradictionsProposed"] == .integer(4))
        #expect(data["contradictionCandidatesBorderline"] == .integer(5))
        #expect(data["subjectsBackfilled"] == .integer(6))
        #expect(data["associationsWritten"] == .integer(7))
        #expect(data["associationsNonUniqueProbes"] == .integer(8))
    }

    @Test("dreamed tunnel pair copies both NeuronKit drawer ids")
    func dreamedTunnelPairConvertsNeuronKitPair() {
        let first = AriaV2Dream.DreamedTunnelPair(
            DreamTunnelPair(sourceDrawerID: "drawer-a", targetDrawerID: "drawer-b"))
        let second = AriaV2Dream.DreamedTunnelPair(
            DreamTunnelPair(sourceDrawerID: "drawer-c", targetDrawerID: "drawer-d"))
        #expect(first.sourceDrawerID == "drawer-a")
        #expect(first.targetDrawerID == "drawer-b")
        #expect(second.sourceDrawerID == "drawer-c")
        #expect(second.targetDrawerID == "drawer-d")
    }

    @Test("receipt lowered from a cycle report carries its dreamed tunnel pairs in order")
    func receiptFromReportCarriesDreamedTunnelPairs() {
        let receipt = AriaV2Dream.CycleReceipt.receipt(
            from: FakeDreamCycleReport(
                candidatesConsidered: 7, proposalsEmitted: [],
                dreamedTunnelPairs: [
                    DreamTunnelPair(sourceDrawerID: "a", targetDrawerID: "b"),
                    DreamTunnelPair(sourceDrawerID: "c", targetDrawerID: "d"),
                ],
                suppressedDuplicates: 3, belowThreshold: 1),
            contradictionsProposed: 4, contradictionCandidatesBorderline: 5,
            subjectsBackfilled: 6, associationsWritten: 7, associationsNonUniqueProbes: 8)
        #expect(receipt.dreamedTunnelPairs == [
            .init(sourceDrawerID: "a", targetDrawerID: "b"),
            .init(sourceDrawerID: "c", targetDrawerID: "d"),
        ])
        #expect(receipt.proposalsEmitted == [])
        #expect(receipt.candidatesConsidered == 7)
        #expect(receipt.suppressedDuplicates == 3)
        #expect(receipt.belowThreshold == 1)
        #expect(receipt.contradictionsProposed == 4)
        #expect(receipt.contradictionCandidatesBorderline == 5)
        #expect(receipt.subjectsBackfilled == 6)
        #expect(receipt.associationsWritten == 7)
        #expect(receipt.associationsNonUniqueProbes == 8)
    }

    @Test("scheduler source status is not replaced by a completed result")
    func schedulerStatus() async throws {
        let service = AriaV2Dream.Service(authority: try await dreamAuthority(), lower: DreamLower(outcome: .alreadyRunning))
        let result = try await service.execute(arguments: .object([:]))
        let error = try #require(result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue)
        #expect(error["code"] == .string("dream_already_running"))
    }

    @Test("lower refusal remains structured and distinct from malformed input")
    func lowerRefusal() async throws {
        let refusal = AriaV2OperationalRefusal(code: "dream_unavailable", message: "Dream engine unavailable.", retryable: true)
        let service = AriaV2Dream.Service(authority: try await dreamAuthority(), lower: DreamLower(refusal: refusal))
        let result = try await service.execute(arguments: .object([:]))
        #expect(result.objectValue?["isError"] == .bool(true))
        #expect(result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue?["code"] == .string("dream_unavailable"))
    }
}
