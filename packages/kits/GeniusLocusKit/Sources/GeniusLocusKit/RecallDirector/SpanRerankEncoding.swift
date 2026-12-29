// SpanRerankEncoding.swift
//
// Part of the span column of the unionBest recall; SpanRerankStage.swift's
// header describes the stage and its seams.

import Foundation

/// The query side of a span encoder as the recall stage reads it (sheet §7
/// `SpanEncoder`, narrowed to the two members recall needs).
public protocol SpanRerankEncoding: Sendable {
    /// The active registry model id (sheet §1, e.g. `minilm-l6-v2-w60`). The
    /// span rows are read under this id, so a model swap re-keys the lookup
    /// and the duty's re-encode under the new id is what makes hits reappear.
    var modelID: String { get }

    /// Encode one query: applies the model's query prefix, pools, and
    /// L2-normalises, so a dot product against a stored span is a cosine.
    func encodeQuery(_ text: String) async throws -> [Float]
}
