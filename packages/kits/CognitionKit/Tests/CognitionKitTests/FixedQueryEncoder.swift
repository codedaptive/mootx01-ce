// FixedQueryEncoder.swift
//
// The span query encoder ComposedRecallTests registers on its estate.

import Foundation
@testable import GeniusLocusKit

/// A query encoder that returns one fixed vector: the span score reads rows,
/// never a model.
struct FixedQueryEncoder: SpanRerankEncoding {
    let modelID: String
    let vector: [Float]
    func encodeQuery(_ text: String) async throws -> [Float] { vector }
}
