// P11PrefetchingExtractor.swift
// A prefetching fact extractor fixture that logs its batch order.

import FactExtractionKit
import Foundation
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@_spi(Testing) @testable import GeniusLocusKit

/// A self-selecting `P11DutyExtractor` that records the batch's prefetch.
actor P11PrefetchingExtractor: FactExtractor, ShapedFactExtractor {
    private let inner = P11DutyExtractor()
    var log: [String] = []
    nonisolated var spec: FactExtractorModelSpec { inner.spec }
    nonisolated var selectsTemplates: Bool { true }
    nonisolated func shapeCapabilities() -> [FactShapeCapability] { inner.shapeCapabilities() }
    func extract(_ request: FactExtractionRequest) async throws -> FactExtractionResponse { try await inner.extract(request) }
    func extractShaped(_ request: ShapedFactRequest) async throws -> ShapedFactResult {
        log.append("extract " + request.request.sourceText)
        return try await inner.extractShaped(request)
    }
    func prefetch(_ requests: [ShapedFactRequest]) async {
        for request in requests where request.sourceContext?.contains("conversation_date") == true {
            log.append("prefetch " + request.request.sourceText)
        }
    }
    func endPrefetch() async { log.append("end") }
}
