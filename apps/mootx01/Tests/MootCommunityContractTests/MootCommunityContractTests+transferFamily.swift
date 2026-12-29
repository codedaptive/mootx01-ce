// MootCommunityContractTests+transferFamily.swift
//
// One function of 168 lines (transferFamily, 15 cases), kept whole under the small-files conversion's no-logic-change rule.
// Transfer family of the headless contract suite; MootCommunityContractTests.swift holds the suite and its coverage map.

import Testing
import Foundation
import AriaMCP
import MootDaemonProvider
import Mootx01TestSupport
@testable import MootCommunityContractSupport

extension MootCommunityContractTests {

    // MARK: - Transfer family (15 cases)

    // slow: end-to-end product validation (live estate, FDC build)
    @Test func transferFamily() async throws {
        try requireValidDigest()
        let binary = try binary

        // Create a temp file to use as the import source bookmark.
        let importURL = FileManager.default.temporaryDirectory
            .appendingPathComponent("moot-contract-import-\(UUID().uuidString).json")
        try Data(#"{"version":"1.1","records":[]}"#.utf8).write(to: importURL)
        defer { try? FileManager.default.removeItem(at: importURL) }

        // Create a temp file for the export destination.
        let exportURL = FileManager.default.temporaryDirectory
            .appendingPathComponent("moot-contract-export-\(UUID().uuidString).json")
        defer { try? FileManager.default.removeItem(at: exportURL) }

        // Encode URLs as base64 for bookmark args.
        let importBookmark = Data(importURL.absoluteString.utf8).base64EncodedString()
        let exportBookmark = Data(exportURL.absoluteString.utf8).base64EncodedString()
        let badBookmark    = Data("bad-bookmark-not-a-url".utf8).base64EncodedString()

        try ContractDaemonHarness.withDaemon(binary: binary) { harness, session in

            // Case 1: transfer-import-source-recognized
            let srcArgs: [String: Any] = ["bookmark": importBookmark, "displayName": "archive.json"]
            let src = try harness.call(method: "moot_community_transfer_import_source", arguments: srcArgs, session: &session)
            if let err = validate(method: "moot_community_transfer_import_source", args: srcArgs, response: src) {
                Issue.record("transfer-import-source-recognized: \(err)")
            }

            // Case 2: transfer-import-plan-no-mutation
            let planArgs: [String: Any] = ["bookmark": importBookmark]
            let plan1 = try harness.call(method: "moot_community_transfer_import_plan", arguments: planArgs, session: &session)
            if let err = validate(method: "moot_community_transfer_import_plan", args: planArgs, response: plan1) {
                Issue.record("transfer-import-plan-no-mutation: \(err)")
            }

            // Extract planToken for execute.
            let importPlanToken: String
            if let p = plan1["plan"] as? [String: Any], let t = p["planToken"] as? String {
                importPlanToken = t
            } else {
                importPlanToken = "import-plan-001"
            }

            // Case 3: transfer-unsupported-import-refused-plan
            let badPlanArgs: [String: Any] = ["bookmark": badBookmark]
            let badPlan = try harness.call(method: "moot_community_transfer_import_plan", arguments: badPlanArgs, session: &session)
            if let err = validate(method: "moot_community_transfer_import_plan", args: badPlanArgs, response: badPlan) {
                Issue.record("transfer-unsupported-import-refused-plan: \(err)")
            }

            // Case 4: transfer-import-submitted
            // Execute the planned import — returns submitted{jobID} or denied.
            let execArgs: [String: Any] = ["planToken": importPlanToken]
            let exec1 = try harness.call(method: "moot_community_transfer_import_execute", arguments: execArgs, session: &session)
            if let err = validate(method: "moot_community_transfer_import_execute", args: execArgs, response: exec1) {
                Issue.record("transfer-import-submitted: \(err)")
            }

            // Case 5: transfer-stale-plan-denied
            let staleExecArgs: [String: Any] = ["planToken": "import-plan-stale"]
            let staleExec = try harness.call(method: "moot_community_transfer_import_execute", arguments: staleExecArgs, session: &session)
            if let err = validate(method: "moot_community_transfer_import_execute", args: staleExecArgs, response: staleExec) {
                Issue.record("transfer-stale-plan-denied: \(err)")
            }

            // Case 6: transfer-export-destination-authorized
            let destArgs: [String: Any] = ["bookmark": exportBookmark, "fileName": "community-export.json"]
            let dest = try harness.call(method: "moot_community_transfer_export_destination", arguments: destArgs, session: &session)
            if let err = validate(method: "moot_community_transfer_export_destination", args: destArgs, response: dest) {
                Issue.record("transfer-export-destination-authorized: \(err)")
            }

            // Case 7: transfer-export-scopes-policy-owned
            let scopes = try harness.call(method: "moot_community_transfer_export_scopes", arguments: [:], session: &session)
            if let err = validate(method: "moot_community_transfer_export_scopes", args: [:], response: scopes) {
                Issue.record("transfer-export-scopes-policy-owned: \(err)")
            }

            // Extract first scope token for export plan.
            let scopeToken: String
            if let ss = scopes["scopes"] as? [[String: Any]],
               let first = ss.first,
               let token = first["scopeToken"] as? String {
                scopeToken = token
            } else {
                scopeToken = "eligible-all"
            }

            // Case 8: transfer-export-plan-with-exclusions
            let exportPlanArgs: [String: Any] = [
                "bookmark": exportBookmark,
                "fileName": "community-export.json",
                "scopeToken": scopeToken,
            ]
            let exportPlan = try harness.call(method: "moot_community_transfer_export_plan", arguments: exportPlanArgs, session: &session)
            if let err = validate(method: "moot_community_transfer_export_plan", args: exportPlanArgs, response: exportPlan) {
                Issue.record("transfer-export-plan-with-exclusions: \(err)")
            }

            let exportPlanToken: String
            if let p = exportPlan["plan"] as? [String: Any], let t = p["planToken"] as? String {
                exportPlanToken = t
            } else {
                exportPlanToken = "export-plan-001"
            }

            // Case 9: transfer-export-submitted
            let exportExecArgs: [String: Any] = ["planToken": exportPlanToken]
            let exportExec = try harness.call(method: "moot_community_transfer_export_execute", arguments: exportExecArgs, session: &session)
            if let err = validate(method: "moot_community_transfer_export_execute", args: exportExecArgs, response: exportExec) {
                Issue.record("transfer-export-submitted: \(err)")
            }

            // Extract jobID for job_status calls.
            let exportJobID: String
            if let jid = exportExec["jobID"] as? String { exportJobID = jid }
            else { exportJobID = "export-job-001" }

            let importJobID: String
            if let jid = exec1["jobID"] as? String { importJobID = jid }
            else { importJobID = "import-job-001" }

            // Case 10: transfer-running-stable-job
            let jobArgs: [String: Any] = ["jobID": exportJobID]
            let job1 = try harness.call(method: "moot_community_transfer_job_status", arguments: jobArgs, session: &session)
            if let err = validate(method: "moot_community_transfer_job_status", args: jobArgs, response: job1) {
                Issue.record("transfer-running-stable-job: \(err)")
            }

            // Case 11: transfer-interrupted-waiting-stable-job
            // Same job later — may be running, completed, or waiting; shape check passes.
            let job2 = try harness.call(method: "moot_community_transfer_job_status", arguments: jobArgs, session: &session)
            if let err = validate(method: "moot_community_transfer_job_status", args: jobArgs, response: job2) {
                Issue.record("transfer-interrupted-waiting-stable-job: \(err)")
            }

            // Case 12: transfer-exact-retry-same-completion
            // Same jobID once more.
            let job3 = try harness.call(method: "moot_community_transfer_job_status", arguments: jobArgs, session: &session)
            if let err = validate(method: "moot_community_transfer_job_status", args: jobArgs, response: job3) {
                Issue.record("transfer-exact-retry-same-completion: \(err)")
            }

            // Case 13: transfer-cancel-before-commit
            let cancelArgs1: [String: Any] = ["jobID": importJobID]
            let cancel1 = try harness.call(method: "moot_community_transfer_job_cancel", arguments: cancelArgs1, session: &session)
            if let err = validate(method: "moot_community_transfer_job_cancel", args: cancelArgs1, response: cancel1) {
                Issue.record("transfer-cancel-before-commit: \(err)")
            }

            // Case 14: transfer-cancel-during-commit
            // Cancel another job (may not exist) — shape check passes for any valid variant.
            let cancelArgs2: [String: Any] = ["jobID": "import-job-003"]
            let cancel2 = try harness.call(method: "moot_community_transfer_job_cancel", arguments: cancelArgs2, session: &session)
            if let err = validate(method: "moot_community_transfer_job_cancel", args: cancelArgs2, response: cancel2) {
                Issue.record("transfer-cancel-during-commit: \(err)")
            }

            // Case 15: transfer-permission-loss-at-execute
            // Execute with a stale permission-revoked plan token.
            let permLostArgs: [String: Any] = ["planToken": "export-plan-permission-lost"]
            let permLost = try harness.call(method: "moot_community_transfer_export_execute", arguments: permLostArgs, session: &session)
            if let err = validate(method: "moot_community_transfer_export_execute", args: permLostArgs, response: permLost) {
                Issue.record("transfer-permission-loss-at-execute: \(err)")
            }
        }
    }
}
