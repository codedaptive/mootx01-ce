import Foundation

/// A selector with one model that lists each span on its own (the
/// standalone Arctic selector, and test selectors): one pass, and the route
/// is every span's list in span order.
public protocol FactSpanListSelector: FactTemplateSelector {
    /// The span's list: at most one entry per template and variant, ordered by
    /// descending confidence, then template name, then variant name
    /// (`FactFinderList.ordered`). An empty list routes the span nowhere.
    func find(text: String) async throws -> [FactTemplateFinding]
}
