import Foundation

/// Scans identity declarations and fixture-list references by their final names.
package enum FixtureParityListScan {
    /// Returns names declared with public static let in the source texts.
    package static func declaredLets(in sources: [String]) -> Set<String> {
        Set(captures(letPattern, in: sources))
    }

    /// Returns names declared with public static func in the source texts.
    package static func declaredFuncs(in sources: [String]) -> Set<String> {
        Set(captures(#"^\s*public static func (\w+)"#, in: sources))
    }

    /// Returns sorted names declared with public static let more than once across the texts.
    ///
    /// Names are matched by their final segment only, so a second declaration of a listed
    /// name under another type would otherwise pass as listed.
    package static func duplicateLets(in sources: [String]) -> [String] {
        Dictionary(captures(letPattern, in: sources).map { ($0, 1) }, uniquingKeysWith: +)
            .filter { $0.value > 1 }.keys.sorted()
    }

    /// Returns final reference names from fixture-list entries in the test texts.
    ///
    /// An entry is `(["key", ...], MootProductIdentity.A.b` and the name is the last
    /// segment. The entry needs a literal `"` after `[` and any spaces, so escaped vector
    /// text such as `[\"one\"]` in a test's own source is not an entry.
    package static func listedNames(in testSources: [String]) -> Set<String> {
        let key = #""[^"\\]*""#
        let path = captures(
            #"\(\[\s*\#(key)(?:\s*,\s*\#(key))*\s*\],\s*MootProductIdentity((?:\.\w+)+)"#,
            in: testSources
        )
        return Set(path.compactMap { $0.split(separator: ".").last.map(String.init) })
    }

    /// Returns sorted unlisted constants and listed names with no declaration.
    package static func gaps(
        declaredLets: Set<String>, declaredFuncs: Set<String>, listed: Set<String>
    ) -> (unlisted: [String], undeclared: [String]) {
        (
            declaredLets.subtracting(listed).sorted(),
            listed.subtracting(declaredLets.union(declaredFuncs)).sorted()
        )
    }

    /// Returns Swift files recursively beneath the given directory.
    package static func swiftFiles(under directory: URL) -> [URL] {
        let files = FileManager.default.enumerator(at: directory, includingPropertiesForKeys: nil)?
            .compactMap { $0 as? URL } ?? []
        return files.filter { $0.pathExtension == "swift" }.sorted { $0.path < $1.path }
    }

    private static let letPattern = #"^\s*public static let (\w+)"#

    /// Returns the first capture group of every match in the texts, one entry per match;
    /// `^` in a pattern anchors at each line start.
    private static func captures(_ pattern: String, in texts: [String]) -> [String] {
        let regex = try! NSRegularExpression(pattern: pattern, options: .anchorsMatchLines)
        return texts.flatMap { text in
            regex.matches(in: text, range: NSRange(text.startIndex..., in: text)).compactMap {
                Range($0.range(at: 1), in: text).map { String(text[$0]) }
            }
        }
    }
}
