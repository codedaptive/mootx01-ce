import Foundation

/// How the gather sources' sets combine. Codable as its raw string.
public enum GatherCombine: String, Sendable, Equatable, Codable {
    /// Every id any source returned, in source order, each once.
    case union
    /// The ids every source returned, in the first source's order.
    case intersect
    /// Each source after the first is scoped to the previous source's set
    /// (a search through `Filter.idIn`; a chain walk keeps only the ids the
    /// set holds); the result is the last source's set.
    case feed
}
