// RecipeToolsSecurityTests+DreamNow.swift: the moot_dream future-now guard: far-future refusal, a past now admitted and stamped.

import Testing
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import CorpusKit
import SynapseKit
import NeuronKit
import CognitionKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

/// A fresh storage did not classify as new, so there is no token to create its
/// estate's current layout with.
private struct NotANewEstateDatabase: Error {
    let state: EstateDatabaseState
}

extension RecipeToolsSecurityTests {

    // Pin fixture filing independently of wall-clock dispatch and trace reads.
    private static let fixtureCaptureInstant = Date(timeIntervalSince1970: 1_700_000_000)

    // MARK: - Dream future-now guard

    @Test func dreamFarFutureNowReturnsInvalidArgumentRefusal() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(in: kit)
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        // A date 48 hours in the future — well beyond the 24 h ceiling.
        let farFuture = Date().addingTimeInterval(48 * 3600)
        let formatter = ISO8601DateFormatter()
        let farFutureStr = formatter.string(from: farFuture)

        // executeV2Core catches thrown JSONRPCErrors and wraps them in a refusal
        // envelope; the far-future guard therefore returns an isError:true result
        // rather than throwing at the transport level.  Both forms communicate
        // "caller error, not retryable" to the caller.
        let result = try await dispatcher.dispatch(
            name: "moot_dream",
            arguments: .object(["now": .string(farFutureStr)]))
        guard case let .object(obj) = result,
              case .bool(true)? = obj["isError"],
              let code = obj["structuredContent"]?.objectValue?["error"]?.objectValue?["code"]
        else {
            Issue.record("Expected isError:true refusal envelope; got: \(result)")
            return
        }
        #expect(code == .string("invalid_argument"),
                "far-future now must produce invalid_argument refusal; got code: \(code)")
    }

    /// A past `now` within the admission ceiling must be accepted AND used to
    /// stamp any associations the dream writes.
    ///
    /// Setup: a VectorStore-wired estate (token-bag embedding, same as
    /// DreamAssociatesDispatchTests) with three similar planted rows.  The dream
    /// runs with `now = "2021-01-01T00:00:00Z"` (far in the past, well within
    /// the 24 h ceiling), so associations are stamped with that date.
    ///
    /// Mutation gate: if `SelectedDreamAuthority.admit` ignores the proposed
    /// `now` and substitutes wall-clock instead, `association.filedAt` will be
    /// approximately 2026, not 2021, and the assertion fails ✗.
    @Test func dreamPastNowIsAdmittedAndStampsAssociations() async throws {
        // Wire a VectorStore-backed estate so the association sweep can find
        // similarity pairs among the planted rows.
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "dream-now-stamp-test")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let state = try await EstateDatabaseClassifier.classify(storage: storage)
        guard case .new(let newDatabase) = state else { throw NotANewEstateDatabase(state: state) }
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.fixtureCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Self.fixtureCaptureInstant)

        // Token-bag embedding: per-token FNV hash → 32-dim float projection.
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

        _ = try await GLKMigrationCatalog.createCurrentLayout(
            kit: kit, handle: handle, newDatabase: newDatabase, now: Self.fixtureCaptureInstant)
        try await kit.wireGLKSubstores(
            for: handle, backingStorage: storage,
            embeddingModels: [.randomIndexing(provider: provider)], now: Self.fixtureCaptureInstant)

        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        defer { Task { try? await kit.close(handle) } }

        // Plant three similar rows — high token-bag overlap guarantees proximity
        // pairs and thus at least one association written by the sweep.
        for phrase in [
            "the api timeout is thirty seconds on all endpoints",
            "the api timeout is sixty seconds on all endpoints",
            "the api timeout is ninety seconds on all endpoints",
        ] {
            _ = try await dispatcher.dispatch(
                name: "moot_file_memory",
                arguments: .object([
                    "content": .string(phrase),
                    "subject": .string(phrase),
                    "location": .string("test/notes"),
                    "impatient": .bool(true),
                ]))
        }

        // Known past instant — 2021-01-01T00:00:00Z.
        // Five years before wall-clock 2026, so the difference is unambiguous.
        let knownPastStr = "2021-01-01T00:00:00Z"
        let knownPast = Date(timeIntervalSince1970: 1_609_459_200)  // 2021-01-01

        let result = try await dispatcher.dispatch(
            name: "moot_dream",
            arguments: .object([
                "now": .string(knownPastStr),
                "associates": .string("all"),
            ]))

        guard case let .object(obj) = result,
              case .bool(false)? = obj["isError"]
        else {
            Issue.record("Expected successful dream; got: \(result)")
            return
        }

        // Read associations to verify the admitted `now` was used as the
        // filing timestamp, not wall-clock.
        let associations = try await kit.recallAssociations(handle)
        guard !associations.isEmpty else {
            // If no associations were written the proximity threshold wasn't
            // met (e.g. embedding model variation).  Report as a test failure
            // rather than silently passing, because a vacuous pass hides gate
            // misses.
            Issue.record("Expected at least one association from similar planted rows; got zero — the mutation gate cannot be verified")
            return
        }

        // Every association must be stamped within 60 seconds of the admitted
        // past instant.  A wall-clock stamp (2026) would be ~5 years away and
        // fail this assertion.
        let margin: TimeInterval = 60
        for assoc in associations {
            let diff = abs(assoc.filedAt.timeIntervalSince(knownPast))
            #expect(diff < margin,
                    "association.filedAt must be close to the admitted past (\(knownPastStr)); got \(assoc.filedAt) — diff \(diff) s > \(margin) s")
        }
    }
}
