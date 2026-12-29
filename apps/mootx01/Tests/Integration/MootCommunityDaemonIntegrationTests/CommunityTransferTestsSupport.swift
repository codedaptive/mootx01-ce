// CommunityTransferTestsSupport.swift
//
// JSON extraction, estate-count and job-polling helpers shared by the
// CommunityTransferTests files.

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
import ServingLib

// MARK: - JSON extraction helpers

/// Assert content array is a non-empty text frame (wire shape invariant).
func assertContentFrame(_ result: JSONValue) -> Bool {
    guard case .object(let obj) = result,
          case .array(let content) = obj["content"],
          !content.isEmpty,
          case .object(let frame) = content[0],
          case .string("text") = frame["type"],
          case .string = frame["text"] else { return false }
    return true
}

/// Extract the nested "plan" dict from a planned outcome.
func extractPlan(_ result: JSONValue) -> JSONValue? {
    guard case .object(let obj) = result,
          case .object(let sc) = obj["structuredContent"],
          let plan = sc["plan"] else { return nil }
    return plan
}

/// Extract planToken from an importPlan or exportPlan result.
///
/// The planToken lives at result.structuredContent.plan.planToken.
func extractPlanToken(_ result: JSONValue) -> String? {
    guard let plan = extractPlan(result),
          case .object(let p) = plan,
          case .string(let token) = p["planToken"] else { return nil }
    return token
}

/// Extract jobID from a submitted execution result.
func extractJobID(_ result: JSONValue) -> String? {
    guard case .object(let obj) = result,
          case .object(let sc) = obj["structuredContent"],
          case .string(let id) = sc["jobID"] else { return nil }
    return id
}

/// Count drawers in the estate using RecallFrame. Used for mutation-detection assertions.
func estateDrawerCount(_ kit: GeniusLocusKit, _ handle: EstateHandle) async throws -> Int {
    let drawers = try await kit.recall(
        handle,
        RecallFrame(
            filterChain: [
                .currentlyBelieve,
                .any([.trustworthy, .requiresConfirmation]),
                .sensitivityAtMost(.secret),
            ],
            hydrationLevel: .structured,
            limit: 10_000_000
        ),
        now: testNow
    )
    return drawers.count
}

/// Poll the coordinator's pull-only job status until a terminal state appears.
/// The ten-second deadline bounds failure only; terminal state returns immediately.
func pollJobToCompletion(
    coord: CommunityTransferCoordinator,
    jobID: String,
    timeout: Duration = .seconds(10)
) async -> String? {
    let deadline = ContinuousClock.now.advanced(by: timeout)
    while true {
        let statusResult = await coord.jobStatus(jobID: jobID)
        if case .object(let obj) = statusResult,
           case .object(let sc) = obj["structuredContent"],
           case .object(let js) = sc["jobState"],
           case .string(let state) = js["state"],
           state == "completed" || state == "failed" || state == "cancelled" {
            return state
        }
        guard ContinuousClock.now < deadline else { return nil }
        await Task.yield()
    }
}
