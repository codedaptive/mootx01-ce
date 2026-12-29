import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

/// End-to-end coverage for the server: initialize, tools/list, and
/// tools/call against a live in-memory GeniusLocusKit estate. The
/// tests construct the dispatcher directly (no stdio loop) and pass
/// JSON-RPC requests through `ARIA_MCPDispatcher.handle(_:)`.
/// This file holds initialize, protocol-version negotiation, ping and
/// notifications; tools/list and tools/call are in `ServerTests+ToolsListAndCall.swift`,
/// the estate_ping build serial and the advisories in `ServerTests+EstateAdvisories.swift`,
/// and the shared dispatcher builder in `ServerTests+Support.swift`.
///
/// `.serialized`: every case opens a live in-memory estate and drives
/// the dispatcher end-to-end; concurrent estates contend under parallel
/// execution, so the suite runs one case at a time.
@Suite("Server dispatch", .serialized)
struct ServerTests {

    // MARK: - initialize

    @Test func testInitializeReturnsServerInfo() async throws {
        let dispatcher = try await makeDispatcher()
        let request = JSONRPCRequest(
            id: .integer(1),
            method: "initialize",
            params: .object(["protocolVersion": .string("2024-11-05")])
        )
        let rawResponse = await dispatcher.handle(request)
        let response = try #require(rawResponse)
        guard case .result(let result) = response.payload else {
            Issue.record("initialize returned error: \(response.payload)")
            return
        }
        let object = try #require(result.objectValue)
        #expect(object["protocolVersion"] == .string("2024-11-05"))
        let info = try #require(object["serverInfo"]?.objectValue)
        #expect(info["name"] == .string("ARIA_MCP"))
        let capabilities = try #require(object["capabilities"]?.objectValue)
        #expect(capabilities["tools"] != nil)
    }

    // MARK: - Protocol-version negotiation

    /// A client requesting a supported version gets that exact version echoed.
    @Test func testInitializeSupportedVersion2024_11_05EchoedExactly() async throws {
        let dispatcher = try await makeDispatcher()
        let request = JSONRPCRequest(
            id: .integer(100),
            method: "initialize",
            params: .object(["protocolVersion": .string("2024-11-05")])
        )
        let rawResponse = await dispatcher.handle(request)
        let response = try #require(rawResponse)
        guard case .result(let result) = response.payload else {
            Issue.record("initialize returned error: \(response.payload)")
            return
        }
        #expect(result.objectValue?["protocolVersion"] == .string("2024-11-05"))
    }

    /// A client requesting the second supported version (2025-03-26) gets it echoed.
    @Test func testInitializeSupportedVersion2025_03_26EchoedExactly() async throws {
        let dispatcher = try await makeDispatcher()
        let request = JSONRPCRequest(
            id: .integer(101),
            method: "initialize",
            params: .object(["protocolVersion": .string("2025-03-26")])
        )
        let rawResponse = await dispatcher.handle(request)
        let response = try #require(rawResponse)
        guard case .result(let result) = response.payload else {
            Issue.record("initialize returned error: \(response.payload)")
            return
        }
        #expect(result.objectValue?["protocolVersion"] == .string("2025-03-26"))
    }

    /// Claude Desktop's version (2025-11-25) is echoed exactly.
    @Test func testInitializeSupportedVersion2025_11_25EchoedExactly() async throws {
        let dispatcher = try await makeDispatcher()
        let request = JSONRPCRequest(
            id: .integer(105),
            method: "initialize",
            params: .object(["protocolVersion": .string("2025-11-25")])
        )
        let rawResponse = await dispatcher.handle(request)
        let response = try #require(rawResponse)
        guard case .result(let result) = response.payload else {
            Issue.record("initialize returned error: \(response.payload)")
            return
        }
        #expect(result.objectValue?["protocolVersion"] == .string("2025-11-25"))
    }

    /// An unsupported protocol version yields the server's latest supported
    /// version per MCP spec §3. The initialize does NOT produce a JSON-RPC error
    /// — the client receives a valid response and decides whether to proceed.
    @Test func testInitializeUnsupportedVersionYieldsLatestSupportedVersion() async throws {
        let dispatcher = try await makeDispatcher()
        let request = JSONRPCRequest(
            id: .integer(102),
            method: "initialize",
            params: .object(["protocolVersion": .string("9999-01-01")])
        )
        let rawResponse = await dispatcher.handle(request)
        let response = try #require(rawResponse)
        // Per MCP spec §3: server responds at the JSON-RPC level with its latest
        // version — no error. The client inspects the returned version and aborts
        // if it cannot speak that version.
        guard case .result(let result) = response.payload else {
            Issue.record("initialize must not return JSON-RPC error for unsupported version; got: \(response.payload)")
            return
        }
        let returned = result.objectValue?["protocolVersion"]?.stringValue
        #expect(returned == "2025-11-25",
                "unsupported version must yield latest supported (2025-11-25); got \(returned ?? "nil")")
    }

    /// A client that omits protocolVersion entirely gets the latest supported version.
    @Test func testInitializeMissingVersionYieldsLatestSupportedVersion() async throws {
        let dispatcher = try await makeDispatcher()
        let request = JSONRPCRequest(
            id: .integer(103),
            method: "initialize",
            params: .object([:])
        )
        let rawResponse = await dispatcher.handle(request)
        let response = try #require(rawResponse)
        guard case .result(let result) = response.payload else {
            Issue.record("initialize returned error for missing version: \(response.payload)")
            return
        }
        let returned = result.objectValue?["protocolVersion"]?.stringValue
        #expect(returned == "2025-11-25",
                "missing version must yield latest supported; got \(returned ?? "nil")")
    }

    /// Malformed version string (not a date-format string) yields the latest
    /// supported version — not a hard error — per MCP spec §3.
    @Test func testInitializeMalformedVersionStringYieldsLatestSupportedVersion() async throws {
        let dispatcher = try await makeDispatcher()
        let request = JSONRPCRequest(
            id: .integer(104),
            method: "initialize",
            params: .object(["protocolVersion": .string("not-a-version-at-all")])
        )
        let rawResponse = await dispatcher.handle(request)
        let response = try #require(rawResponse)
        guard case .result(let result) = response.payload else {
            Issue.record("initialize must not return JSON-RPC error for malformed version string; got: \(response.payload)")
            return
        }
        let returned = result.objectValue?["protocolVersion"]?.stringValue
        #expect(returned == "2025-11-25",
                "malformed version must yield latest supported; got \(returned ?? "nil")")
    }

    // MARK: - ping

    @Test func testPingReturnsEmptyObject() async throws {
        let dispatcher = try await makeDispatcher()
        let request = JSONRPCRequest(
            id: .integer(2),
            method: "ping",
            params: nil
        )
        let rawResponse = await dispatcher.handle(request)
        let response = try #require(rawResponse)
        guard case .result(let result) = response.payload else {
            Issue.record("ping returned error")
            return
        }
        #expect(result == .object([:]))
    }

    // MARK: - notifications

    @Test func testNotificationProducesNoResponse() async throws {
        let dispatcher = try await makeDispatcher()
        let notification = JSONRPCRequest(
            id: nil,
            method: "notifications/initialized",
            params: nil
        )
        let response = await dispatcher.handle(notification)
        #expect(response == nil)
    }
}
