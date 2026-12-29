// SpanVectorReading.swift
//
// Part of the span column of the unionBest recall; SpanRerankStage.swift's
// header describes the stage and its seams.

import Foundation

/// Serving-generation span rows per item (sheet §3
/// `VectorStore.spanVectors(itemIDs:modelID:)`). Items with no rows under the
/// model are absent from the result.
public protocol SpanVectorReading: Sendable {
    func spanVectors(itemIDs: [String], modelID: String) async throws -> [String: [SpanRerankVector]]
}
