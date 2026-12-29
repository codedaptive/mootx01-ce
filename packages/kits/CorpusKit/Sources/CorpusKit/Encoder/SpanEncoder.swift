// SpanEncoder.swift

import Foundation

public protocol SpanEncoder: Sendable {
    var spec: EncoderModelSpec { get }
    var deadReason: String? { get }
    func encodeQuery(_ text: String) async throws -> [Float]
    func encodeSpans(_ spans: [String]) async throws -> [[Float]]
    func computePlacement() async -> ComputePlacement?
    func reattemptEngine() async
}
