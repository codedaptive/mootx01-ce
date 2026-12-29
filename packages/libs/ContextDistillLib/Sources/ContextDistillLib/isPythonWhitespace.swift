// Python-semantics text helper over Unicode scalars (code-point index unit): the str.isspace() set.

import Foundation

// MARK: - Whitespace

/// Returns `true` if the scalar is in Python 3's `str.isspace()` set. This is
/// the set Python's `\s` and `str.strip()` follow.
///
/// Mirrors Python: `c.isspace()` for a single character.
///
/// Python's set is every character with bidi class WS, B or S, or general
/// category Zs. The code points this function accepts are:
///   U+0009–U+000D (TAB, LF, VT, FF, CR), U+001C–U+001F (file, group, record
///   and unit separators), U+0020 SPACE, U+0085 NEL,
///   U+00A0 NO-BREAK SPACE, U+1680 OGHAM SPACE MARK, U+2000–U+200A,
///   U+2028 LINE SEPARATOR, U+2029 PARAGRAPH SEPARATOR,
///   U+202F NARROW NO-BREAK SPACE, U+205F MEDIUM MATHEMATICAL SPACE,
///   U+3000 IDEOGRAPHIC SPACE
///
/// U+001C–U+001F are included on purpose: Python's `isspace()` accepts them,
/// and the Unicode White_Space property omits them, so do not substitute that
/// property for this function.
public func isPythonWhitespace(_ s: Unicode.Scalar) -> Bool {
    switch s.value {
    case 0x0009,          // U+0009 CHARACTER TABULATION (\t)
         0x000A,          // U+000A LINE FEED (\n)
         0x000B,          // U+000B LINE TABULATION (\v)
         0x000C,          // U+000C FORM FEED (\f)
         0x000D,          // U+000D CARRIAGE RETURN (\r)
         0x001C ... 0x001F, // U+001C–U+001F FILE, GROUP, RECORD, UNIT SEPARATOR
         0x0020,          // U+0020 SPACE
         0x0085,          // U+0085 NEXT LINE (NEL)
         0x00A0,          // U+00A0 NO-BREAK SPACE
         0x1680,          // U+1680 OGHAM SPACE MARK
         0x2000 ... 0x200A, // U+2000–U+200A (EN QUAD through HAIR SPACE)
         0x2028,          // U+2028 LINE SEPARATOR
         0x2029,          // U+2029 PARAGRAPH SEPARATOR
         0x202F,          // U+202F NARROW NO-BREAK SPACE
         0x205F,          // U+205F MEDIUM MATHEMATICAL SPACE
         0x3000:          // U+3000 IDEOGRAPHIC SPACE
        return true
    default:
        return false
    }
}
