// Dependency-group passage views: the public build, order and skim entry points.

import Foundation

/// Builds dependency-group passage views with stable lexical ordering, without
/// qualifying meaning. Whitespace remains in its original output slot.
public enum PassageViews {
    public static let version = "dependency-groups-utf8-v1"
    typealias S = Unicode.Scalar

    public static func build(body: String, query: String, budget: Int) throws -> PassageViewPair {
        guard budget > 0 else { throw PassageViewError.invalidBudget }
        let s = Array(body.unicodeScalars); let groups = groups(s); let terms = words(Array(query.unicodeScalars))
        let scores = groups.map { terms.intersection(words(Array(s[$0[0]..<$0[1]]))).count }
        let order = groups.indices.sorted { scores[$0] == scores[$1] ? $0 < $1 : scores[$0] > scores[$1] }
        return PassageViewPair(plain: render(s, groups, Array(groups.indices), budget), ordered: render(s, groups, order, budget))
    }
    public static func orderReducer(body: String, query: String = "") -> String {
        // Int.max is always a valid budget; ordering retains every source byte.
        try! build(body: body, query: query, budget: Int.max).ordered.fullText
    }
    public static func skim(body: String, query: String = "", budget: Int, ordered: Bool = true) throws -> PassageViewResult {
        let pair = try build(body: body, query: query, budget: budget)
        return ordered ? pair.ordered : pair.plain
    }
}
