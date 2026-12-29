// SignalOnlyAriaProductTests+Support.swift: the P01 fixture, the seeded estate and the request and response helpers the P01 suite shares.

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
import ServingLib

extension SignalOnlyAriaProductTests {
    struct P01NativeFixture: Decodable {
        struct Source: Decodable { let key: String; let text: String; let wing: String }
        let query: String
        let model: String
        let model_alias: String
        let sources: [Source]

        static func load() throws -> Self {
            let kits = URL(fileURLWithPath: #filePath)
                .deletingLastPathComponent().deletingLastPathComponent()
                .deletingLastPathComponent().deletingLastPathComponent()
            let url = kits.appendingPathComponent("GeniusLocusKit/Tests/Fixtures/adr032033/P01-signal-only.json")
            return try JSONDecoder().decode(Self.self, from: Data(contentsOf: url))
        }
    }

    struct Seed {
        let kit: GeniusLocusKit
        let handle: EstateHandle
        let fixture: P01NativeFixture
        let ids: [String: String]
        let bodies: [String: String]
    }

    func seed(additionalSource: String? = nil, registerCorpus: Bool = true) async throws -> Seed {
        let fixture = try P01NativeFixture.load()
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "p01-native-aria-owner")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let estate = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: pinnedCaptureInstant)
        let corpus = try await CorpusContentEngine(
            storage: InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)),
            configuration: CorpusContentConfiguration(mode: .attached, indexUnit: .wholeContent),
            source: LocusDrawerCorpusContentSource(estate: estate),
            models: [.randomIndexing(provider: RandomIndexingProvider())])
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        var ids: [String: String] = [:]
        var bodies: [String: String] = [:]
        for source in fixture.sources {
            let drawer = try await kit.capture(handle, CaptureFrame(
                content: source.text, channel: .typed, room: "p01-native-signals",
                latticeAnchor: .udc("000"), addedBy: "p01-native-tests",
                embeddingModelID: fixture.model, wing: source.wing,
                subject: "P01 native \(source.key)"), now: now)
            ids[source.key] = drawer.id
            bodies[drawer.id] = source.text
            try await corpus.indexContent(id: drawer.id, now: now)
        }
        if let additionalSource {
            let drawer = try await kit.capture(handle, CaptureFrame(
                content: additionalSource, channel: .typed, room: "p01-native-signals",
                latticeAnchor: .udc("000"), addedBy: "p01-native-tests",
                embeddingModelID: fixture.model, wing: "Engineering", subject: "P01 multiline evidence"), now: now)
            ids["multiline-evidence"] = drawer.id
            bodies[drawer.id] = additionalSource
            try await corpus.indexContent(id: drawer.id, now: now)
        }
        // Publish one complete native basis and its matching vectors. This uses
        // the product trainTrainableSlots path (native trainOnCorpus/finalizeTraining),
        // rather than handing CCE a trained object with no persisted generation.
        try await corpus.reindex(now: now)
        if registerCorpus { try await kit.registerCorpus(corpus, for: handle) }
        return Seed(kit: kit, handle: handle, fixture: fixture, ids: ids, bodies: bodies)
    }

    func arguments(_ seed: Seed, query: String? = nil, wing: String? = nil) -> JSONValue {
        var values: [String: JSONValue] = [
            "query": .string(query ?? seed.fixture.query),
            "signal": .object([
                "kind": .string("dense"), "model": .string(seed.fixture.model_alias),
                "scope": .object(["estate": .bool(true)]),
            ]),
            "mode": .string("only"), "filter": .string("unconfirmed"), "limit": .integer(50),
        ]
        if let wing { values["wing"] = .string(wing) }
        return .object(values)
    }

    /// Expansion bounds equal to the settings fallbacks (MootProductIdentity+Settings.swift:233-234). The
    /// settings initializer is private, so tests mirror the fallbacks. The tests that use this
    /// helper do not exercise reference expansion.
    static let defaultExpansionLimits = ReferenceExpansionLimits(maxBytes: 8_388_608, maxRatio: 64)

    func service(_ seed: Seed, authorization: LocusKit.Filter?) -> AriaV2RecallLensService {
        AriaV2RecallLensService(authority: AriaV2GeniusLocusRecallLensAuthority(
            kit: seed.kit, handle: seed.handle, authorizationFilter: authorization,
            now: Date(timeIntervalSince1970: 1_800_000_000),
            referenceExpansionLimits: Self.defaultExpansionLimits))
    }

    func data(_ response: JSONValue) throws -> [String: JSONValue] {
        #expect(response.objectValue?["isError"] == .bool(false))
        return try #require(response.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
    }

    func compactText(_ response: JSONValue) throws -> String {
        try #require(response.objectValue?["content"]?.arrayValue?.first?.objectValue?["text"]?.stringValue)
    }
}
