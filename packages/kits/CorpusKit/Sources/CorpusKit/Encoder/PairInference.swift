// PairInference.swift

import Foundation

public protocol PairInference: Sendable {
    var backend: String { get }
    var fixedLength: Int? { get }
    var deadReason: String? { get }
    func logits(query: String, spans: [String]) async throws -> [Float]
    func computePlacement() async -> ComputePlacement?
    func reattemptEngine() async
}
