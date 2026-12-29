// DeadSpanEncoderLane.swift
//
// The marker an estate's span-encoder registry holds after a lane-fatal
// error (SpanEncoderLaneFault): it keeps the dead model's spec and cause, and
// refuses every encoding without touching a model. Being registered, it is
// dropped by close with the rest of the open's encoder state.

import CorpusKit

/// A span encoder whose lane is off: `encodeQuery` and `encodeSpans` throw
/// `EncoderError.modelDead(cause)` at once, `computePlacement` is `nil`
/// (nothing is loaded) and `reattemptEngine` does nothing.
struct DeadSpanEncoderLane: SpanEncoder {
    let spec: EncoderModelSpec
    /// Why the lane went off, as written in the lane-off log line.
    let cause: String

    init(spec: EncoderModelSpec, cause: String) {
        self.spec = spec
        self.cause = cause
    }

    func encodeQuery(_ text: String) async throws -> [Float] {
        throw EncoderError.modelDead(cause)
    }

    func encodeSpans(_ spans: [String]) async throws -> [[Float]] {
        throw EncoderError.modelDead(cause)
    }

    func computePlacement() async -> ComputePlacement? { nil }

    func reattemptEngine() async {}
}
