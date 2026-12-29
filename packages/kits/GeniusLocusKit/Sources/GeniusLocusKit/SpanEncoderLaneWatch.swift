// SpanEncoderLaneWatch.swift
//
// A span encoder bound to its estate's lane: it refuses to encode once the
// lane is dead, and reports a lane-fatal error (SpanEncoderLaneFault) to its
// owner before the error reaches the caller, so the lane is already off
// when the caller sees the throw.

import CorpusKit

/// Wraps `base` for one lane. An `encodeQuery` or `encodeSpans` first reads
/// `deadCause`: a non-nil cause throws `EncoderError.modelDead` with that
/// cause, with no call to `base` and no `onFatal`. Otherwise the call goes
/// to `base`; a lane-fatal `EncoderError` it throws awaits `onFatal` with
/// that error once per throw, then is rethrown; any other error is rethrown
/// with no callback. `reattemptEngine` also reads `deadCause` first: with a
/// non-nil cause it returns with no call to `base`, so a dead lane's model is
/// never loaded again; otherwise it goes to `base`. `computePlacement` always
/// goes to `base`. `handle` and `openGeneration` name the open whose lane
/// the watch was made for; the watch itself never reads them.
package struct SpanEncoderLaneWatch: SpanEncoder {
    package let base: any SpanEncoder
    let deadCause: @Sendable () async -> String?
    let onFatal: @Sendable (EncoderError) async -> Void
    /// The estate whose lane this watch belongs to; nil when the watch was
    /// made for no estate.
    let handle: EstateHandle?
    /// The generation of the open this watch was made for, as its caller
    /// read it; nil when the caller read none.
    let openGeneration: UInt64?

    init(
        base: any SpanEncoder, deadCause: @escaping @Sendable () async -> String?,
        onFatal: @escaping @Sendable (EncoderError) async -> Void,
        handle: EstateHandle? = nil, openGeneration: UInt64? = nil
    ) {
        self.base = base
        self.deadCause = deadCause
        self.onFatal = onFatal
        self.handle = handle
        self.openGeneration = openGeneration
    }

    package var spec: EncoderModelSpec { base.spec }

    package func encodeQuery(_ text: String) async throws -> [Float] {
        try await watched { try await base.encodeQuery(text) }
    }

    package func encodeSpans(_ spans: [String]) async throws -> [[Float]] {
        try await watched { try await base.encodeSpans(spans) }
    }

    package func computePlacement() async -> ComputePlacement? {
        await base.computePlacement()
    }

    package func reattemptEngine() async {
        guard await deadCause() == nil else { return }
        await base.reattemptEngine()
    }

    private func watched<T>(_ call: () async throws -> T) async throws -> T {
        if let cause = await deadCause() { throw EncoderError.modelDead(cause) }
        do {
            return try await call()
        } catch let error as EncoderError where SpanEncoderLaneFault.isLaneFatal(error) {
            await onFatal(error)
            throw error
        }
    }
}
