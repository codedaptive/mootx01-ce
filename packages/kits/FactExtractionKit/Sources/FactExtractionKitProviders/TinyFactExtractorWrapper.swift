import FactExtractionKit
import Foundation

/// Dual-surface extractor. Ordinary extraction remains byte-for-byte owned by
/// the activated extractor; shaped calls enter the same native Tiny
/// engine through the explicit template adapter.
public struct TinyFactExtractorWrapper: FactExtractor, ShapedFactExtractor {
    private let legacy: any FactExtractor
    private let shaped: any ShapedFactExtractor

    public init(legacy: any FactExtractor, shaped: any ShapedFactExtractor) {
        self.legacy = legacy
        self.shaped = shaped
    }

    public var spec: FactExtractorModelSpec { legacy.spec }
    public var executionIdentity: String? { legacy.executionIdentity }
    public func extract(_ request: FactExtractionRequest) async throws -> FactExtractionResponse {
        try await legacy.extract(request)
    }
    public func shapeCapabilities() -> [FactShapeCapability] { shaped.shapeCapabilities() }
    public func extractShaped(_ request: ShapedFactRequest) async throws -> ShapedFactResult {
        try await shaped.extractShaped(request)
    }
}
