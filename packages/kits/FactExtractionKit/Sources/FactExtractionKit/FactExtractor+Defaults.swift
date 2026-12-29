import Foundation

public extension FactExtractor {
    /// None: only an extractor with a judge that declares a cut has one.
    var defaultConfidenceFloor: Double? { nil }
    var executionIdentity: String? { nil }
    var templateLibrary: FactTemplateLibrary? { nil }
}
