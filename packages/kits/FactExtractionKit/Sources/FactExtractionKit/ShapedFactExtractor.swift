import Foundation

public protocol ShapedFactExtractor: Sendable {
    var selectsTemplates: Bool { get }
    func shapeCapabilities() -> [FactShapeCapability]
    func extractShaped(_ request: ShapedFactRequest) async throws -> ShapedFactResult
    /// Prepares the answers `requests` will need, stage by stage, before they
    /// are extracted one by one; `extractShaped` then gives each the result it
    /// would have had without the prefetch. GeniusLocusKit's fact batch calls
    /// it with the batch's requests and ends it with `endPrefetch()`.
    func prefetch(_ requests: [ShapedFactRequest]) async
    /// Drops what `prefetch` prepared.
    func endPrefetch() async
}
