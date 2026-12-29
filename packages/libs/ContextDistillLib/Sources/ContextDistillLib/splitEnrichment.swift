// Body and enrichment-trailer split; mirrors split_enrichment in distill_plus_converter.py.
// No regex: the TRAILER_RE scanner is hand-written in trailerRESearch.swift.

import Foundation

// MARK: - Enrichment trailer split

/// Splits a distilled string into its body and grammar-v1 enrichment trailer.
///
/// Mirrors Python's `split_enrichment`.
///
/// TRAILER_RE: `(?P<trailer>\s+\(\*\[\s.*?\s\]\*\))\s*$`  (re.DOTALL)
///
/// The function returns:
/// - `body`: text before the trailer, right-stripped of whitespace.
/// - `trailer`: the trailer group stripped of leading/trailing whitespace;
///   empty string when no trailer is present.
///
/// Public API. The expected input is the source with its enrichment trailer
/// appended (`original + " " + enrichment_trailer`). The split uses
/// `trailerRESearch` in trailerRESearch.swift.
public func splitEnrichment(_ text: String) -> (body: String, trailer: String) {
    let scalars = Array(text.unicodeScalars)
    guard let match = trailerRESearch(scalars) else {
        // No trailer — strip leading/trailing whitespace from the whole string.
        return (pyStrip(scalars).asString(), "")
    }
    let bodyScalars = pyRstrip(Array(scalars[..<match.start]))
    // trailer is groups[0] of the match.
    let trailerText: String
    if let grpStr = match.groups[0] {
        let grpScalars = Array(grpStr.unicodeScalars)
        trailerText = pyStrip(grpScalars).asString()
    } else {
        trailerText = ""
    }
    return (bodyScalars.asString(), trailerText)
}
