// AriaV2LensDispatchCoverageTests.swift: lens operations dispatched through the production ToolDispatcher: happy paths and the unknown-estate refusal.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
import AriaMCPTestSupport
import ServingLib
@testable import AriaMCP

/// Dispatch-surface coverage for the ARIA v2 lens operations that route through
/// AriaV2LensLower.supported → AriaV2LensLowerService.execute() in the production
/// ToolDispatcher. Each happy-path test calls the production dispatcher and asserts
/// on payload values that would change if the handler were swapped for a stub.
///
/// Comparison lenses (`moot_lens_overlap`, `moot_lens_divergence`) resolve their
/// `comparison_estate_id` only from the estates registered with the dispatcher
/// (`ToolDispatcher.registering(_:)`). A registered peer is compared; an estate
/// that is open in the same GeniusLocusKit but not registered (the shape of a
/// resident mount) and the serving estate's own id are refused as
/// `lens_unavailable`.
@Suite("ARIA v2 lens operations dispatched through production ToolDispatcher")
struct AriaV2LensDispatchCoverageTests {

    // BenchClock reads MOOT_BENCH_EPOCH_NOW from the injected environment dict.
    // The pinned value keeps test results deterministic across wall-clock drift.
    private static let pinnedEnvironment = [BenchClock.envKey: "2026-09-08T00:00:00Z"]

    /// Creates a production ToolDispatcher backed by an in-memory estate.
    /// Mirrors the makeDispatcher helper in AriaSurfaceV2Tests.
    func makeDispatcher(kit: GeniusLocusKit = GeniusLocusKit()) async throws -> ToolDispatcher {
        let owner = OwnerCredentials(ownerIdentifier: "aria-v2-lens-dispatch-coverage-tests")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: pinnedCaptureInstant)
        return ToolDispatcher(kit: kit, handle: handle, environment: Self.pinnedEnvironment)
    }

    /// Reads the tool name from structuredContent — the field that changes when
    /// the wrong handler runs.
    func tool(_ result: JSONValue) -> String {
        result.objectValue?["structuredContent"]?.objectValue?["tool"]?.stringValue ?? ""
    }

    /// Reads the data object from structuredContent.
    func data(_ result: JSONValue) -> [String: JSONValue] {
        result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue ?? [:]
    }

    /// Returns the isError flag; defaults to true so missing fields count as errors.
    func isError(_ result: JSONValue) -> Bool {
        result.objectValue?["isError"]?.boolValue ?? true
    }

    // MARK: - Happy paths

    @Test("moot_lens_anticipate dispatches through lower service and returns actions shape")
    func anticipateHappyPath() async throws {
        let d = try await makeDispatcher()
        // targetKind is required by the schema; "prose" is a valid content kind name.
        let result = try await d.dispatch(
            name: "moot_lens_anticipate",
            arguments: .object(["targetKind": .string("prose")]))
        // Assertions that discriminate against a stub handler:
        // (1) isError would be true if the lower service refused; (2) tool would be
        // wrong if the wrong handler ran; (3) actions key would be absent if the
        // response shape is wrong.
        #expect(!isError(result), "anticipate must succeed; got: \(result)")
        #expect(
            tool(result) == "moot_lens_anticipate",
            "structuredContent.tool must round-trip the operation name; got: \(tool(result))")
        #expect(
            data(result)["actions"] != nil,
            "structuredContent.data must carry actions key; got: \(data(result))")
    }

    @Test("moot_lens_bias dispatches through lower service and returns bias shape")
    func biasHappyPath() async throws {
        let d = try await makeDispatcher()
        // No required args for bias.
        let result = try await d.dispatch(
            name: "moot_lens_bias",
            arguments: .object([:]))
        #expect(!isError(result), "bias must succeed; got: \(result)")
        #expect(
            tool(result) == "moot_lens_bias",
            "structuredContent.tool must round-trip; got: \(tool(result))")
        #expect(
            data(result)["biasedFor"] != nil,
            "structuredContent.data must carry biasedFor key; got: \(data(result))")
        #expect(
            data(result)["biasedAgainst"] != nil,
            "structuredContent.data must carry biasedAgainst key; got: \(data(result))")
    }

    @Test("moot_lens_constellation dispatches through lower service and returns communities shape")
    func constellationHappyPath() async throws {
        let d = try await makeDispatcher()
        // wing is required by the schema.
        let result = try await d.dispatch(
            name: "moot_lens_constellation",
            arguments: .object(["wing": .string("work")]))
        #expect(!isError(result), "constellation must succeed; got: \(result)")
        #expect(
            tool(result) == "moot_lens_constellation",
            "structuredContent.tool must round-trip; got: \(tool(result))")
        #expect(
            data(result)["communities"] != nil,
            "structuredContent.data must carry communities key; got: \(data(result))")
    }

    @Test("moot_lens_drift dispatches through lower service and returns drift shape")
    func driftHappyPath() async throws {
        let d = try await makeDispatcher()
        // splitAt is required by the schema; ISO8601 string.
        let result = try await d.dispatch(
            name: "moot_lens_drift",
            arguments: .object(["splitAt": .string("2026-01-01T00:00:00Z")]))
        #expect(!isError(result), "drift must succeed; got: \(result)")
        #expect(
            tool(result) == "moot_lens_drift",
            "structuredContent.tool must round-trip; got: \(tool(result))")
        #expect(
            data(result)["beforeCount"] != nil,
            "structuredContent.data must carry beforeCount key; got: \(data(result))")
        #expect(
            data(result)["afterCount"] != nil,
            "structuredContent.data must carry afterCount key; got: \(data(result))")
    }

    @Test("moot_lens_latent_themes dispatches through lower service and returns themes shape")
    func latentThemesHappyPath() async throws {
        let d = try await makeDispatcher()
        // No required args for latent_themes.
        let result = try await d.dispatch(
            name: "moot_lens_latent_themes",
            arguments: .object([:]))
        #expect(!isError(result), "latent_themes must succeed; got: \(result)")
        #expect(
            tool(result) == "moot_lens_latent_themes",
            "structuredContent.tool must round-trip; got: \(tool(result))")
        #expect(
            data(result)["k"] != nil,
            "structuredContent.data must carry k key; got: \(data(result))")
        #expect(
            data(result)["loadings"] != nil,
            "structuredContent.data must carry loadings key; got: \(data(result))")
    }

    @Test("moot_lens_rhythm dispatches through lower service and returns rhythm shape")
    func rhythmHappyPath() async throws {
        let d = try await makeDispatcher()
        // All four args are required by the schema; strings per the validated arg type.
        // bit=1 selects the operational bitmap, bucketSeconds/bucketCount define
        // the histogram shape, endingAt anchors the time window.
        let result = try await d.dispatch(
            name: "moot_lens_rhythm",
            arguments: .object([
                "bit": .string("1"),
                "bucketSeconds": .string("86400"),
                "bucketCount": .string("32"),
                "endingAt": .string("2026-12-31T23:59:59Z"),
            ]))
        #expect(!isError(result), "rhythm must succeed; got: \(result)")
        #expect(
            tool(result) == "moot_lens_rhythm",
            "structuredContent.tool must round-trip; got: \(tool(result))")
        #expect(
            data(result)["bucketCount"] != nil,
            "structuredContent.data must carry bucketCount key; got: \(data(result))")
        #expect(
            data(result)["periods"] != nil,
            "structuredContent.data must carry periods key; got: \(data(result))")
    }

    // MARK: - Unknown estate refusal

    /// A lens operation naming an estate id no estate carries is refused as the
    /// standalone lens_unavailable refusal. Twin: the Rust test of the same name.
    @Test func selectedLensUnknownEstateIsALensUnavailableRefusal() async throws {
        let d = try await makeDispatcher()
        let result = try await d.dispatch(
            name: "moot_lens_keystones",
            arguments: .object([
                "wing": .string("Agentic Memory"),
                "estate_id": .string("ffffffff-ffff-ffff-ffff-ffffffffffff"),
            ]))
        #expect(isError(result), "an unknown estate must be refused; got: \(result)")
        #expect(result.objectValue?["structuredContent"]?.objectValue?["error"] == .object([
            "code": .string("lens_unavailable"),
            "message": .string("The requested estate is not available to this caller."),
            "retryable": .bool(false),
        ]), "refusal must carry the full lens_unavailable error object; got: \(result)")
    }
}
