import Foundation

extension BridgeServer {
    /// The subject the bridge derives for a write tool that requires one: the
    /// content's first non-empty line, whitespace-trimmed, cut to 120 Unicode
    /// scalars. Exposed as `static` for unit testing.
    ///
    /// Scalars, not Characters. A grapheme cluster is one or more scalars, so a
    /// cut of 120 scalars holds at most 120 clusters: the receiver, which limits
    /// a subject to 120 grapheme clusters, accepts it. A cut of 120 Characters
    /// can hold more than 120 scalars (combining marks, emoji sequences), which a
    /// receiver counting scalars would refuse.
    static let derivedSubjectLimit = 120
    static func derivedSubject(from content: String) -> String {
        let firstLine = content
            .split(omittingEmptySubsequences: true, whereSeparator: \.isNewline)
            .map { $0.trimmingCharacters(in: .whitespaces) }
            .first { !$0.isEmpty } ?? "memory"
        return String(String.UnicodeScalarView(firstLine.unicodeScalars.prefix(derivedSubjectLimit)))
    }
}
