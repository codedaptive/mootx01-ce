// SubSpanRangesTests fixtures shared by the split files of the suite declared in SubSpanScoringTests.swift.

import CorpusKitTestSupport
import Foundation
import Testing
import PersistenceKit
@testable import PersistenceKitSQLite
@testable import CorpusKit
import CorpusKitProviders
import SynapseKit
import EngramLib

extension SubSpanRangesTests {
    // MARK: - Shared constant
    static let testNow = Date(timeIntervalSince1970: 1_700_000_000)

    // MARK: - Mock providers
    /// Routes `embedFloat` by text prefix.
    ///
    /// "target…" → vec_A = [1.0, 0.0] (the "query direction").
    /// Anything else → vec_B = [0.0, 1.0] (orthogonal).
    ///
    /// Cosine(vec_A, vec_A) = 1.0 → normalized (1+1)/2 = 1.0.
    /// Cosine(vec_A, vec_B) = 0.0 → normalized (0+1)/2 = 0.5.
    ///
    /// The rescue fixture exploits the sub-span whose extracted text starts
    /// with "target" to surface cosine 1.0 even when the whole-doc text does
    /// not start with "target" (whole-doc → vec_B → cosine 0.5 with query).
    struct FirstTokenRoutingProvider: EmbeddingProvider, @unchecked Sendable {
        let modelID = "test-first-token-routing-v1"
        let modelVersion = "1.0.0"

        // Two orthogonal unit directions in 2-d space.
        static let vecA: [Float] = [1.0, 0.0]  // "target" direction
        static let vecB: [Float] = [0.0, 1.0]  // "noise" direction

        /// Not exercised by SubSpanScoring — stub satisfies protocol requirement.
        func embed(_ text: String) async throws -> Engram {
            throw SynapseKitError.embeddingFailed(
                "FirstTokenRoutingProvider: embed() not needed for sub-span tests")
        }

        /// Returns vec_A for texts that start with the ASCII prefix "target",
        /// vec_B for everything else. Empty → empty (provider opt-out for empty).
        func embedFloat(_ text: String) async throws -> [Float] {
            guard !text.isEmpty else { return [] }
            return text.hasPrefix("target") ? Self.vecA : Self.vecB
        }
    }

    /// Float-lane opt-out provider: `embedFloat` always throws.
    ///
    /// Used in §4 to verify that `SubSpanScoring.score()` returns an empty dict
    /// when the provider cannot produce float embeddings (silent degradation).
    struct ThrowingFloatProvider: EmbeddingProvider, @unchecked Sendable {
        let modelID = "test-throwing-float-v1"
        let modelVersion = "1.0.0"

        func embed(_ text: String) async throws -> Engram {
            throw SynapseKitError.embeddingFailed(
                "ThrowingFloatProvider: embed() not used in sub-span tests")
        }

        func embedFloat(_ text: String) async throws -> [Float] {
            throw SynapseKitError.embeddingFailed(
                "ThrowingFloatProvider: no float lane — embedFloat always throws")
        }
    }

    // MARK: - Mock content source
    /// In-memory `CorpusContentSource` backed by a dictionary.
    ///
    /// Implements only `record(for:)`, `changes(since:limit:)`, and
    /// `activeContentIDs()`. SubSpanScoring.score() calls the default
    /// N-serial `records(for:)` implementation on the protocol, which
    /// delegates to `record(for:)`. This exercises the source-protocol
    /// path that the GLK LocusKit-backed adapter also uses.
    struct MapContentSource: CorpusContentSource, @unchecked Sendable {
        let backing: [CorpusContentID: CorpusContentRecord]

        func record(for id: CorpusContentID) async throws -> CorpusContentRecord? {
            backing[id]
        }

        func changes(since cursor: String?, limit: Int) async throws -> CorpusContentChangeBatch {
            .empty
        }

        func activeContentIDs() async throws -> [CorpusContentID] {
            Array(backing.keys).sorted()
        }
    }

    // MARK: - Engine helper (CorpusDocumentStore path)
    /// Float provider that maps texts to one-hot 384-d vectors by Unicode-scalar-sum
    /// mod 384, giving the same directionality contract as a token-sum provider.
    struct DirectionalFloatProvider: EmbeddingProvider, @unchecked Sendable {
        let modelID = "test-directional-v1"
        let modelVersion = "1.0.0"

        func embed(_ text: String) async throws -> Engram {
            throw SynapseKitError.embeddingFailed(
                "DirectionalFloatProvider: embed() not needed for sub-span tests")
        }

        func embedFloat(_ text: String) async throws -> [Float] {
            guard !text.isEmpty else { return [] }
            let sum = text.unicodeScalars.reduce(0) { $0 &+ Int32(bitPattern: $1.value) }
            let slot = Int((sum % 384 + 384) % 384)
            var v = [Float](repeating: 0.0, count: 384)
            v[slot] = 1.0
            return v
        }
    }

    // Helper: extract span text from a UTF-8 view given (start, length).
    func extractSpan(_ utf8: String.UTF8View, _ r: (utf8Start: Int, utf8Length: Int)) -> String? {
        guard r.utf8Start >= 0, r.utf8Start + r.utf8Length <= utf8.count else { return nil }
        let lo = utf8.index(utf8.startIndex, offsetBy: r.utf8Start)
        let hi = utf8.index(lo, offsetBy: r.utf8Length)
        return String(bytes: Array(utf8[lo..<hi]), encoding: .utf8)
    }
}
