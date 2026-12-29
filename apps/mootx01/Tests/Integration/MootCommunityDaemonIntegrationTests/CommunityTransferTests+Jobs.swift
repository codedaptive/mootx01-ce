// CommunityTransferTests+Jobs.swift
//
// Job status across a restart, cancel before commit, and idempotent planToken re-submit (CORE-07 transfer).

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

    // MARK: - jobStatus stable across coordinator restart

    @Test("D1-T11: jobStatus survives coordinator restart (reads from sidecar)")
    func jobStatusSurvivesRestart() async throws {
        let scratch = try await TransferScratch()
        defer { scratch.remove() }
        let coord1 = scratch.makeCoordinator()

        let seedURL = try scratch.writeSeedFile(recordCount: 2, prefix: "restart-t11")
        let planResult = await coord1.importPlan(bookmark: Data(seedURL.absoluteString.utf8), now: testNow)
        guard let planToken = extractPlanToken(planResult) else {
            Issue.record("planToken missing"); return
        }
        let execResult = await coord1.importExecute(planToken: planToken, now: testNow)
        guard let jobID = extractJobID(execResult) else {
            Issue.record("jobID missing"); return
        }
        guard let _ = await pollJobToCompletion(coord: coord1, jobID: jobID) else {
            Issue.record("Job timed out on first coordinator"); return
        }

        // Create a NEW coordinator backed by the SAME layoutURL.
        let coord2 = scratch.makeCoordinator()

        let statusResult = await coord2.jobStatus(jobID: jobID)
        #expect(structuredField(statusResult, "outcome") == "status",
                "Expected status, got \(String(describing: structuredField(statusResult, "outcome")))")

        guard case .object(let statusObj) = statusResult,
              case .object(let statusSC) = statusObj["structuredContent"],
              case .string(let echoedJobID) = statusSC["jobID"] else {
            Issue.record("jobID not echoed in status response"); return
        }
        #expect(echoedJobID == jobID, "jobID echo invariant violated")

        guard case .object(let js) = statusSC["jobState"],
              case .string(let state) = js["state"] else {
            Issue.record("jobState.state missing"); return
        }
        #expect(state == "completed" || state == "failed",
                "Expected terminal state from sidecar, got \(state)")
    }

    // MARK: - cancel before commit

    @Test("D1-T12: cancel immediately after submission → cancelled or alreadyComplete")
    func cancelBeforeCommit() async throws {
        let scratch = try await TransferScratch()
        defer { scratch.remove() }
        let coord = scratch.makeCoordinator()

        let seedURL = try scratch.writeSeedFile(recordCount: 1, prefix: "cancel-t12")
        let planResult = await coord.importPlan(bookmark: Data(seedURL.absoluteString.utf8), now: testNow)
        guard let planToken = extractPlanToken(planResult) else {
            Issue.record("planToken missing"); return
        }
        let execResult = await coord.importExecute(planToken: planToken, now: testNow)
        guard let jobID = extractJobID(execResult) else {
            Issue.record("jobID missing"); return
        }
        // Cancel immediately after submission.
        let cancelResult = await coord.jobCancel(jobID: jobID)
        let cancelOutcome = structuredField(cancelResult, "outcome")
        // The job may have completed before the cancel arrived (fast path with 1 record).
        #expect(
            cancelOutcome == "cancelled" || cancelOutcome == "alreadyComplete",
            "Unexpected cancel outcome: \(String(describing: cancelOutcome))"
        )
    }

    // MARK: - exact planToken re-submit → same jobID

    @Test("D1-T13: exact planToken re-submit returns same jobID (idempotency)")
    func exactPlanTokenResubmitIdempotent() async throws {
        let scratch = try await TransferScratch()
        defer { scratch.remove() }
        let coord = scratch.makeCoordinator()
        let seedURL = try scratch.writeSeedFile(recordCount: 2, prefix: "retry-t13")
        let planResult = await coord.importPlan(bookmark: Data(seedURL.absoluteString.utf8), now: testNow)
        guard let planToken = extractPlanToken(planResult) else {
            Issue.record("planToken missing"); return
        }
        let result1 = await coord.importExecute(planToken: planToken, now: testNow)
        guard let jobID1 = extractJobID(result1) else {
            Issue.record("First execute: jobID missing"); return
        }
        let result2 = await coord.importExecute(planToken: planToken, now: testNow)
        guard let jobID2 = extractJobID(result2) else {
            Issue.record("Second execute: jobID missing"); return
        }
        #expect(jobID1 == jobID2, "Idempotency violated: \(jobID1) != \(jobID2)")
    }
}
