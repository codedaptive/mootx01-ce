import Foundation

/// The wire configuration of one composed recall: every key is required (a
/// missing key fails to decode; an unknown operator name fails to decode).
public struct ComposedRecallConfig: Sendable, Equatable, Codable {
    /// The user's words, verbatim: the score reads' query and every search
    /// source's default text.
    public let query: String
    /// The gather sources, at least one.
    public let gather: [GatherSource]
    /// How the sources' sets combine.
    public let combine: GatherCombine
    /// The sequence slot.
    public let sequence: ComposedSequence
    /// The select slot.
    public let select: ComposedSelect
    /// Units returned (the pick's limit), at least 1.
    public let limit: Int
    /// Per-unit body budget in Unicode scalars, at least 1.
    public let unitBudgetChars: Int

    /// A configuration.
    public init(query: String, gather: [GatherSource], combine: GatherCombine,
                sequence: ComposedSequence, select: ComposedSelect, limit: Int, unitBudgetChars: Int) {
        self.query = query
        self.gather = gather
        self.combine = combine
        self.sequence = sequence
        self.select = select
        self.limit = limit
        self.unitBudgetChars = unitBudgetChars
    }
}
