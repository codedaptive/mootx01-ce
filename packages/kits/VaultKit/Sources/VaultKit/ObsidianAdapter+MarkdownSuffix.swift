extension ObsidianAdapter {

    /// Whether the UTF-8 bytes of `name` end with `.md` (case-sensitive).
    ///
    /// Compared by bytes, as the Rust port does, not by `Character`: a
    /// scalar such as U+0600 forms one `Character` with the `.` after it, so
    /// `hasSuffix(".md")` refuses `"\u{600}.md"`.
    static func hasMarkdownSuffix(_ name: some StringProtocol) -> Bool {
        name.utf8.reversed().starts(with: ".md".utf8.reversed())
    }
}
