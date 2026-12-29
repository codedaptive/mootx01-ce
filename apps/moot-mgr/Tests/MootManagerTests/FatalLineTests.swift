// FatalLineTests.swift
//
// Test file over 150 lines: one suite, kept whole (small-files rule 4 allows tests to 300).
//
// The fatal line moot-mgr prints when it stops on an error:
//     "moot-mgr: <context>: <detail with every known private path replaced by [private-path]>"
// `FatalLine.redactKnownPaths` replaces known strings only: for each path and each
// of its ancestors (never "", a bare separator or a drive root such as "C:"), the
// text itself, its String(reflecting:) escape applied one to three times (outer
// quotes dropped), its percent-encoded file-URL form, and its last component in
// “ ” quotes. No regex and no guessing at path shapes.
//
// Vectors T1 to T6 and T9 to T12 are the same literal texts as the Rust twins in
// rust/tests/fatal_line_tests.rs; each Swift test name is its Rust twin's name in
// camel case (R-14). Raw strings (#"..."#) keep the backslash layers of T2 and T3
// exact: the text in T2 is a path after one escape, and in T3 after two. The
// file-URL vector is Swift only, because Foundation errors (CocoaError with an
// NSURL) print a path in that form and the Rust port has no such source.
//
// The entry-point vectors, which start a real host, open a real store or spawn the
// executable (T7, T7b and T14), are in the integration target's FatalLineTests.swift.

#if canImport(Security)
import Testing
@testable import MootManager

@Suite("FatalLineTests")
struct FatalLineTests {

    // MARK: - T1 to T6 (shared with Rust)

    /// T1. A path with spaces in the detail is replaced, and the line carries the
    /// prefix and the context.
    @Test("T1: the fatal line redacts a path with spaces")
    func fatalLineT1ReplacesPathWithSpaces() {
        let line = FatalLine.line(
            context: "cannot open store",
            detail: "open failed at /tmp/My Big Folder/stats.db: denied",
            paths: ["/tmp/My Big Folder/stats.db"])
        #expect(line == "moot-mgr: cannot open store: open failed at [private-path]: denied")
    }

    /// T2. A Windows path in its once-escaped form (each backslash doubled) is replaced.
    @Test("T2: a once-escaped Windows path is redacted")
    func fatalLineT2ReplacesOneDebugEscape() {
        let paths = [#"C:\Users\Jo Smith\estates"#]
        let redacted = FatalLine.redactKnownPaths(
            #"key at "C:\\Users\\Jo Smith\\estates\\db.key""#, paths: paths)
        #expect(redacted == #"key at "[private-path]\\db.key""#)
        for segment in ["Users", "Jo", "Smith", "estates"] {
            #expect(!redacted.contains(segment), "segment \(segment) survived: \(redacted)")
        }
    }

    /// T3. The same path after two escape layers is replaced.
    @Test("T3: a twice-escaped Windows path is redacted")
    func fatalLineT3ReplacesTwoDebugEscapes() {
        let paths = [#"C:\Users\Jo Smith\estates"#]
        let redacted = FatalLine.redactKnownPaths(
            #"reason: "C:\\\\Users\\\\Jo Smith\\\\estates""#, paths: paths)
        #expect(redacted == #"reason: "[private-path]""#)
    }

    /// T4. Where one path is a prefix of another, the longer is replaced first, so
    /// no tail of the longer path is left behind.
    @Test("T4: the longer of two nested paths is replaced first")
    func fatalLineT4LongestPathFirst() {
        let redacted = FatalLine.redactKnownPaths(
            "/h/Jo Smith/estates/db.key and /h/Jo Smith/x",
            paths: ["/h/Jo Smith", "/h/Jo Smith/estates"])
        #expect(redacted == "[private-path]/db.key and [private-path]/x")
    }

    /// T5. An empty path is skipped, a trailing separator is trimmed, and a text
    /// with no known path is returned unchanged.
    @Test("T5: empty path skipped, trailing slash trimmed, plain text unchanged")
    func fatalLineT5SkipsEmptyAndTrimsTrailingSeparator() {
        let paths = ["", "/a/b c/"]
        #expect(FatalLine.redactKnownPaths("at /a/b c/x", paths: paths) == "at [private-path]/x")
        #expect(FatalLine.redactKnownPaths("no path here", paths: paths) == "no path here")
    }

    /// T6. The manager's errors describe themselves in words, not as a case dump.
    @Test("T6: ManagerError descriptions")
    func fatalLineT6ManagerErrorDisplay() {
        #expect(String(describing: ManagerError.notStarted) == "manager not started")
        #expect(String(describing: ManagerError.invalidRetention) == "invalid retention window")
    }

    // MARK: - T9 and T10 (Amendment A1, shared with Rust)

    /// T9. Foundation's own wording: it names the blocking ancestor in NSFilePath
    /// and quotes single folder names. The ancestor, and the quoted last component
    /// of the path's ancestors, are replaced; the quotes go with them.
    @Test("T9: a Foundation-quoted ancestor and folder name are redacted")
    func fatalLineT9FoundationQuotedAncestor() {
        let redacted = FatalLine.redactKnownPaths(
            "The file \u{201C}Quill Harbor Vault\u{201D} couldn\u{2019}t be saved in the folder \u{201C}q\u{201D}. NSFilePath=/tmp/q/Quill Harbor Vault",
            paths: ["/tmp/q/Quill Harbor Vault/stats.db"])
        #expect(redacted
            == "The file [private-path] couldn\u{2019}t be saved in the folder [private-path]. NSFilePath=[private-path]")
    }

    /// T10. A drive root and bare separators are never forms, so text that shares
    /// only those with a known path is left alone.
    @Test("T10: a drive root and bare separators are never redacted")
    func fatalLineT10DriveRootAndSeparatorsNeverForms() {
        let text = #"C:\x and \\srv"#
        #expect(FatalLine.redactKnownPaths(text, paths: [#"C:\a b\c"#]) == text)
    }

    // MARK: - T11 and T12 (Amendment A2, shared with Rust)

    /// T11. Two spellings of one path that Swift's `String ==` calls equal (NFC
    /// "é" and NFD "e" + U+0301) are both redacted, whichever is given first.
    @Test("T11: NFC and NFD spellings of a path are both redacted")
    func fatalLineT11NfcNfdSpellingsBothRedacted() {
        let nfc = "/u/Caf\u{00E9} Quill Vault"
        let nfd = "/u/Cafe\u{0301} Quill Vault"
        // The vector only proves something if the two spellings differ as bytes.
        #expect(!nfc.utf8.elementsEqual(nfd.utf8))
        for paths in [[nfc, nfd], [nfd, nfc]] {
            #expect(FatalLine.redactKnownPaths("\(nfd)/x", paths: paths) == "[private-path]/x",
                    "NFD text, paths \(paths.map { Array($0.unicodeScalars) })")
            #expect(FatalLine.redactKnownPaths("\(nfc)/x", paths: paths) == "[private-path]/x",
                    "NFC text, paths \(paths.map { Array($0.unicodeScalars) })")
        }
    }

    /// T12. `.` and `..` name no folder, so neither (nor any form made only of
    /// them) is a form: text with dots, and a quoted “..” or “.” (the kept ancestor
    /// `./x/..` ends in `..`), is left alone, and the full relative path is still
    /// redacted.
    @Test("T12: dot components are never forms")
    func fatalLineT12DotComponentsNeverForms() {
        let paths = ["./x/../Secret Rel Words/stats.sqlite"]
        #expect(FatalLine.redactKnownPaths("a. b.. c", paths: paths) == "a. b.. c")
        #expect(FatalLine.redactKnownPaths("folder \u{201C}..\u{201D} and \u{201C}.\u{201D} here", paths: paths)
                == "folder \u{201C}..\u{201D} and \u{201C}.\u{201D} here")
        #expect(FatalLine.redactKnownPaths("./x/../Secret Rel Words/stats.sqlite failed", paths: paths)
                == "[private-path] failed")
    }

    // MARK: - Swift only

    /// The percent-encoded file-URL form of a path, as a Foundation error prints it,
    /// is replaced too.
    @Test("file URL: a percent-encoded file URL path is redacted")
    func fatalLineFileUrlPercentEncodedPathRedacted() {
        let redacted = FatalLine.redactKnownPaths(
            "file:///tmp/My%20Big%20Folder/x", paths: ["/tmp/My Big Folder"])
        #expect(redacted == "file://[private-path]/x")
    }
}
#endif
