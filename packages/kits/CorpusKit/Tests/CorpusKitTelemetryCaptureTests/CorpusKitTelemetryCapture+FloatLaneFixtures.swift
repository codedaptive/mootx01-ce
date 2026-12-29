import CorpusKitTestSupport
import Foundation
import Synchronization
import Testing
import PersistenceKit
@testable import CorpusKit
@testable import CorpusKitWholeRecordDense
import CorpusKitProviders
import IntellectusLib
import SynapseKit
import EngramLib

extension CorpusKitTelemetryCapture {
    // MARK: - Helpers

    static let fixedNow = Date(timeIntervalSinceReferenceDate: 1_600_000)

    /// Creates a fresh SQLite-backed Corpus with the default deterministic
    /// provider. Deterministic embedFloat succeeds; an empty corpus produces
    /// unavailableNoFloatRows rather than provider opt-out.
    static func makeDeterministicCorpus() async throws -> Corpus {
        let storage = try makeScratchStorage()
        return try await Corpus(storage: storage, model: .deterministic)
    }

    /// Stable 384-d provider whose values depend on text length mod 8,
    /// so different texts produce distinguishably different vectors.
    struct StableFloatProvider: EmbeddingProvider, @unchecked Sendable {
        let modelID: String = "test-stable-float-v1"
        let modelVersion: String = "1.0.0"

        func embed(_ text: String) async throws -> Engram { Engram.zero }

        func embedFloat(_ text: String) async throws -> [Float] {
            // Value depends on UTF-8 byte count mod 8 so texts of different
            // lengths produce distinguishably different vectors.
            let base = Float(text.utf8.count % 8 + 1) / 8.0
            return Array(repeating: base, count: 384)
        }
    }

    /// Creates a fresh SQLite-backed Corpus with a stable 384-d provider.
    /// The provider returns a vector whose magnitude depends on the text length,
    /// so floatNearest can store and retrieve float rows.
    static func makeFloatCorpus() async throws -> Corpus {
        let storage = try makeScratchStorage()
        return try await Corpus(
            storage: storage,
            model: .randomIndexing(provider: StableFloatProvider())
        )
    }

    // MARK: - ThrowingProvider (test-only seam)
    //
    // A minimal EmbeddingProvider whose `embedFloat` always throws SynapseKitError.embeddingFailed.
    // `embed` returns a valid (deterministic) engram so ingest and BM25 recall work normally;
    // only the float lane is dark. Injected via Corpus.init(storage:provider:) — the internal
    // test seam for forcing the providerOptOut path.

    struct ThrowingFloatProvider: EmbeddingProvider, @unchecked Sendable {
        let modelID: String = "test-throwing-float-v1"
        let modelVersion: String = "1.0.0"

        /// Normal embed — returns a fixed 256-bit zero engram. Enough for BM25/vector
        /// binary lanes to work; not semantically meaningful.
        func embed(_ text: String) async throws -> Engram {
            // Zero engram satisfies the cross-provider contract for empty strings
            // and is stable across calls — sufficient for the test fixtures here.
            return Engram.zero
        }

        /// Float lane opt-out: always throws embeddingFailed.
        /// This is the production default for any provider that does not override
        /// embedFloat — replicated here explicitly so the force-test is crystal clear.
        func embedFloat(_ text: String) async throws -> [Float] {
            throw SynapseKitError.embeddingFailed(
                "ThrowingFloatProvider: embedFloat is disabled (test-only opt-out)")
        }
    }
}
