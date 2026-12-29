// GeniusLocusKit+CrossEncoderLimits.swift — GeniusLocusKit
//
// The cross-encoder stage's surface: the packaged profiles this build knows,
// the per-estate manifest limits (`cross_encoder_pool`,
// `cross_encoder_head`, `cross_encoder_spans`, `cross_encoder_profile`), the
// registry a host or test registers a scorer through, and the stage as the
// director runs it. The scorer's own lifecycle (check at open, load at the
// first rerank, idle release, retry after a failed load) is
// CrossEncoderLifecycle.swift. The bulk lane (whole-pool scoring under the
// developer signal log) shares the lifecycle's scorer while
// `encoder.bulk_compute_unit` matches `encoder.compute_unit`, and otherwise
// builds its own on first use (`bulkPairScorer`), held until close.
//
// This file holds the packaged profiles and the manifest limits; the registry, the
// bulk lane's scorer and the stage sit in GeniusLocusKit+registerPairScorer.swift,
// GeniusLocusKit+bulkPairScorer.swift and GeniusLocusKit+scoreCrossColumn.swift.

import Foundation
import CorpusKit
import CorpusKitProviders
import LocusKit
import MootProductIdentity
import OSLog

public extension GeniusLocusKit {

    /// Manifest key: maximum candidates handed to the stage (Int).
    static var crossEncoderPoolMetaKey: String { "cross_encoder_pool" }
    /// Manifest key: maximum scored candidates (Int).
    static var crossEncoderHeadMetaKey: String { "cross_encoder_head" }
    /// Manifest key: maximum spans per scored candidate (Int).
    static var crossEncoderSpansMetaKey: String { "cross_encoder_spans" }
    /// Manifest key: the packaged profile id a directive without one should
    /// mean; informational until the verb surface carries directives.
    static var crossEncoderProfileMetaKey: String { "cross_encoder_profile" }

    /// The profiles this build packages, by `modelID`. One today.
    static var packagedCrossEncoderProfiles: [String: CrossEncoderProfile] {
        [CrossEncoderProfile.minilmL6.modelID: CrossEncoderProfile.minilmL6]
    }

    // MARK: - Manifest limits

    /// Store the three limits on the estate manifest. Values above the
    /// packaged profile's maxima are stored as given and clamped on read.
    func provisionCrossEncoderLimits(pool: Int, head: Int, spans: Int, for handle: EstateHandle) async throws {
        let estate = try estate(for: handle)
        do {
            try await estate.setMeta(key: Self.crossEncoderPoolMetaKey, value: String(pool))
            try await estate.setMeta(key: Self.crossEncoderHeadMetaKey, value: String(head))
            try await estate.setMeta(key: Self.crossEncoderSpansMetaKey, value: String(spans))
        } catch {
            throw remap(verb: "provisionCrossEncoderLimits", estateID: handle.estateUUID.uuidString, error: error)
        }
    }

    /// The limits for `profile` at the recall effort level `effort` on
    /// `handle`: each manifest key when present and a positive integer, else
    /// the level's value; pool and head clamped to
    /// `CrossEncoderLimits.poolCeiling`, spans to the profile's.
    func provisionedCrossEncoderLimits(
        profile: CrossEncoderProfile, effort: CrossEncoderEffort, for handle: EstateHandle
    ) async -> CrossEncoderLimits {
        // The level's pool and head are the DEFAULTS (low is the profile's
        // own 50 / 30). A manifest key replaces the level's value: it may raise
        // pool and head up to the ceiling so an estate can score its whole
        // candidate pool (the signal log's cross column for every row), or
        // lower them, which bounds every level. Spans never rise above the
        // profile (every level's spans are the profile's 3).
        let pool = min(CrossEncoderLimits.poolCeiling, await positiveIntMeta(key: Self.crossEncoderPoolMetaKey, for: handle) ?? effort.pool)
        let head = min(CrossEncoderLimits.poolCeiling, await positiveIntMeta(key: Self.crossEncoderHeadMetaKey, for: handle) ?? effort.head)
        let spans = min(profile.spans, await positiveIntMeta(key: Self.crossEncoderSpansMetaKey, for: handle) ?? min(profile.spans, effort.spans))
        return CrossEncoderLimits(pool: pool, head: head, spans: spans)
    }

    /// Fail-quiet positive-Int manifest read shared with the encoder keys.
    private func positiveIntMeta(key: String, for handle: EstateHandle) async -> Int? {
        guard let estate = try? estate(for: handle),
              let raw = try? await estate.meta(key: key),
              let value = Int(raw.trimmingCharacters(in: .whitespaces)),
              value > 0 else {
            return nil
        }
        return value
    }
}
