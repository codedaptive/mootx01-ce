// FatalLine+Forms.swift
//
// The helpers `FatalLine.redactKnownPaths` builds a path's forms with (trimming,
// ancestors, escape layers, the file-URL and quoted forms) and replaces them as UTF-8 bytes.

import Foundation

extension FatalLine {
    /// `path` with every trailing `/` and `\` removed.
    static func trimTrailingSeparators(_ path: String) -> String {
        var trimmed = Substring(path).unicodeScalars
        while let last = trimmed.last, isSeparator(last) {
            trimmed = trimmed.dropLast()
        }
        return String(trimmed)
    }

    /// Whether `scalar` is a path separator (`/` or `\`).
    static func isSeparator(_ scalar: Unicode.Scalar) -> Bool {
        scalar == "/" || scalar == "\\"
    }

    /// Whether `form` is made only of `.` and `..` components and separators
    /// (`.`, `..`, `./..`, `../.`), so it names no folder and is never a form.
    /// `...` is a name, not a dot component.
    static func isDotOnly(_ form: String) -> Bool {
        var component: [Unicode.Scalar] = []
        func componentIsDots() -> Bool {
            component.isEmpty || component == ["."] || component == [".", "."]
        }
        for scalar in form.unicodeScalars {
            if isSeparator(scalar) {
                if !componentIsDots() { return false }
                component.removeAll()
            } else {
                component.append(scalar)
            }
        }
        return componentIsDots()
    }

    /// Whether the last Unicode scalar of `text` is `:` (a drive root such as
    /// `C:`). Compared by scalar, not by `Character`, as the Rust port compares
    /// by byte.
    static func endsWithColon(_ text: String) -> Bool {
        text.unicodeScalars.last == ":"
    }

    /// `haystack` with every non-overlapping occurrence of `needle` replaced by
    /// `replacement`, scanning left to right, all as UTF-8 bytes (what the Rust
    /// port's `str::replace` does). A match of a valid UTF-8 needle in valid
    /// UTF-8 starts and ends on a scalar boundary, so the result stays valid.
    static func replaceAll(in haystack: [UInt8], of needle: [UInt8], with replacement: [UInt8]) -> [UInt8] {
        guard !needle.isEmpty, haystack.count >= needle.count else { return haystack }
        var output: [UInt8] = []
        output.reserveCapacity(haystack.count)
        var index = 0
        let lastStart = haystack.count - needle.count
        while index <= lastStart {
            if haystack[index] == needle[0],
               haystack[index..<(index + needle.count)].elementsEqual(needle) {
                output.append(contentsOf: replacement)
                index += needle.count
            } else {
                output.append(haystack[index])
                index += 1
            }
        }
        output.append(contentsOf: haystack[index...])
        return output
    }

    /// The ancestors of `path`: the prefix before each separator, in order, kept
    /// only if it contains a character that is not a separator, does not end
    /// with `:` and is not made only of `.` and `..` components. `/tmp/q/x` gives
    /// `/tmp` and `/tmp/q`; `C:\a b\c` gives `C:\a b` (the drive root `C:` is
    /// never one); `./x/y` gives `./x` (`.` is never one). Scanned by Unicode
    /// scalar, matching the Rust port's byte scan, so a combining mark after a
    /// separator still splits.
    static func ancestors(of path: String) -> [String] {
        let scalars = path.unicodeScalars
        var result: [String] = []
        for index in scalars.indices where isSeparator(scalars[index]) {
            let prefix = String(scalars[scalars.startIndex..<index])
            let hasNonSeparator = prefix.unicodeScalars.contains { !isSeparator($0) }
            if hasNonSeparator && !endsWithColon(prefix) && !isDotOnly(prefix) {
                result.append(prefix)
            }
        }
        return result
    }

    /// The last component of `form` (the text after its final separator, or all
    /// of it when it has none) inside U+201C and U+201D, as Foundation quotes a
    /// file or folder name. `nil` when that component is empty or ends with `:`.
    /// `nil` too when it is `.` or `..` (the kept ancestor `./x/..` ends in `..`),
    /// as a quoted dot names no private folder; the Rust port skips the same cases.
    static func quotedLastComponent(_ form: String) -> String? {
        let scalars = form.unicodeScalars
        let start = scalars.lastIndex(where: isSeparator).map { scalars.index(after: $0) } ?? scalars.startIndex
        let component = String(scalars[start...])
        // The component holds no separator, so isDotOnly is true exactly for "", "." and "..".
        if component.isEmpty || endsWithColon(component) || isDotOnly(component) { return nil }
        return "\u{201C}\(component)\u{201D}"
    }

    /// One escape layer: `String(reflecting:)` of the string with its outer
    /// quotes dropped, so `C:\a` becomes `C:\\a` and `"x"` becomes `\"x\"`. The
    /// quotes are found by Unicode scalar, not by `Character`: a text that starts
    /// with a combining mark would otherwise fuse it with the opening quote into
    /// one `Character`, and both quotes would stay.
    static func escapeOnce(_ text: String) -> String {
        let reflected = String(reflecting: text).unicodeScalars
        guard reflected.count >= 2, reflected.first == "\"", reflected.last == "\"" else {
            return String(reflected)
        }
        return String(reflected.dropFirst().dropLast())
    }

    /// The percent-encoded file-URL form of `path` as a Foundation error prints
    /// it: `URL(fileURLWithPath:).absoluteString` without its `file://` scheme
    /// and without a trailing `/`. `/tmp/My Folder` gives `/tmp/My%20Folder`.
    static func fileURLForm(_ path: String) -> String {
        let absolute = URL(fileURLWithPath: path).absoluteString
        let scheme = "file://"
        guard absolute.hasPrefix(scheme) else { return "" }
        return trimTrailingSeparators(String(absolute.dropFirst(scheme.count)))
    }
}
