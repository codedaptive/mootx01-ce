// Hand-written scanner for EMBEDDED_USER_FACT_RE; no regex engine.

import Foundation

// MARK: - EMBEDDED_USER_FACT_RE  (re.IGNORECASE)
// Pattern: (?:^|\n).*?(?P<fact>\d{4}-\d{2}-\d{2}T\d{2}:\d{2}[^\n]*?\s[—-]\s*user:\s*[^\n]+)
//
// No DOTALL: .* does not match \n.  The .*? before the fact group is lazy.
// Each line starting from position 0 or after a \n is a candidate.
// Group 0 ("fact") = the timestamp+user portion.
// The full match includes the \n (or starts at 0) and the text before fact.
//
// Algorithm: for each line start (position 0 or position after \n), scan the
// line for the first occurrence of a timestamp, then look for \s[—-]\s*user:
// after the timestamp on the same line.

/// finditer for EMBEDDED_USER_FACT_RE.
public func embeddedUserFactREFinditer(_ scalars: [Unicode.Scalar]) -> [MatchResult] {
    var results: [MatchResult] = []
    let n = scalars.count

    // Helper: find end of line (exclusive; position of next \n or end of string).
    func lineEnd(_ from: Int) -> Int {
        var k = from
        while k < n && scalars[k].value != 0x0A { k += 1 }
        return k
    }

    // Collect line-start positions including position 0.
    // matchStart: index of the anchor char (\n) or 0 for the first line.
    // lineStart: index of the first char of the line content.
    var lineStarts: [(matchStart: Int, lineStart: Int)] = [(0, 0)]
    for idx in 0 ..< n {
        if scalars[idx].value == 0x0A && idx + 1 <= n {
            lineStarts.append((matchStart: idx, lineStart: idx + 1))
        }
    }

    for (ms, ls) in lineStarts {
        let le = lineEnd(ls)
        guard le > ls else { continue }  // empty line after \n
        let line = Array(scalars[ls ..< le])
        let lineN = line.count

        // Scan the line for a timestamp: \d{4}-\d{2}-\d{2}T\d{2}:\d{2}
        var tsStart = 0
        while tsStart < lineN {
            guard let tsEnd = matchTimestampPrefix(line, at: tsStart) else {
                tsStart += 1; continue
            }
            // After timestamp: [^\n]*?\s[—-]\s*user:\s*[^\n]+
            var k = tsEnd
            var factEnd: Int? = nil
            while k < lineN {
                if isPythonWhitespace(line[k]) && k + 1 < lineN {
                    let nextV = line[k + 1].value
                    if nextV == 0x2014 || nextV == 0x2D {
                        // Found potential separator. Check \s*user:\s*[^\n]+.
                        var m = k + 2
                        while m < lineN && isPythonWhitespace(line[m]) { m += 1 }
                        if matchWordCI(line, at: &m, "user:") {
                            while m < lineN && isPythonWhitespace(line[m]) { m += 1 }
                            // [^\n]+ — must have at least one non-newline char.
                            if m < lineN {
                                // The fact continues to end of line.
                                factEnd = lineN
                                break
                            }
                        }
                    }
                }
                k += 1
            }
            guard let fe = factEnd else { tsStart += 1; continue }
            // Fact group spans tsStart .. fe (in line-relative coords).
            let factAbsStart = ls + tsStart
            let factAbsEnd = ls + fe
            let factText = Array(scalars[factAbsStart ..< factAbsEnd]).asString()
            // Full match spans ms .. factAbsEnd.
            results.append(MatchResult(
                start: ms,
                end: factAbsEnd,
                groups: [factText]
            ))
            // Advance to next line (don't re-match on same line after finding a fact).
            break
        }
    }
    return results
}

/// Attempts to match `\d{4}-\d{2}-\d{2}T\d{2}:\d{2}` at position `i` in `line`.
/// Returns end position or nil.
private func matchTimestampPrefix(_ line: [Unicode.Scalar], at i: Int) -> Int? {
    let n = line.count
    guard i + 13 <= n else { return nil }
    for k in 0 ..< 4 { guard pyIsDigit(line[i + k]) else { return nil } }
    guard line[i + 4].value == 0x2D else { return nil }
    guard pyIsDigit(line[i + 5]) && pyIsDigit(line[i + 6]) else { return nil }
    guard line[i + 7].value == 0x2D else { return nil }
    guard pyIsDigit(line[i + 8]) && pyIsDigit(line[i + 9]) else { return nil }
    guard line[i + 10].value == 0x54 /* T */ else { return nil }
    guard pyIsDigit(line[i + 11]) && pyIsDigit(line[i + 12]) else { return nil }
    guard i + 14 <= n && line[i + 13].value == 0x3A else { return nil }
    guard i + 16 <= n && pyIsDigit(line[i + 14]) && pyIsDigit(line[i + 15])
    else { return nil }
    return i + 16
}
