// DreamAssociatesDispatchTests+Support.swift: the dream associates suite's GLK-wired estate and its file-a-memory helper.

import Testing
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import CorpusKit
import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

/// A fresh storage did not classify as new, so there is no token to create its
/// estate's current layout with.
private struct NotANewEstateDatabase: Error {
    let state: EstateDatabaseState
}

extension DreamAssociatesDispatchTests {
    // MARK: - Wiring helper

    /// Open an estate wired for full GLK substrate use: migration + shared
    /// VectorStore registered via wireGLKSubstores with a token-bag embedding
    /// provider. Mirrors ContradictionHunterEndToEndTests.makeDispatcher() exactly.
    ///
    /// Token-bag model: sums per-token FNV-hashed float projections across a
    /// 32-dimensional space. Sentences that share most tokens have close float
    /// embeddings; FloatSimHashEmbeddingProvider projects these to 256-bit
    /// fingerprints with small Hamming distance — below the
    /// `defaultProximityThreshold` of 64 for high-overlap pairs.
    func makeDispatcher() async throws -> (ToolDispatcher, GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "dream-associates-test")
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let state = try await EstateDatabaseClassifier.classify(storage: storage)
        guard case .new(let newDatabase) = state else { throw NotANewEstateDatabase(state: state) }
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let handle = try await kit.open(
            storage: storage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)

        // Token-bag embedding: per-token FNV hash → 32-dim float projection.
        // Sentences sharing the majority of their tokens produce close float
        // vectors and thus small Hamming distances after SimHash projection.
        let tokenBag: @Sendable (String) async throws -> [Float] = { text in
            var acc = [Float](repeating: 0, count: 32)
            let tokens = text.lowercased().split(
                whereSeparator: { !$0.isLetter && !$0.isNumber })
            for token in tokens {
                var h: UInt64 = 14_695_981_039_346_656_037
                for byte in token.utf8 {
                    h = (h ^ UInt64(byte)) &* 1_099_511_628_211
                }
                for i in 0..<32 {
                    h = h &* 6_364_136_223_846_793_005 &+ 1_442_695_040_888_963_407
                    acc[i] += (Float(h >> 40) / Float(1 << 24)) * 2 - 1
                }
            }
            return acc
        }
        let provider = FloatSimHashEmbeddingProvider(
            modelID: "assoc-token-bag-v1", modelVersion: "1.0",
            projectionSeed: 0xC0FF_EE00, inference: tokenBag)

        // Create the new estate's current GLK layout and stamp it, with the token
        // minted before Estate.create: wireGLKSubstores needs a current stamp.
        _ = try await GLKMigrationCatalog.createCurrentLayout(
            kit: kit, handle: handle, newDatabase: newDatabase, now: now)
        // Shared-content 1.1 seam: token-bag provider is the embedding model;
        // its rows land in the shared VectorStore keyed by Drawer ID.
        try await kit.wireGLKSubstores(
            for: handle, backingStorage: storage,
            embeddingModels: [.randomIndexing(provider: provider)], now: now)

        return (ToolDispatcher(kit: kit, handle: handle), kit, handle)
    }

    /// File a memory through the tool surface with inline encode (`impatient: true`),
    /// so the VectorStore row lands before this call returns.
    @discardableResult
    func file(
        _ content: String, via dispatcher: ToolDispatcher
    ) async throws -> String {
        let result = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: .object([
                "content": .string(content),
                "subject": .string(String(content.prefix(120))),
                "location": .string("test/notes"),
                "impatient": .bool(true),
            ]))
        guard case let .object(obj) = result,
              case let .array(content)? = obj["content"],
              case let .object(first)? = content.first,
              case let .string(body)? = first["text"],
              body.contains("filed memory")
        else { return "" }
        let firstLine = body.split(separator: "\n").first.map(String.init) ?? ""
        return firstLine.split(separator: " ").last.map(String.init) ?? ""
    }
}
