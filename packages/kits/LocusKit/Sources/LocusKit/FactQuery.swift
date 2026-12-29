import Foundation

/// Structured, bounded fact-store query. `predicateIDs` must be explicit;
/// this API never turns a semantic question into dense retrieval.
public struct FactQuery: Codable, Equatable, Sendable {
    public let catalogID: String
    public let shapeID: String?
    public let predicateIDs: [String]
    public let subject: String?
    public let textQuery: String?
    public let maxFactSensitivity: Int64?
    public let exportableFactsOnly: Bool
    public let object: String?
    public let predicate: String?
    /// Any-of template filter (ADR-037): when present, only facts with
    /// `templateBitmap & templateMask != 0` are returned. Must be positive.
    public let templateMask: Int64?
    /// Review-state filter (contract 2.0.0 C17): when present, only facts in
    /// this state are returned. Nil returns both.
    public let reviewState: KGFactReviewState?
    /// Event-time window (the ARIA `start_date` / `end_date` bounds): when
    /// present, only facts whose event time (`filedAt`) is at or after
    /// `eventAfter` and at or before `eventBefore` are returned. Both bounds
    /// are inclusive; nil leaves that side open. Applied before paging, so a
    /// page and its cursor see only facts inside the window.
    public let eventAfter: Date?
    public let eventBefore: Date?
    public let scope: FactSourceScope
    public let sourceStates: Set<FactSourceState>
    public let assertionKinds: Set<KGAssertionKind>
    public let polarities: Set<KGFactPolarity>
    public let modalities: Set<KGFactModality>
    public let limit: Int
    public let cursor: String?

    public init(catalogID: String, shapeID: String? = nil, predicateIDs: [String],
                subject: String? = nil, scope: FactSourceScope = .estate,
                sourceStates: Set<FactSourceState> = [.current],
                assertionKinds: Set<KGAssertionKind> = [.asserted],
                polarities: Set<KGFactPolarity> = [.positive],
                modalities: Set<KGFactModality> = [.factual, .quoted],
                limit: Int = 100, cursor: String? = nil,
                textQuery: String? = nil, object: String? = nil, predicate: String? = nil,
                maxFactSensitivity: Int64? = nil, exportableFactsOnly: Bool = false,
                templateMask: Int64? = nil, reviewState: KGFactReviewState? = nil,
                eventAfter: Date? = nil, eventBefore: Date? = nil) {
        self.catalogID = catalogID
        self.shapeID = shapeID
        self.predicateIDs = predicateIDs
        self.subject = subject
        self.textQuery = textQuery
        self.maxFactSensitivity = maxFactSensitivity
        self.exportableFactsOnly = exportableFactsOnly
        self.object = object
        self.predicate = predicate
        self.templateMask = templateMask
        self.reviewState = reviewState
        self.eventAfter = eventAfter
        self.eventBefore = eventBefore
        self.scope = scope
        self.sourceStates = sourceStates
        self.assertionKinds = assertionKinds
        self.polarities = polarities
        self.modalities = modalities
        self.limit = limit
        self.cursor = cursor
    }

    var cursorBinding: FactQuery {
        FactQuery(catalogID: catalogID, shapeID: shapeID, predicateIDs: predicateIDs,
                  subject: subject, scope: scope, sourceStates: sourceStates,
                  assertionKinds: assertionKinds, polarities: polarities,
                  modalities: modalities, limit: limit, cursor: nil,
                  textQuery: textQuery, object: object, predicate: predicate, maxFactSensitivity: maxFactSensitivity, exportableFactsOnly: exportableFactsOnly,
                  templateMask: templateMask, reviewState: reviewState,
                  eventAfter: eventAfter, eventBefore: eventBefore)
    }
}
