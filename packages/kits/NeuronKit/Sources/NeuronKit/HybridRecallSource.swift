// HybridRecallSource.swift
//
// The estate reads `hybridRecall` (HybridRecall.swift) makes, each bound to one estate.

import Foundation
import GeniusLocusKit
import IntellectusLib
import LocusKit
import SubstrateML

/// The estate reads hybrid recall makes, each already bound to one estate.
/// The public `hybridRecall(_:handle:on:now:tuning:cueTerms:scoredLane:)`
/// binds them to a live GeniusLocusKit and EstateHandle; tests pass fakes so
/// the fusion, rerank and telemetry run with no estate.
struct HybridRecallSource: Sendable {
    /// The estate identity; its `uuidString` is the `estate` tag on every
    /// recall telemetry sample.
    let estateUUID: UUID
    /// The provisioned "recall_tuning" manifest, `.default` when absent.
    let provisionedRecallTuning: @Sendable () async throws -> RecallTuningManifest
    /// One estate preference, its default when absent or malformed.
    let provisionedPreference: @Sendable (EstatePreferenceKey) async throws -> EstatePreferenceValue
    /// The frame lane: the `recall` verb over a `RecallFrame`.
    let recallFrame: @Sendable (RecallFrame) async throws -> [Drawer]
    /// The scored lane: the `recall` verb over a `GLKRecallRequest`.
    let recallScored: @Sendable (GLKRecallRequest) async throws -> GLKRecallResult

    /// Binds every read to `glk` and `handle`, as the public `hybridRecall` does.
    ///
    /// - Parameters:
    ///   - glk: The GeniusLocusKit actor that owns the estate.
    ///   - handle: The estate to recall from.
    ///   - now: The caller's instant, passed to both recall lanes, which
    ///     run at that instant (GENIUSLOCUSKIT_SPEC I-8).
    static func estate(glk: GeniusLocusKit, handle: EstateHandle, now: Date) -> HybridRecallSource {
        HybridRecallSource(
            estateUUID: handle.estateUUID,
            provisionedRecallTuning: { try await glk.provisionedRecallTuning(for: handle) },
            provisionedPreference: { key in try await glk.provisionedPreference(key, for: handle) },
            recallFrame: { frame in try await glk.recall(handle, frame, now: now) },
            recallScored: { request in try await glk.recall(handle, request, now: now) })
    }
}
