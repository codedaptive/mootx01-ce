// MARK: - Text on UTF-8 bytes

/// Every text operation the memory tool performs works on Unicode scalars,
/// compared byte for byte in UTF-8, never on Swift `Character`s: no
/// normalization and no canonical equivalence, so `"e"` is found in
/// `"cafe\u{301}"` and `"\u{E9}"` is not found in `"e\u{301}"`.
/// Lines are split on U+000A exactly: a `"\r"` stays on its line, and the empty
/// string after a trailing `"\n"` is a line. UTF-8 is self-synchronizing, so a
/// byte match of whole encoded strings is a scalar match, and slicing at an
/// ASCII byte or at a match boundary always yields valid UTF-8.
enum MemoryToolText {
    /// `text` split on U+000A, keeping empty lines.
    static func lines(_ text: String) -> [String] {
        split(Array(text.utf8), on: 0x0A, omittingEmpty: false)
    }

    /// The non-empty segments of `path` split on `/`.
    static func pathSegments(_ path: String) -> [String] {
        split(Array(path.utf8), on: 0x2F, omittingEmpty: true)
    }

    /// True when `needle`'s bytes occur in `haystack`'s. An empty needle occurs.
    static func contains(_ haystack: String, _ needle: String) -> Bool {
        needle.isEmpty || firstMatch(Array(haystack.utf8), Array(needle.utf8), from: 0) != nil
    }

    /// The number of non-overlapping occurrences of `needle`, scanned left to
    /// right. An empty needle occurs at every scalar boundary, so it counts the
    /// scalars plus one, as Rust `str::matches("")` does.
    static func occurrences(of needle: String, in haystack: String) -> Int {
        if needle.isEmpty { return haystack.unicodeScalars.count + 1 }
        return matchStarts(Array(haystack.utf8), Array(needle.utf8)).count
    }

    /// `haystack` with every non-overlapping occurrence of a non-empty `needle`,
    /// scanned left to right, replaced by `replacement`.
    static func replacingOccurrences(of needle: String, with replacement: String, in haystack: String) -> String {
        let bytes = Array(haystack.utf8)
        let pattern = Array(needle.utf8)
        guard !pattern.isEmpty else { return haystack }
        var out: [UInt8] = []
        out.reserveCapacity(bytes.count)
        var cursor = 0
        for start in matchStarts(bytes, pattern) {
            out.append(contentsOf: bytes[cursor..<start])
            out.append(contentsOf: replacement.utf8)
            cursor = start + pattern.count
        }
        out.append(contentsOf: bytes[cursor...])
        return String(decoding: out, as: UTF8.self)
    }

    /// True when `text`'s bytes begin with `prefix`'s.
    static func hasPrefix(_ text: String, _ prefix: String) -> Bool {
        text.utf8.starts(with: prefix.utf8)
    }

    /// True when `text`'s bytes end with `suffix`'s.
    static func hasSuffix(_ text: String, _ suffix: String) -> Bool {
        text.utf8.reversed().starts(with: suffix.utf8.reversed())
    }

    /// True when `lhs` and `rhs` have the same bytes.
    static func same(_ lhs: String, _ rhs: String) -> Bool {
        lhs.utf8.elementsEqual(rhs.utf8)
    }

    /// `text` without its first `count` bytes; `count` must fall on a scalar boundary.
    static func droppingPrefixBytes(_ text: String, _ count: Int) -> String {
        String(decoding: text.utf8.dropFirst(count), as: UTF8.self)
    }

    /// `text` without exactly one trailing U+000A, when it ends with one.
    static func droppingOneTrailingLineFeed(_ text: String) -> String {
        guard text.utf8.last == 0x0A else { return text }
        return String(decoding: text.utf8.dropLast(), as: UTF8.self)
    }

    private static func split(_ bytes: [UInt8], on separator: UInt8, omittingEmpty: Bool) -> [String] {
        bytes.split(separator: separator, omittingEmptySubsequences: omittingEmpty)
            .map { String(decoding: $0, as: UTF8.self) }
    }

    private static func matchStarts(_ bytes: [UInt8], _ pattern: [UInt8]) -> [Int] {
        var starts: [Int] = []
        var from = 0
        while let start = firstMatch(bytes, pattern, from: from) {
            starts.append(start)
            from = start + pattern.count
        }
        return starts
    }

    private static func firstMatch(_ bytes: [UInt8], _ pattern: [UInt8], from: Int) -> Int? {
        guard !pattern.isEmpty, bytes.count - from >= pattern.count else { return nil }
        let first = pattern[0]
        var i = from
        let last = bytes.count - pattern.count
        while i <= last {
            if bytes[i] == first && bytes[i..<(i + pattern.count)].elementsEqual(pattern) { return i }
            i += 1
        }
        return nil
    }
}
