import Foundation

extension FactSpanListSelector {
    public var findPasses: Int { 1 }
    public func findPass(_ pass: Int, spans: [String]) async throws -> FactSelectorPass {
        var lists: [[FactTemplateFinding]] = []
        for span in spans { lists.append(try await find(text: span)) }
        return .lists(lists)
    }
    public func route(spans: [String], passes: [FactSelectorPass]) throws -> [FactRoutedFinding] {
        guard passes.count == 1, case .lists(let lists) = passes[0], lists.count == spans.count
        else { throw FactExtractionError.invalidRequest("selector pass contract mismatch") }
        return lists.enumerated().flatMap { index, list in list.map { FactRoutedFinding(span: index, finding: $0) } }
    }
}
