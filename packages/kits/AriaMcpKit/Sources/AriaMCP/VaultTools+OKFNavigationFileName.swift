// VaultTools+OKFNavigationFileName.swift
//
// The name test the vault walks use to skip OKF navigation files.

extension VaultTools {

    /// True when `name`, with every trailing ".md" stripped, is "index" or
    /// "log": the OKF navigation files `fromIR` emits and that `toIR` and
    /// VaultKit's ObsidianAdapter walk skip, so they are never counted as notes.
    ///
    /// The suffix is matched on UTF-8 bytes, as VaultKit's `hasMarkdownSuffix`
    /// and the Rust port's `trim_end_matches(".md")` do. A Character match would
    /// miss "\u{600}.md", where U+0600 forms one Character with the ".". No such
    /// name has the stem "index" or "log", so the answer would not differ.
    static func isOKFNavigationFileName(_ name: String) -> Bool {
        var stem = Substring(name)
        while stem.utf8.reversed().starts(with: ".md".utf8.reversed()) {
            stem = Substring(stem.utf8.dropLast(3))
        }
        return stem == "index" || stem == "log"
    }
}
