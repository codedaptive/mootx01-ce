// Hand-written scanner for DIAGRAM_RE; no regex engine.

import Foundation

// MARK: - DIAGRAM_RE
// Pattern: [─-╿]|(?:--?>|==>|<--?)
// No anchors, no groups.  Finds box-drawing chars and ASCII arrow sequences.

/// finditer for DIAGRAM_RE.
public func diagramREFinditer(_ scalars: [Unicode.Scalar]) -> [MatchResult] {
    var results: [MatchResult] = []
    let n = scalars.count
    var i = 0
    while i < n {
        let v = scalars[i].value
        // Box-drawing characters U+2500–U+257F.
        if v >= 0x2500 && v <= 0x257F {
            results.append(MatchResult(start: i, end: i + 1, groups: []))
            i += 1; continue
        }
        // --> or ->
        if v == 0x2D {
            if i + 2 < n && scalars[i + 1].value == 0x2D && scalars[i + 2].value == 0x3E {
                results.append(MatchResult(start: i, end: i + 3, groups: []))
                i += 3; continue
            }
            if i + 1 < n && scalars[i + 1].value == 0x3E {
                results.append(MatchResult(start: i, end: i + 2, groups: []))
                i += 2; continue
            }
        }
        if v == 0x3D && i + 2 < n && scalars[i + 1].value == 0x3D && scalars[i + 2].value == 0x3E {
            results.append(MatchResult(start: i, end: i + 3, groups: []))
            i += 3; continue
        }
        // <-- or <-
        if v == 0x3C {
            if i + 2 < n && scalars[i + 1].value == 0x2D && scalars[i + 2].value == 0x2D {
                results.append(MatchResult(start: i, end: i + 3, groups: []))
                i += 3; continue
            }
            if i + 1 < n && scalars[i + 1].value == 0x2D {
                results.append(MatchResult(start: i, end: i + 2, groups: []))
                i += 2; continue
            }
        }
        i += 1
    }
    return results
}
