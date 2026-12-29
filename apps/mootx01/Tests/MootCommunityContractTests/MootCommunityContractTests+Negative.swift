// MootCommunityContractTests+Negative.swift
//
// Negative tests (N-01, N-02) of the headless contract suite. MootCommunityContractTests.swift holds the suite and its coverage map.

import Testing
import Foundation
import AriaMCP
import MootDaemonProvider
import Mootx01TestSupport
@testable import MootCommunityContractSupport

extension MootCommunityContractTests {

    // MARK: - Negative tests

    // slow: end-to-end product validation (live estate, FDC build)
    @Test func negativeTests() async throws {
        let binary = try binary

        let harness = try await SharedContractDaemon.shared.harness(binary: binary)
        var session = try harness.authenticate()

        // N-01: unknown method → methodNotFound (-32601)
        do {
            _ = try harness.call(method: "moot_community_no_such_method", arguments: [:], session: &session)
            Issue.record("N-01: expected jsonRPCError for unknown method")
        } catch HarnessError.jsonRPCError(let code, _) {
            // JSON-RPC -32601 is methodNotFound.
            if code != -32601 {
                Issue.record("N-01: expected code -32601 (methodNotFound), got \(code)")
            }
        } catch {
            Issue.record("N-01: unexpected error type: \(error)")
        }

        // N-02: unknown argument field → invalidParams (-32602)
        do {
            _ = try harness.call(
                method: "moot_community_contract_identity",
                arguments: ["unknownField": "value"],
                session: &session
            )
            Issue.record("N-02: expected jsonRPCError for unknown argument field")
        } catch HarnessError.jsonRPCError(let code, _) {
            if code != -32602 {
                Issue.record("N-02: expected code -32602 (invalidParams), got \(code)")
            }
        } catch {
            Issue.record("N-02: unexpected error type: \(error)")
        }
    }
}
