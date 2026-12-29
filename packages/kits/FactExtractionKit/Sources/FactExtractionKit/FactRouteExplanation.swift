import Foundation

/// A record's route with the decision behind it
/// (`FactTemplateSelector.routeExplained`). `entries` is the route the
/// extractor generates from; `groups` is empty for a selector with no router
/// (a span-list selector).
public struct FactRouteExplanation: Sendable, Equatable {
    public let entries: [FactRoutedFinding]
    public let groups: [FactRouteGroupDetail]
    public init(entries: [FactRoutedFinding], groups: [FactRouteGroupDetail]) {
        self.entries = entries; self.groups = groups
    }
}
