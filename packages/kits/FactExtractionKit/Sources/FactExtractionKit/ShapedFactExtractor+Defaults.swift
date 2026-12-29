import Foundation

extension ShapedFactExtractor {
    /// No prefetch: each request runs its stages when it is extracted.
    public func prefetch(_ requests: [ShapedFactRequest]) async {}
    public func endPrefetch() async {}
}

public extension ShapedFactExtractor { var selectsTemplates: Bool { false } }
