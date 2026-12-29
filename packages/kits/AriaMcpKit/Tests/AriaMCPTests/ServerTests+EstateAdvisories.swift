// ServerTests+EstateAdvisories.swift: the estate_ping build serial and the version-skew and update advisories.
import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP
import AriaMCPTestSupport
import ServingLib

extension ServerTests {

    // MARK: - Build serial in estate_ping

    /// `MOOTX01_BUILD_SERIAL` env override is honored by `deriveBuildSerial`.
    ///
    /// We cannot set process env vars in Swift Testing without side-effects,
    /// so we test the override path by constructing a `ToolDispatcher` with
    /// an explicit `buildSerial` value (the same codepath the env override
    /// drives at server startup).
    ///
    /// `moot_estate_ping` does not render "pong: estate ... — build <serial>"
    /// into `content[0].text`. The live v2 path routes through
    /// `ToolDispatcher.executeV2Core` to `estateDiagnostics.ping(arguments:)`, which
    /// calls `AriaV2GeniusLocusEstateDiagnosticsProvider.ping(context:)`. Its
    /// `compactText` is the generic "moot_estate_ping completed for estate <uuid>."
    /// from the `success` helper. The serial is carried only in
    /// `structuredContent.data.build_serial`, which the `json` property in AriaV2EstatePingData+JSON.swift writes.
    /// `buildSerial` is threaded end to end into the structured field that
    /// carries it.
    @Test func testEstatePingHonorsBuildSerialOverride() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-mcp-serial-tests")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
        )
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: pinnedCaptureInstant)

        // Inject a known serial to simulate MOOTX01_BUILD_SERIAL=ABC123.
        let knownSerial = "ABC123"
        let tooling = ToolDispatcher(kit: kit, handle: handle, buildSerial: knownSerial)
        let info = ARIA_MCPDispatcher.ServerInfo(name: "ARIA_MCP", version: "test")
        let dispatcher = ARIA_MCPDispatcher(info: info, tooling: tooling)

        let request = JSONRPCRequest(
            id: .integer(61),
            method: "tools/call",
            params: .object([
                "name": .string("moot_estate_ping"),
                "arguments": .object([:]),
            ])
        )
        let rawResponse = await dispatcher.handle(request)
        let response = try #require(rawResponse)
        guard case .result(let result) = response.payload else {
            Issue.record("estate_ping returned error: \(response.payload)")
            return
        }
        // The known serial must appear verbatim in the structured data field.
        let data = result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue
        #expect(data?["build_serial"] == .string(knownSerial),
                "estate_ping must echo the injected serial 'ABC123' in structuredContent.data.build_serial; got: \(String(describing: data?["build_serial"]))")
    }

    // MARK: - Version-skew advisory

    /// When the host injects a version-skew advisory, both `moot_estate_ping`
    /// and `moot_estate_status` surface it verbatim under `version_skew` in
    /// structuredContent.data.  The default (`nil`) case is covered implicitly
    /// by every other test in this suite — none of them inject an advisory.
    @Test func testVersionSkewAdvisorySurfacesInPingAndStatus() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-mcp-skew-tests")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
        )
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: pinnedCaptureInstant)

        let advisory = "plugin 1.0.15 expects binary ≥ 1.0.15; binary is 1.0.11 — run `mootx01 upgrade`"
        let tooling = ToolDispatcher(kit: kit, handle: handle, versionSkewAdvisory: advisory)
        let info = ARIA_MCPDispatcher.ServerInfo(name: "ARIA_MCP", version: "test")
        let dispatcher = ARIA_MCPDispatcher(info: info, tooling: tooling)

        for toolName in ["moot_estate_ping", "moot_estate_status"] {
            let request = JSONRPCRequest(
                id: .integer(62),
                method: "tools/call",
                params: .object([
                    "name": .string(toolName),
                    "arguments": .object([:]),
                ])
            )
            let rawResponse = await dispatcher.handle(request)
            let response = try #require(rawResponse)
            guard case .result(let result) = response.payload else {
                Issue.record("\(toolName) returned error: \(response.payload)")
                continue
            }
            // The advisory must appear verbatim in structuredContent.data.version_skew —
            // the same position as build_serial (see testEstatePingHonorsBuildSerialOverride).
            let data = result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue
            #expect(data?["version_skew"] == .string(advisory),
                    "\(toolName) must surface the injected advisory in structuredContent.data.version_skew; got: \(String(describing: data?["version_skew"]))")
        }
    }

    /// The default (no advisory injected) case must leave `version_skew`
    /// absent entirely from the structured data — the key is opt-in, not a
    /// fixed empty slot.
    @Test func testNoVersionSkewAdvisoryOmitsField() async throws {
        let dispatcher = try await makeDispatcher()
        let request = JSONRPCRequest(
            id: .integer(63),
            method: "tools/call",
            params: .object([
                "name": .string("moot_estate_status"),
                "arguments": .object([:]),
            ])
        )
        let rawResponse = await dispatcher.handle(request)
        let response = try #require(rawResponse)
        guard case .result(let result) = response.payload else {
            Issue.record("estate_status returned error: \(response.payload)")
            return
        }
        let content = try #require(result.objectValue?["content"]?.arrayValue)
        let text = content.compactMap { $0.objectValue?["text"]?.stringValue }.joined()
        // Text body must not mention the key either (belt-and-suspenders).
        #expect(!text.contains("version_skew"),
                "no version_skew field expected when the host injected no advisory; got: \(text)")
        // Structural gate: the key must be absent from data entirely, not
        // present as null or empty string.  A test that would pass with the
        // key always present proves nothing.
        let data = try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue,
                                "estate_status result must carry structuredContent.data")
        #expect(data["version_skew"] == nil,
                "version_skew key must be absent from structuredContent.data when no advisory was injected; got: \(String(describing: data["version_skew"]))")
    }

    // MARK: - Upstream-release advisory (update_available)

    /// When the host injects an update-advisory provider, both
    /// `moot_estate_ping` and `moot_estate_status` carry the provider's line
    /// verbatim at `structuredContent.data.update_available`. A provider
    /// returning nil (up to date / feed unreachable — the host's advisor
    /// collapses both to nil) must leave the field out entirely, mirroring
    /// version_skew's opt-in shape. The no-provider default is covered
    /// implicitly by every other test in this suite — none of them mention
    /// "update_available".
    @Test func testUpdateAdvisorySurfacesInPingAndStatus() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-mcp-update-tests")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
        )
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: pinnedCaptureInstant)

        let line = "v9.9.9 is available (installed 1.0.33) — upgrade with `mootx01 upgrade`"
        let tooling = ToolDispatcher(
            kit: kit, handle: handle,
            updateAdvisoryProvider: { line }
        )
        let info = ARIA_MCPDispatcher.ServerInfo(name: "ARIA_MCP", version: "test")
        let dispatcher = ARIA_MCPDispatcher(info: info, tooling: tooling)

        for toolName in ["moot_estate_ping", "moot_estate_status"] {
            let request = JSONRPCRequest(
                id: .integer(64),
                method: "tools/call",
                params: .object([
                    "name": .string(toolName),
                    "arguments": .object([:]),
                ])
            )
            let rawResponse = await dispatcher.handle(request)
            let response = try #require(rawResponse)
            guard case .result(let result) = response.payload else {
                Issue.record("\(toolName) returned error: \(response.payload)")
                continue
            }
            // The advisory must appear verbatim in structuredContent.data.update_available
            // — the same position as version_skew.  Text body is not the gate;
            // the structured field is.
            let data = result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue
            #expect(data?["update_available"] == .string(line),
                    "\(toolName) must surface the provider's advisory in structuredContent.data.update_available; got: \(String(describing: data?["update_available"]))")
        }
    }

    /// A wired provider that answers nil (the common up-to-date case) must
    /// leave `update_available` out entirely — opt-in field, never an empty
    /// slot.
    @Test func testNilUpdateAdvisoryOmitsField() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-mcp-update-nil-tests")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
        )
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: pinnedCaptureInstant)

        let tooling = ToolDispatcher(
            kit: kit, handle: handle,
            updateAdvisoryProvider: { nil }
        )
        let info = ARIA_MCPDispatcher.ServerInfo(name: "ARIA_MCP", version: "test")
        let dispatcher = ARIA_MCPDispatcher(info: info, tooling: tooling)

        for toolName in ["moot_estate_ping", "moot_estate_status"] {
            let request = JSONRPCRequest(
                id: .integer(65),
                method: "tools/call",
                params: .object([
                    "name": .string(toolName),
                    "arguments": .object([:]),
                ])
            )
            let rawResponse = await dispatcher.handle(request)
            let response = try #require(rawResponse)
            guard case .result(let result) = response.payload else {
                Issue.record("\(toolName) returned error: \(response.payload)")
                continue
            }
            let content = try #require(result.objectValue?["content"]?.arrayValue)
            let text = content.compactMap { $0.objectValue?["text"]?.stringValue }.joined()
            // Belt-and-suspenders: text body must not mention the key either.
            #expect(!text.contains("update_available"),
                    "\(toolName) must omit update_available when the provider answers nil; got: \(text)")
            // Structural gate: key must be absent from data entirely, not present as
            // null or empty string.  A test that would pass with the key always
            // present proves nothing.
            let data = try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue,
                                    "\(toolName) result must carry structuredContent.data")
            #expect(data["update_available"] == nil,
                    "update_available key must be absent from structuredContent.data when provider answers nil; got: \(String(describing: data["update_available"]))")
        }
    }
}
