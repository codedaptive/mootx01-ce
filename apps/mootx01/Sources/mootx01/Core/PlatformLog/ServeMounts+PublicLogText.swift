// ServeMounts+PublicLogText.swift
//
// The public text of a skip line's platform-log entry: the mount's own paths replaced, then
// the word pass (`redactPrivateMetadata`) run on the result.

#if os(macOS)
import Foundation

extension ServeMounts {
    /// The public text of a skip line's platform-log entry (S-223 Q3): first every occurrence of
    /// each of the mount's own paths is replaced by `[private-path]`, the longest path first so
    /// a database path is replaced before the directory it sits in, and then the word pass
    /// (`redactPrivateMetadata`) runs on the result. The field pass comes first because the word
    /// pass splits on whitespace: a directory with spaces in it (`/x/Client Acme Merger/lab`)
    /// would leave its slash-free fragments (`Acme`) behind. A file path under a replaced
    /// directory (`[private-path]/estate.json`) still has its `/`, so the word pass takes it
    /// whole. Each nonempty path's literal and quoted `debugDescription` forms are deduplicated
    /// and replaced longest first; a Debug field's quotes and escapes go with it (S-275).
    ///
    /// - Parameters:
    ///   - line: The skip line, as stderr prints it.
    ///   - privatePaths: The mount's own paths (`privatePaths(of:)`); empty when the mount has
    ///     no record.
    /// - Returns: The line with no path of the mount's and no path-shaped word left in it.
    static func publicLogText(_ line: String, privatePaths: [String]) -> String {
        var text = line
        var forms: Set<String> = []
        for path in privatePaths where !path.isEmpty {
            forms.insert(path)
            forms.insert(path.debugDescription)
        }
        let longestFirst = forms.sorted { lhs, rhs in
            lhs.unicodeScalars.count != rhs.unicodeScalars.count
                ? lhs.unicodeScalars.count > rhs.unicodeScalars.count
                : lhs < rhs
        }
        for path in longestFirst {
            text = text.replacingOccurrences(of: path, with: "[private-path]", options: .literal)
        }
        return redactPrivateMetadata(text)
    }
}

#endif
