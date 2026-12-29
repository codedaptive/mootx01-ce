// Native RI through the public typed ARIA service and GLK authority.
// This proves real provider training/indexing/serving and access boundaries.
// Five synthetic memories do not qualify semantic quality on a benchmark.
// Shared seeding and request helpers are in SignalOnlyAriaProductTests+Support.swift;
// the authorization and discovery tests are in the +Authorization and +Discovery files.
import AriaMCPWire
import ContextDistillLib
import CorpusKit
import CorpusKitProviders
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
import SynapseKit
import Testing
@testable import AriaMCP

@Suite("P01 native RI public ARIA service", .serialized)
struct SignalOnlyAriaProductTests {

    @Test("native RI selected recall and signal discovery traverse the public dispatcher")
    func nativeRIThroughPublicDispatcher() async throws {
        let seed = try await seed()
        let dispatcher = ToolDispatcher(kit: seed.kit, handle: seed.handle,
            buildSerial: "p01-native-dispatch", serverIdentity: "p01-native-tests", environment: [:])
        // mode:only must survive the dispatch pre-decode chain and reach the
        // selected operation's own schema. The separate authority test
        // (SignalOnlyAriaProductTests+Authorization.swift) exercises server authorization independently of this caller wing.
        let response = try await dispatcher.dispatch(
            name: "moot_recall_shaped", arguments: arguments(seed, wing: "Engineering"))
        let data = try data(response)
        #expect(data["resultKind"] == .string("sources"))
        let items = try #require(data["items"]?.arrayValue)
        #expect(!items.isEmpty, "the real trained RI provider must return source evidence")
        #expect(try compactText(response) == "Returned \(items.count) selected signal result(s).")
        let receipt = try #require(data["readReceipt"]?.objectValue)
        #expect(receipt["resolvedModelID"] == .string(seed.fixture.model))
        #expect(receipt["candidateOrigin"] == .string("selected_signal"))
        #expect(receipt["availability"] == .string("available"))
        #expect(receipt["fallback"] == .string("none"))
        let generation = try #require(receipt["generation"]?.stringValue)
        #expect(!generation.isEmpty, "available native RI must identify its published basis")
        let allowed = Set(seed.fixture.sources.filter { $0.wing == "Engineering" }.compactMap { seed.ids[$0.key] })
        for item in items {
            let row = try #require(item.objectValue)
            let id = try #require(row["id"]?.stringValue)
            #expect(allowed.contains(id))
            let body = try #require(seed.bodies[id])
            #expect(row["bestSpan"] == .string(body), "use the existing privacy-projected source evidence shape")
        }
        var discovered: [[JSONValue]] = []
        for tool in ["moot_list_recipes", "moot_estate_status"] {
            let discoveryResponse = try await dispatcher.dispatch(name: tool, arguments: .object([:]))
            let discoveryData = try self.data(discoveryResponse)
            let signals = try #require(discoveryData["signals"]?.arrayValue)
            let ri = try #require(signals.first { $0.objectValue?["model"] == .string("ri") }?.objectValue)
            #expect(ri["kind"] == .string("dense"))
            #expect(ri["resolvedModelID"] == .string(seed.fixture.model))
            #expect(ri["availability"] == .string("available"))
            #expect(ri["supportedScopes"] == .array([.string("estate")]))
            #expect(ri["resultKind"] == .string("sources"))
            discovered.append(signals)
        }
        #expect(discovered[0] == discovered[1], "actual dispatch must inject the same live capabilities into both discovery surfaces")
        try await seed.kit.close(seed.handle)
    }

    @Test("selected evidence preserves a long multiline source and reports lower failure as recall unavailable")
    func completeSourceAndSelectedFailureEnvelope() async throws {
        let body = "Retry policies keep background jobs recoverable after a service restart. The scheduler records each failed attempt and preserves its original payload.\nOperators can inspect the complete history before resuming a job; no sentence in this memory should be removed from source evidence.\nThe final recovery step verifies completion with the original request identifier."
        #expect(body.count > 120 && body.contains("\n"))
        let seed = try await seed(additionalSource: body)
        let selectedService = service(seed, authorization: .inWing("Engineering"))
        let request = arguments(seed, query: body)
        let response = try await selectedService.execute(tool: "moot_recall_shaped", arguments: request)
        let selectedData = try data(response)
        let items = try #require(selectedData["items"]?.arrayValue)
        let expectedID = try #require(seed.ids["multiline-evidence"])
        let evidence = try #require(items.first { $0.objectValue?["id"] == .string(expectedID) }?.objectValue)
        #expect(evidence["bestSpan"] == .string(body), "selected source evidence must preserve all sentences and newlines verbatim")
        #expect(try compactText(response) == "Returned \(items.count) selected signal result(s).")

        // Close only this disposable test handle, then traverse the same public
        // service again. Its genuine mounted-estate failure must use the recall
        // refusal code, without exposing lower storage or handle details.
        try await seed.kit.close(seed.handle)
        let failure = try await selectedService.execute(tool: "moot_recall_shaped", arguments: request)
        #expect(failure.objectValue?["isError"] == .bool(true))
        let error = try #require(failure.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue)
        #expect(error["code"] == .string("recall_unavailable"))
        #expect(error["retryable"] == .bool(false))
    }
}
