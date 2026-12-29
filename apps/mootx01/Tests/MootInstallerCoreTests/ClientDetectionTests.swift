// ClientDetectionTests.swift
//
// Swift Testing suite for MCPClient.detectPath and isPresent.
// Covers: non-nil detectPath for all supported entries, isPresent
// false in an empty sandbox, true when the mock probe path exists.
// Uses a temporary directory as a sandboxed home to keep tests
// hermetic — no real ~/.continue or /Applications access. The tests live in
// ClientDetectionTests+DetectPath.swift and ClientDetectionTests+IsPresent.swift.

import Testing
@testable import MootInstallerCore
import Foundation

@Suite("MCPClient detection")
struct ClientDetectionTests {

    // MARK: - Helpers

    func requiredClient(_ id: String) throws -> MCPClient {
        guard let client = MCPClients.supported.first(where: { $0.id == id }) else {
            Issue.record("client '\(id)' not found in MCPClients.supported")
            throw TestFailure()
        }
        return client
    }
}

// Minimal error used to break out of a test helper that discovers a
// missing fixture. Separate from MOOTx01Error because MootInstallerCore
// does not define that enum — this is test-only scaffolding.
private struct TestFailure: Error {}
