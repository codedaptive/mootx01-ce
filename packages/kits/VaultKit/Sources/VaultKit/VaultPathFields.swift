/// The `/`-separated fields of `path`, empty fields kept: `"a//b"` gives
/// `["a", "", "b"]` and `"a/"` gives `["a", ""]`.
///
/// The split is per Unicode scalar, not per `Character`. A `/` followed by a
/// combining mark (U+0301) is one `Character`, so a `Character` split misses
/// it, yet the filesystem and the Rust port both treat it as a separator.
func vaultPathFields(_ path: String) -> [String] {
    path.unicodeScalars
        .split(separator: "/", omittingEmptySubsequences: false)
        .map { String(String.UnicodeScalarView($0)) }
}
