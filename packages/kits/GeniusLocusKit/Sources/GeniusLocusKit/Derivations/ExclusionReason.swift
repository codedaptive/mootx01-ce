import Foundation

/// The qualified-exclusion reason grammar a typed fact result carries in
/// `coverage.reason`. Shared fixture:
/// `Tests/Fixtures/adr032033/P14-exclusion-reasons.json`.
///
/// ```text
/// reason     = exclusions / legacy / routing
/// exclusions = "qualified-exclusions-v2:" clause *( ";" clause )
/// legacy     = "qualified-exclusions-v1:" whole *( ";" whole )   ; read only
/// routing    = "qualified-routing-v3:" JSON [ (exclusions-string / null), selections ]
/// clause     = whole / scoped
/// whole      = digest "=" shapes
/// scoped     = digest "@" range *( "," range ) "=" shapes
/// range      = uint ":" uint                    ; start < end
/// uint       = "0" / ( %x31-39 *DIGIT )         ; fits a signed 64-bit integer
/// digest     = 64( DIGIT / %x61-66 )            ; a work-key digest, lowercase hex
/// shapes     = shape *( "," shape )
/// shape      = 1*( %x61-7A / DIGIT / "_" / "-" )
/// selections = JSON object, at least one member, each key a digest and each
///              value a DerivationCoverage
/// ```
///
/// A whole clause cites a whole-source qualification under the base policy;
/// a scoped clause cites a chunk qualification (`qualification-scope-v1`).
/// The legacy v1 prefix is the same value with whole clauses only: v1 is a
/// strict subset of v2 with the same meaning, so a stored v1 reason reads as
/// current and is never re-derived. Nothing writes v1. This device writes
/// scoped clauses (a positive route's chunk qualification) and, for a
/// checkpoint written before exclusion ranges were recorded, whole clauses;
/// it reads the routing form and never writes it.
///
/// The parse runs on bytes (`ReceivedText`). Every separator is ASCII, so
/// U+037E GREEK QUESTION MARK, which `Character ==` calls equal to `;`, is
/// never a separator; it is not a shape byte either, so a clause holding it is
/// refused. Any other prefix, an unknown version included, is refused.
enum ExclusionReason {
    /// The prefix written for exclusions.
    static let exclusionsV2 = "qualified-exclusions-v2:"
    /// The read-only prefix of the whole-clause subset; nothing writes it.
    static let exclusionsV1 = "qualified-exclusions-v1:"
    /// The prefix for a reason that also carries template selections.
    static let routingV3 = "qualified-routing-v3:"

    /// One clause: the cited qualification's work-key digest, its scope (nil
    /// for a whole-source qualification) and the shapes it excludes, in
    /// written order. Every string is ASCII by the grammar.
    struct Clause: Equatable, Sendable {
        let digest: String
        let scope: [SourceByteRange]?
        let shapes: [String]
    }

    /// A parsed reason.
    enum Parsed: Equatable {
        case exclusions([Clause])
        /// The routing body: the exclusions (nil when the writer had none)
        /// and the template-selection receipts by work-key digest, never empty.
        case routing(exclusions: [Clause]?, selections: [String: DerivationCoverage])

        /// The exclusion clauses and the selections, whichever form was written.
        var parts: (clauses: [Clause], selections: [String: DerivationCoverage]) {
            switch self {
            case let .exclusions(clauses): (clauses, [:])
            case let .routing(exclusions, selections): (exclusions ?? [], selections)
            }
        }
    }

    /// Parses a reason, or nil when it is not this grammar.
    static func parse(_ reason: String) -> Parsed? {
        if let body = ReceivedText.stripPrefix(reason, routingV3) {
            guard let routing = try? ReceivedJSON.decode(ReceivedRoutingBody.self, from: Data(body.utf8)),
                  !routing.selections.isEmpty, routing.selections.keys.allSatisfy(DerivationIdentity.isDigest) else { return nil }
            // The inner reason is the v2 form or nothing; never v1, never routing again.
            guard let inner = routing.exclusions else { return .routing(exclusions: nil, selections: routing.selections) }
            guard let innerBody = ReceivedText.stripPrefix(inner, exclusionsV2),
                  let clauses = clauses(innerBody, scopesAllowed: true) else { return nil }
            return .routing(exclusions: clauses, selections: routing.selections)
        }
        if let body = ReceivedText.stripPrefix(reason, exclusionsV2) { return clauses(body, scopesAllowed: true).map(Parsed.exclusions) }
        if let body = ReceivedText.stripPrefix(reason, exclusionsV1) { return clauses(body, scopesAllowed: false).map(Parsed.exclusions) }
        return nil
    }

    /// The v2 reason for `clauses` (callers pass at least one).
    static func formatExclusions(_ clauses: [Clause]) -> String {
        exclusionsV2 + clauses.map { clause in
            let scope = clause.scope.map { "@" + $0.map { "\($0.start):\($0.end)" }.joined(separator: ",") } ?? ""
            return clause.digest + scope + "=" + clause.shapes.joined(separator: ",")
        }.joined(separator: ";")
    }

    private static func clauses(_ body: String, scopesAllowed: Bool) -> [Clause]? {
        var parsed: [Clause] = []
        for clause in ReceivedText.split(body, on: ";") {
            guard let (reference, shapeList) = ReceivedText.splitOnce(clause, on: "=") else { return nil }
            let digest: String
            var scope: [SourceByteRange]?
            if let (cited, ranges) = ReceivedText.splitOnce(reference, on: "@") {
                guard scopesAllowed else { return nil }
                var bounds: [SourceByteRange] = []
                for text in ReceivedText.split(ranges, on: ",") {
                    guard let bound = range(text) else { return nil }
                    bounds.append(bound)
                }
                digest = cited; scope = bounds
            } else {
                digest = reference
            }
            let shapes = ReceivedText.split(shapeList, on: ",")
            guard DerivationIdentity.isDigest(digest), shapes.allSatisfy(isShape) else { return nil }
            parsed.append(Clause(digest: digest, scope: scope, shapes: shapes))
        }
        return parsed
    }

    private static func range(_ text: String) -> SourceByteRange? {
        guard let (start, end) = ReceivedText.splitOnce(text, on: ":"),
              let low = uint(start), let high = uint(end), low < high else { return nil }
        return SourceByteRange(start: low, end: high)
    }

    /// A canonical decimal: ASCII digits only, no sign, no leading zero, in
    /// the signed 64-bit range (`Int` is 64-bit on every supported
    /// target, macOS 15+ and iOS 18+ on Apple silicon).
    /// Every integer in a reason's text grammar (exclusion clause ranges,
    /// `qualification-scope-v1:`) goes through this; `Int64(String)` alone
    /// reads `+0`, `-0` and `012`. Integers inside a JSON reason body are read
    /// by `ReceivedJSON`'s integer rule instead.
    static func uint(_ text: String) -> Int? {
        let bytes = Array(text.utf8)
        guard !bytes.isEmpty, bytes.allSatisfy({ (48...57).contains($0) }),
              bytes.count == 1 || bytes[0] != 48 else { return nil }
        return Int64(text).map(Int.init)
    }

    private static func isShape(_ text: String) -> Bool {
        !text.isEmpty && text.utf8.allSatisfy { (97...122).contains($0) || (48...57).contains($0) || $0 == 95 || $0 == 45 }
    }
}
