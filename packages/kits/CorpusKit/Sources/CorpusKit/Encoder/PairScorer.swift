// PairScorer.swift
//
// The cross-encoder contract the retrieval-time rerank stage codes against.
//
// The scorer never sorts, never fuses and never truncates the span list:
// selection and fusion belong to the stage in GeniusLocusKit.


import Foundation

public protocol PairScorer: Sendable {
    var profile: CrossEncoderProfile { get }
    var backend: String { get }
    var deadReason: String? { get }
    func score(query: String, spans: [String]) async throws -> [Float]
    func computePlacement() async -> ComputePlacement?
    func reattemptEngine() async
}
