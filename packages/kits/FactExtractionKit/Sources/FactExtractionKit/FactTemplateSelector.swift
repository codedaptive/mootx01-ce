import Foundation

/// Splits a source into spans and routes the record (the source's spans) to
/// templates (contract C16 v3). The routing policy (the finder router's
/// trust and cuts, or the standalone Arctic manifest's threshold) belongs to
/// the selector, because it is fitted with the selector's weights.
///
/// A selector runs its models in passes, one model per pass, so a batch can
/// run every record through one model before the next loads (the fact
/// batch's prefetch). `find(spans:)` runs every pass and routes.
public protocol FactTemplateSelector: Sendable {
    /// The content-token budget used to split a source before selector passes.
    var spanBudget: Int { get }
    func split(text: String, maximumContentTokens: Int) async throws -> [FactTemplateSourceSpan]
    /// How many model passes routing a record takes.
    var findPasses: Int { get }
    /// Pass `pass` (0..<`findPasses`) over a record's spans, in record order.
    func findPass(_ pass: Int, spans: [String]) async throws -> FactSelectorPass
    /// The record's routed entries from every pass (`passes[i]` is pass i):
    /// each names the span Tiny reads and the template it renders, at most
    /// one per span, template and variant, in send order. An empty list routes
    /// the record nowhere.
    func route(spans: [String], passes: [FactSelectorPass]) throws -> [FactRoutedFinding]
    /// `route` with the decision behind it: the same entries, and for a
    /// router each finder group's variant probabilities and output. The
    /// selected-Tiny extractor generates from these entries, so what an
    /// observer sees is the route that ran.
    func routeExplained(spans: [String], passes: [FactSelectorPass]) throws -> FactRouteExplanation
}
