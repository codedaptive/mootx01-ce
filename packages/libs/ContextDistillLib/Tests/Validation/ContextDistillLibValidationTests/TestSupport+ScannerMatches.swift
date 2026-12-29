// Scanner match loading, assertions and the pattern list for the scanner validation tests.

import Testing
@testable import ContextDistillLib
import Foundation

/// Converts match tuples in the same JSON row order as the bed's text vectors.
func makeScannerMatches(bed: String) -> [[String: [(Int, Int, [String?])]]] {
    return (scannerRows.byBed[bed] ?? []).map { row in
        // matches: { PATTERN_NAME: [{s,e,g:[full,cap1,cap2,...]}, ...] }
        let pm = (row["matches"] as? [String: Any]) ?? [:]
        var parsedMatches: [String: [(Int, Int, [String?])]] = [:]
        for (name, matchesAny) in pm {
            guard let matchArr = matchesAny as? [[String: Any]] else { continue }
            parsedMatches[name] = matchArr.compactMap { m -> (Int, Int, [String?])? in
                guard let s = m["s"] as? Int,
                      let e = m["e"] as? Int
                else { return nil }
                // g[0] = full match (Python m.group(0)) — skip; not in MatchResult.
                // g[1+] = capturing groups (Python m.groups()).
                let gAny = m["g"] as? [Any] ?? []
                let groups: [String?] = gAny.dropFirst().map { g -> String? in
                    if g is NSNull { return nil }
                    return g as? String
                }
                return (s, e, groups)
            }
        }
        return parsedMatches
    }
}

let scannerMatchesDebug7 = makeScannerMatches(bed: "debug7")
let scannerMatchesSample30 = makeScannerMatches(bed: "sample30")
let scannerMatchesLocomo = makeScannerMatches(bed: "locomo")
let scannerMatchesBlind200 = makeScannerMatches(bed: "blind200")

/// Loads a bed's match tuples only when scanner conformance needs them.
func loadScannerMatches(bed: String) -> [[String: [(Int, Int, [String?])]]] {
    switch bed {
    case "debug7": return scannerMatchesDebug7
    case "sample30": return scannerMatchesSample30
    case "locomo": return scannerMatchesLocomo
    case "blind200": return scannerMatchesBlind200
    default: preconditionFailure("Unknown scanner vector bed: \(bed)")
    }
}

// MARK: - Scanner assertion helper

/// Asserts that `finditer(pattern:in:)` matches the expected decoded triples.
func assertPatternMatches(
    _ patternName: String,
    scalars: [Unicode.Scalar],
    expected: [(Int, Int, [String?])],
    drawerID: String
) {
    let actual = finditer(pattern: patternName, in: scalars)

    #expect(
        actual.count == expected.count,
        "Pattern \(patternName) count mismatch for \(drawerID): expected \(expected.count), got \(actual.count)"
    )

    let limit = min(actual.count, expected.count)
    for idx in 0 ..< limit {
        let (es, ee, eg) = expected[idx]
        let am = actual[idx]
        let expStr = fmtMatch(start: es, end: ee, groups: eg)
        let actStr = fmtMatch(start: am.start, end: am.end, groups: am.groups)
        #expect(
            am.start == es && am.end == ee && am.groups == eg,
            "Pattern \(patternName) match[\(idx)] for \(drawerID): expected \(expStr), got \(actStr)"
        )
    }
}

/// Pretty-prints a match triple for failure messages.
func fmtMatch(start: Int, end: Int, groups: [String?]) -> String {
    let gStr = groups.map { $0.map { "\"\($0)\"" } ?? "nil" }.joined(separator: ", ")
    return "[\(start), \(end), [\(gStr)]]"
}

/// All 26 pattern names in declaration order (must match the finditer.swift dispatch).
let allPatternNames: [String] = [
    "TRAILER_RE", "PIPE_SPLIT_RE", "INLINE_NUMBERED_RE", "LIST_MARKER_RE",
    "WORD_RE", "NUMBER_RE", "DATE_RE", "CAPITALIZED_RE",
    "GREETING_PREFIX_RE", "GREETING_ONLY_RE", "DIALOGUE_FILLER_ONLY_RE",
    "REVISION_MARKER_RE", "INITIAL_DRAFT_MARKER_RE", "OPERATIVE_RE",
    "TURN_FILLER_RE", "ASSISTANT_BOILERPLATE_RE", "EMBEDDED_USER_FACT_RE",
    "FENCE_OPEN_RE", "MARKDOWN_HEADING_RE", "BOLD_HEADING_RE",
    "FIELD_LINE_RE", "TABLE_SEPARATOR_RE", "DIAGRAM_RE",
    "POLARITY_ONLY_RE", "TRANSFORM_FOLLOWUP_RE", "QUANTITY_VALUE_RE",
]

/// Runs all 26 pattern scanners against all rows in one bed.
func runScannerConformance(bed: String) {
    let patternMatches = loadScannerMatches(bed: bed)
    for (index, v) in loadScannerVectors(bed: bed).enumerated() {
        let scalars = Array(v.original.unicodeScalars)
        for name in allPatternNames {
            let expected = patternMatches[index][name] ?? []
            assertPatternMatches(name, scalars: scalars, expected: expected, drawerID: v.drawerID)
        }
    }
}

/// Reconstructs the p23 string (original + optional trailer) that splitEnrichment
/// expects, exactly as gen_scanner_vectors.py does:
///   combined = original + " " + enrichment_trailer   (if non-empty)
///   combined = original                               (if empty)
func p23(v: ScannerVector) -> String {
    v.enrichmentTrailer.isEmpty ? v.original : v.original + " " + v.enrichmentTrailer
}
