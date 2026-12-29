// DreamingPolicy+Codable.swift
//
// DreamingPolicy's Codable conformance, with a custom decoder (S-623). It
// decodes every key as the synthesized decoder would, except
// `betaPruneWindowSeconds`, which falls back to
// `DreamingPolicy.defaultBetaPruneWindowSeconds` when absent. A policy saved
// before that field existed must still load: the manifest store loads with
// `try?`, so a decode failure would silently reset the whole policy to
// `.default`.
//
// The whole conformance lives here, with explicit `CodingKeys`, because a
// synthesized `CodingKeys` is private to the file that declares the type and
// so cannot be used by a decoder in this file. The keys and the encoder write
// exactly what the synthesized conformance wrote: one key per stored property,
// named after it.

import Foundation

extension DreamingPolicy: Codable {
    private enum CodingKeys: String, CodingKey {
        case minSuccessRate
        case minConfidence
        case minAttempts
        case tickIntervalMs
        case eventObservationThreshold
        case betaPruneWindowSeconds
    }

    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        self.init(
            minSuccessRate: try c.decode(Float.self, forKey: .minSuccessRate),
            minConfidence: try c.decode(Float.self, forKey: .minConfidence),
            minAttempts: try c.decode(Int.self, forKey: .minAttempts),
            tickIntervalMs: try c.decode(Int.self, forKey: .tickIntervalMs),
            eventObservationThreshold: try c.decode(Int.self, forKey: .eventObservationThreshold),
            betaPruneWindowSeconds: try c.decodeIfPresent(Double.self, forKey: .betaPruneWindowSeconds)
                ?? Self.defaultBetaPruneWindowSeconds
        )
    }

    public func encode(to encoder: Encoder) throws {
        var c = encoder.container(keyedBy: CodingKeys.self)
        try c.encode(minSuccessRate, forKey: .minSuccessRate)
        try c.encode(minConfidence, forKey: .minConfidence)
        try c.encode(minAttempts, forKey: .minAttempts)
        try c.encode(tickIntervalMs, forKey: .tickIntervalMs)
        try c.encode(eventObservationThreshold, forKey: .eventObservationThreshold)
        try c.encode(betaPruneWindowSeconds, forKey: .betaPruneWindowSeconds)
    }
}
