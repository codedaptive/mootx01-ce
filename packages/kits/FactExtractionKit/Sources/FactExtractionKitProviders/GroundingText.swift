/// A span prepared for the P5 grounding rule (the model lab's reference implementation in
/// `shared/labels/labelpipe/p5_ground.py` `value_in_quote`, with the span as the quote):
/// whitespace runs collapse to one space, leading and trailing whitespace go,
/// and every scalar takes its full lower-case mapping (`String.lowercased()` of
/// that scalar alone, so no rule depends on its neighbours). A value grounds
/// when its prepared form occurs here as whole words: the scalar before the
/// match and the scalar after it are not word characters, and neither is a
/// glue scalar (`isGlue`), and the value does not start or end with one. The Rust twin is `GroundingText` in
/// `selected_tiny_fact_extractor.rs`.
struct GroundingText {
    /// The prepared span, and for each of its scalars the source scalar it came from.
    private let scalars:[Unicode.Scalar], origin:[Int]
    private let source:[Unicode.Scalar]
    init(_ text:String) {
        source=Array(text.unicodeScalars)
        (scalars,origin)=Self.prepare(source)
    }
    /// Whitespace is the Unicode White_Space property, the same set as Rust's `char::is_whitespace`.
    private static func prepare(_ input:[Unicode.Scalar]) -> ([Unicode.Scalar],[Int]) {
        var out:[Unicode.Scalar]=[],origin:[Int]=[],pending:Int?
        for (index,scalar) in input.enumerated() {
            if scalar.properties.isWhitespace { if !out.isEmpty { pending=pending ?? index }; continue }
            if let space=pending { out.append(" "); origin.append(space); pending=nil }
            for lower in String(scalar).lowercased().unicodeScalars { out.append(lower); origin.append(index) }
        }
        return (out,origin)
    }
    /// A word character is Unicode alphabetic, Unicode numeric, or `_`
    /// (Rust `char::is_alphanumeric() || c == '_'`).
    static func isWord(_ scalar:Unicode.Scalar) -> Bool {
        scalar.properties.isAlphabetic || scalar.properties.numericType != nil || scalar == "_"
    }
    /// A control: general category Cc that is not White_Space (Rust
    /// `char::is_control() && !char::is_whitespace()`), or a bidi control
    /// (ALM U+061C, LRM/RLM U+200E-U+200F, the embeddings and overrides
    /// U+202A-U+202E, the isolates U+2066-U+2069). No product stores one in a
    /// fact's evidence: a terminal escape or a bidi override in a quote shows
    /// the reader text other than what was matched. The P5 rule has no such
    /// check; this is product hardening.
    static func isControl(_ scalar:Unicode.Scalar) -> Bool {
        if scalar.properties.generalCategory == .control { return !scalar.properties.isWhitespace }
        switch scalar.value {
        case 0x061C, 0x200E, 0x200F, 0x202A...0x202E, 0x2066...0x2069: return true
        default: return false
        }
    }
    /// A scalar that joins its neighbours rather than separating them: a
    /// control (`isControl`), or ZWNJ U+200C / ZWJ U+200D. A match edge beside
    /// one is not a word boundary, so "gathering" does not ground in
    /// "👧\u{200D}gathering". A joiner inside an emoji away from the match is
    /// not an edge and changes nothing.
    static func isGlue(_ scalar:Unicode.Scalar) -> Bool {
        isControl(scalar) || scalar.value == 0x200C || scalar.value == 0x200D
    }
    /// The source scalar range of the first whole-word occurrence of `value`,
    /// or nil when there is none or `value` is blank.
    func wholeWordRange(of value:String) -> Range<Int>? {
        let needle=Self.prepare(Array(value.unicodeScalars)).0
        // A value that itself starts or ends with glue is not a whole-word match either.
        guard !needle.isEmpty,needle.count<=scalars.count,!Self.isGlue(needle[0]),!Self.isGlue(needle[needle.count-1]) else { return nil }
        for start in 0...(scalars.count-needle.count) where scalars[start..<(start+needle.count)].elementsEqual(needle) {
            let end=start+needle.count
            if start>0, Self.isWord(scalars[start-1]) || Self.isGlue(scalars[start-1]) { continue }
            if end<scalars.count, Self.isWord(scalars[end]) || Self.isGlue(scalars[end]) { continue }
            return origin[start]..<(origin[end-1]+1)
        }
        return nil
    }
    /// The smallest exact source interval covering the whole-word occurrence of
    /// every value, or nil when one does not occur or the interval is wider than
    /// 600 scalars. Evidence is never clipped to fit storage.
    func evidence(values:[String]) -> String? {
        var low=Int.max,high=0
        for value in values {
            guard let range=wholeWordRange(of:value) else { return nil }
            low=min(low,range.lowerBound); high=max(high,range.upperBound)
        }
        guard low<Int.max,high-low<=600 else { return nil }
        return String(String.UnicodeScalarView(source[low..<high]))
    }
}
