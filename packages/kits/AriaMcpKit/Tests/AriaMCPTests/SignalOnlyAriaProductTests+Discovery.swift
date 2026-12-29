// SignalOnlyAriaProductTests+Discovery.swift: recipe and estate discovery publish signal capabilities without running a provider.

import AriaMCPWire
import ContextDistillLib
import CorpusKit
import CorpusKitProviders
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SynapseKit
import Testing
@testable import AriaMCP
import AriaMCPTestSupport

private final class P01DiscoveryCalls: @unchecked Sendable {
    private let lock = NSLock()
    private var calls: [String: Int] = [:]
    func record(_ key: String) { lock.lock(); defer { lock.unlock() }; calls[key, default: 0] += 1 }
    func count(_ key: String) -> Int { lock.lock(); defer { lock.unlock() }; return calls[key, default: 0] }
    func reset() { lock.lock(); defer { lock.unlock() }; calls.removeAll() }
}

extension SignalOnlyAriaProductTests {
    @Test("recipe and estate discovery share explicit signal capabilities without inference", arguments: [false, true])
    func signalDiscoveryDoesNotExecuteProviders(registered: Bool) async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "p01-discovery-owner")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let estate = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: pinnedCaptureInstant)
        let calls = P01DiscoveryCalls()
        let model = "random-indexing-v1"
        // This spy tests discovery dispatch only. The serving tests in
        // SignalOnlyAriaProductTests.swift use actual trainable RI; discovery must never ask even this cheap spy
        // to embed text merely to report the registered capability.
        let provider = FloatSimHashEmbeddingProvider(
            modelID: model, modelVersion: "1", projectionSeed: 17,
            inference: { _ in calls.record("embed"); return [1, 0, 0, 0] })
        let corpus = try await CorpusContentEngine(
            storage: InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)),
            configuration: CorpusContentConfiguration(mode: .attached, indexUnit: .wholeContent),
            source: LocusDrawerCorpusContentSource(estate: estate),
            models: [.randomIndexing(provider: provider)])
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let source = try await kit.capture(handle, CaptureFrame(
            content: "Discovery fixture has a published source vector.", channel: .typed,
            room: "p01-discovery", latticeAnchor: .udc("000"), addedBy: "p01-discovery-tests",
            embeddingModelID: model), now: now)
        try await corpus.indexContent(id: source.id, now: now)
        #expect(calls.count("embed") > 0, "positive control must prove the inference spy is connected")
        if registered { try await kit.registerCorpus(corpus, for: handle) }
        calls.reset()
        #expect(await kit.isPairScorerRegistered(for: handle) == false)
        #expect(await kit.registeredSpanEncoder(for: handle) == nil)
        let catalog = AriaV2CognitionCatalogService(
            estateID: handle.estateUUID, callableToolNames: ["moot_recall_shaped"],
            buildID: "p01-discovery", capabilityDigest: "p01-discovery", projectedTools: [])
        let capabilities = try await kit.signalCapabilities(handle)
        let diagnostics = AriaV2EstateDiagnostics(
            provider: AriaV2GeniusLocusEstateDiagnosticsProvider(kit: kit, handle: handle),
            context: AriaV2EstateDiagnosticsContext(
                estateID: handle.estateUUID, estateName: "P01", callerID: "p01-tests",
                serverIdentity: "p01", sessionID: "p01", buildSerial: "p01", now: { now }))
        let status = try await diagnostics.status(arguments: .object([:]))
        let statusData = try data(status)
        let statusSignals = try #require(statusData["signals"]?.arrayValue)
        #expect(statusSignals.count == 1)
        let capability = try #require(statusSignals.first?.objectValue)
        #expect(capability["kind"] == .string("dense"))
        #expect(capability["model"] == .string("ri"))
        #expect(capability["resolvedModelID"] == .string(model))
        #expect(capability["supportedScopes"] == .array([.string("estate")]))
        #expect(capability["resultKind"] == .string("sources"))
        #expect(capability["availability"] == .string(registered ? "available" : "missing"))
        if registered {
            #expect(capability["reason"]?.stringValue == nil)
        } else {
            let reason = try #require(capability["reason"]?.stringValue)
            #expect(!reason.isEmpty)
        }
        for verbose in [false, true] {
            let recipes = try catalog.recipes(
                AriaV2CognitionCatalogRequest(arguments: .object(["verbose": .bool(verbose)])),
                signals: capabilities)
            let recipeData = try data(recipes)
            #expect(recipeData["signals"] == .array(statusSignals),
                    "both public discovery surfaces must publish the same capability contract")
        }
        #expect(calls.count("embed") == 0)
        #expect(await kit.isPairScorerRegistered(for: handle) == false)
        #expect(await kit.registeredSpanEncoder(for: handle) == nil)
        try await kit.close(handle)
    }
}
