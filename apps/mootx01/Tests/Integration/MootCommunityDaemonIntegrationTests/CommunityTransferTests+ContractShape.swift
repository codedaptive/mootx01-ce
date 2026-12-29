// CommunityTransferTests+ContractShape.swift
//
// Unknown argument fields fail closed; every transfer endpoint returns the contract shape (CORE-07 transfer).

import Testing
import Foundation
@testable import MootCommunityDaemon
import AriaMCP
import Mootx01TestSupport
import LocusKit
import GeniusLocusKit
import VaultKit
import PersistenceKit
import PersistenceKitInMemory

extension CommunityTransferTests {

    // MARK: - unknown fields fail closed

    @Test("D1-T14: unknown argument fields are rejected with an error (fail-closed)")
    func unknownFieldsFailClosed() async throws {
        let scratch = try await TransferScratch()
        defer { scratch.remove() }
        let dispatch = scratch.makeDispatch()

        await #expect(throws: (any Error).self) {
            _ = try await dispatch.dispatch(
                name: "moot_community_transfer_import_source",
                arguments: .object([
                    "bookmark": .string("dGVzdA=="),
                    "displayName": .string("test"),
                    "HACK": .string("injected"),
                ]), recallPolicy: .noGrant
            )
        }

        await #expect(throws: (any Error).self) {
            _ = try await dispatch.dispatch(
                name: "moot_community_transfer_import_plan",
                arguments: .object([
                    "bookmark": .string("dGVzdA=="),
                    "INJECTED": .string("evil"),
                ]), recallPolicy: .noGrant
            )
        }

        await #expect(throws: (any Error).self) {
            _ = try await dispatch.dispatch(
                name: "moot_community_transfer_import_execute",
                arguments: .object([
                    "planToken": .string("abc:def"),
                    "extra": .string("extra"),
                ]), recallPolicy: .noGrant
            )
        }

        await #expect(throws: (any Error).self) {
            _ = try await dispatch.dispatch(
                name: "moot_community_transfer_job_status",
                arguments: .object([
                    "jobID": .string("some-id"),
                    "UNKNOWN": .string("x"),
                ]), recallPolicy: .noGrant
            )
        }

        await #expect(throws: (any Error).self) {
            _ = try await dispatch.dispatch(
                name: "moot_community_transfer_export_scopes",
                arguments: .object(["unexpectedField": .string("value")]), recallPolicy: .noGrant
            )
        }
    }

    // MARK: - contract shape validation

    @Test("D1-T15: all transfer endpoints return {content, structuredContent} with outcome field")
    func contractShapeValid() async throws {
        let scratch = try await TransferScratch()
        defer { scratch.remove() }
        let coord = scratch.makeCoordinator()
        let dirBookmark = Data(scratch.destDirURL.absoluteString.utf8)

        let seedURL = try scratch.writeSeedFile(recordCount: 1)
        let seedBookmark = Data(seedURL.absoluteString.utf8)

        let sourceResult = await coord.importSource(bookmark: seedBookmark, displayName: "test")
        #expect(assertContentFrame(sourceResult), "importSource response shape invalid")
        #expect(structuredField(sourceResult, "outcome") != nil, "importSource outcome missing")

        let planResult = await coord.importPlan(bookmark: seedBookmark, now: testNow)
        #expect(assertContentFrame(planResult), "importPlan response shape invalid")
        #expect(structuredField(planResult, "outcome") != nil, "importPlan outcome missing")

        let destResult = await coord.exportDestination(bookmark: dirBookmark, fileName: "test.json")
        #expect(assertContentFrame(destResult), "exportDestination response shape invalid")
        #expect(structuredField(destResult, "outcome") != nil, "exportDestination outcome missing")

        let scopesResult = await coord.exportScopes(now: testNow)
        #expect(assertContentFrame(scopesResult), "exportScopes response shape invalid")

        let exportPlanResult = await coord.exportPlan(
            bookmark: dirBookmark, fileName: "test.json", scopeToken: "eligible-all",
            now: testNow
        )
        #expect(assertContentFrame(exportPlanResult), "exportPlan response shape invalid")
        #expect(structuredField(exportPlanResult, "outcome") != nil, "exportPlan outcome missing")

        let statusResult = await coord.jobStatus(jobID: "nonexistent-job-id")
        #expect(assertContentFrame(statusResult), "jobStatus response shape invalid")
        #expect(structuredField(statusResult, "outcome") == "notFound",
                "Expected notFound for unknown job")

        let cancelResult = await coord.jobCancel(jobID: "nonexistent-job-id")
        #expect(assertContentFrame(cancelResult), "jobCancel response shape invalid")
        #expect(structuredField(cancelResult, "outcome") == "notFound",
                "Expected notFound for unknown job")
    }
}
