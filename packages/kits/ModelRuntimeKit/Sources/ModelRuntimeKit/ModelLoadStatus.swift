import Foundation

/// One model's load state: `unit` is where it runs (absent while waiting or
/// off), `reason` why it is lower, waiting or off.
public struct ModelLoadStatus: Sendable, Equatable, Codable {
    /// The model: its model id, a package id for a backend, or a hosted
    /// model's name.
    public let model: String
    /// Where it stands.
    public let state: ModelLoadState
    /// Where it runs; nil while waiting or off.
    public let unit: ModelComputeUnit?
    /// Why it is lower, waiting or off; nil when running.
    public let reason: String?

    /// The state of `model`: on `unit`, for `reason`.
    public init(model: String, state: ModelLoadState, unit: ModelComputeUnit? = nil, reason: String? = nil) {
        self.model = model
        self.state = state
        self.unit = unit
        self.reason = reason
    }

    /// The `--gpu-first` value a waiting model's reason names: the model a
    /// fresh mootai starts GPU-first to run it. Nil in any other state, and
    /// nil when the reason lacks the hint, has no closing quote, or names an
    /// empty value. Computed, not stored, so the JSON of a status is
    /// unchanged. The value runs from the reason's last `gpuFirstHint` to its
    /// last quote: a refusal reason may itself contain the hint text (the
    /// value is read after its last occurrence), and a model id carrying a
    /// quote round-trips; a model id or load label must not contain the hint
    /// text. Text after the last quote is ignored. The search is by Unicode
    /// scalar, not by `Character`: a model id opening with a combining mark
    /// would otherwise merge with the hint's closing quote into one grapheme
    /// and miss.
    public var gpuFirstValue: String? {
        guard state == .waiting, let reason else { return nil }
        let scalars = Array(reason.unicodeScalars)
        let hint = Array(Self.gpuFirstHint.unicodeScalars)
        guard scalars.count >= hint.count,
              let start = stride(from: scalars.count - hint.count, through: 0, by: -1)
                .first(where: { scalars[$0..<$0 + hint.count].elementsEqual(hint) }) else { return nil }
        let rest = scalars[(start + hint.count)...]
        // `end > startIndex`: an empty value (`--gpu-first ""`) names no model.
        guard let end = rest.lastIndex(of: "\""), end > rest.startIndex else { return nil }
        var value = String.UnicodeScalarView()
        value.append(contentsOf: rest[..<end])
        return String(value)
    }

    /// What a waiting reason carries before the quoted `--gpu-first` value and
    /// its closing quote; `ModelHost.record(_:failure:)` builds the reason with
    /// it and `gpuFirstValue` reads the value back.
    static let gpuFirstHint = "restart mootai with --gpu-first \""
}
