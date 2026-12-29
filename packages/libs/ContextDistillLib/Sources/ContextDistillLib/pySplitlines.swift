// Python-semantics text helper over Unicode scalars (code-point index unit): str.splitlines().

import Foundation

// MARK: - Splitting and stripping

/// Python str.splitlines(keepends=False): CRLF is one break, and a final break
/// does not create a trailing empty line. U+001F is whitespace but not a break.
func pySplitlines(_ scalars: [Unicode.Scalar]) -> [[Unicode.Scalar]] {
    var lines: [[Unicode.Scalar]] = []
    var start = 0
    var i = 0
    while i < scalars.count {
        switch scalars[i].value {
        case 0x0A...0x0D, 0x1C...0x1E, 0x85, 0x2028, 0x2029:
            lines.append(Array(scalars[start..<i]))
            if scalars[i] == "\r", i + 1 < scalars.count, scalars[i + 1] == "\n" {
                i += 1
            }
            start = i + 1
        default: break
        }
        i += 1
    }
    if start < scalars.count { lines.append(Array(scalars[start...])) }
    return lines
}
