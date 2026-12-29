// McpOneShot+Settle.swift
//
// One-shot MCP-over-stdio: handshake spacing. Overview: McpOneShot.swift.

import Foundation

extension McpOneShot {

    /// Production handshake spacing with a readiness seam for subprocess tests.
    internal struct Settle: Sendable {
        /// Allow the server to process initialize before initialized and the call.
        let afterInitialize: Duration
        /// Allow the server to process the call before stdin closes to signal EOF.
        let afterCall: Duration
        /// Test-only event wait after the first write; throwing stops subsequent
        /// writes when readiness cannot be established. Production uses nil.
        let afterInitializeWait: (@Sendable () async throws -> Void)?

        /// Local production servers receive time to process both handshake stages.
        static let production = Settle(
            afterInitialize: .milliseconds(100), afterCall: .milliseconds(500), afterInitializeWait: nil)
        /// Stub servers consume buffered frames through EOF without settling.
        static let none = Settle(afterInitialize: .zero, afterCall: .zero, afterInitializeWait: nil)
    }
}
