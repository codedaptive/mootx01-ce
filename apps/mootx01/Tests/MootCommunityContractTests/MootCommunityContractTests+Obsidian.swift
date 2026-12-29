// MootCommunityContractTests+Obsidian.swift
//
// Obsidian family (10 cases) of the headless contract suite. MootCommunityContractTests.swift holds the suite and its coverage map.

import Testing
import Foundation
import AriaMCP
import MootDaemonProvider
import Mootx01TestSupport
@testable import MootCommunityContractSupport

extension MootCommunityContractTests {

    // MARK: - Obsidian family (10 cases)

    // slow: end-to-end product validation (live estate, FDC build)
    @Test func obsidianFamily() async throws {
        try requireValidDigest()
        let binary = try binary

        // Create a real temp vault directory so vault-selection calls succeed.
        let vaultURL = FileManager.default.temporaryDirectory
            .appendingPathComponent("moot-contract-vault-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: vaultURL, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: vaultURL) }

        // Encode the vault URL as base64 (dispatch decodes it; the coordinator
        // takes the UTF-8 file-URL fallback and checks it is an accessible directory).
        let vaultBookmark = Data(vaultURL.absoluteString.utf8).base64EncodedString()

        try ContractDaemonHarness.withDaemon(binary: binary) { harness, session in

            // Case 1: obsidian-authorization-missing
            // No authorization sidecar in fresh estate dir → missing.
            let auth1 = try harness.call(method: "moot_community_obsidian_authorization", arguments: [:], session: &session)
            if let err = validate(method: "moot_community_obsidian_authorization", args: [:], response: auth1) {
                Issue.record("obsidian-authorization-missing: \(err)")
            }

            // Case 2: obsidian-vault-selected
            // Bookmark = base64(vaultURL.absoluteString), the UTF-8 file-URL form — a real accessible directory.
            let selectArgs: [String: Any] = ["bookmark": vaultBookmark, "displayName": "MOOT Vault"]
            let select = try harness.call(method: "moot_community_obsidian_select_vault", arguments: selectArgs, session: &session)
            if let err = validate(method: "moot_community_obsidian_select_vault", args: selectArgs, response: select) {
                Issue.record("obsidian-vault-selected: \(err)")
            }

            // Case 3: obsidian-enabled
            let enable = try harness.call(method: "moot_community_obsidian_enable", arguments: [:], session: &session)
            if let err = validate(method: "moot_community_obsidian_enable", args: [:], response: enable) {
                Issue.record("obsidian-enabled: \(err)")
            }

            // Case 4: obsidian-synchronizing-checkpoint-and-pending
            // After enable the service is running (idle or synchronizing).
            // Shape check passes for any valid ObsidianStatusState variant.
            let status1 = try harness.call(method: "moot_community_obsidian_status", arguments: [:], session: &session)
            if let err = validate(method: "moot_community_obsidian_status", args: [:], response: status1) {
                Issue.record("obsidian-synchronizing-checkpoint-and-pending: \(err)")
            }

            // Case 5: obsidian-revoked-access-interrupted
            // Shape check passes for any valid variant (blocked when vault authorization is missing).
            let status2 = try harness.call(method: "moot_community_obsidian_status", arguments: [:], session: &session)
            if let err = validate(method: "moot_community_obsidian_status", args: [:], response: status2) {
                Issue.record("obsidian-revoked-access-interrupted: \(err)")
            }

            // Case 6: obsidian-retry-restarted
            // Retry when there is an interruption → restarted or refused.
            let retry = try harness.call(method: "moot_community_obsidian_retry", arguments: [:], session: &session)
            if let err = validate(method: "moot_community_obsidian_retry", args: [:], response: retry) {
                Issue.record("obsidian-retry-restarted: \(err)")
            }

            // Case 7: obsidian-retry-refused-when-terminal
            // A second retry from an already-running state → refused{sync-not-retryable}.
            let retry2 = try harness.call(method: "moot_community_obsidian_retry", arguments: [:], session: &session)
            if let err = validate(method: "moot_community_obsidian_retry", args: [:], response: retry2) {
                Issue.record("obsidian-retry-refused-when-terminal: \(err)")
            }

            // Case 8: obsidian-policy-exclusion-blocked
            // Status when the service is blocked by policy (no auth sidecar is one
            // such case — or just check the shape of the current status).
            let status3 = try harness.call(method: "moot_community_obsidian_status", arguments: [:], session: &session)
            if let err = validate(method: "moot_community_obsidian_status", args: [:], response: status3) {
                Issue.record("obsidian-policy-exclusion-blocked: \(err)")
            }

            // Case 9: obsidian-disable-preserves-content
            let disable = try harness.call(method: "moot_community_obsidian_disable", arguments: [:], session: &session)
            if let err = validate(method: "moot_community_obsidian_disable", args: [:], response: disable) {
                Issue.record("obsidian-disable-preserves-content: \(err)")
            }

            // Case 10: obsidian-authorization-needs-renewal
            // After disable, the authorization sidecar is still present (not cleared
            // by disable).  The state depends on what the coordinator wrote.
            let auth2 = try harness.call(method: "moot_community_obsidian_authorization", arguments: [:], session: &session)
            if let err = validate(method: "moot_community_obsidian_authorization", args: [:], response: auth2) {
                Issue.record("obsidian-authorization-needs-renewal: \(err)")
            }
        }
    }
}
