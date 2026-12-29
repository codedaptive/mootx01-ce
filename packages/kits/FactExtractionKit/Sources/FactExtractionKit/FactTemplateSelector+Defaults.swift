import Foundation

extension FactTemplateSelector {
    /// Defaults to 510 content tokens, the standalone Arctic selector's budget.
    public var spanBudget: Int { 510 }

    /// Every pass over `spans`, then the route.
    public func find(spans: [String]) async throws -> [FactRoutedFinding] {
        var passes: [FactSelectorPass] = []
        for pass in 0..<findPasses { passes.append(try await findPass(pass, spans: spans)) }
        return try route(spans: spans, passes: passes)
    }
    /// A selector without a router: its entries, no groups.
    public func routeExplained(spans: [String], passes: [FactSelectorPass]) throws -> FactRouteExplanation {
        FactRouteExplanation(entries: try route(spans: spans, passes: passes), groups: [])
    }
}
