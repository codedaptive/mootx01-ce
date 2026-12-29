// FatalLine.swift
//
// The one line moot-mgr prints to stderr when it stops on an error:
//     "moot-mgr: <context>: <detail with every known private path replaced by [private-path]>"
// The detail is the error's `String(describing:)` form. Errors from lower kits
// name the paths they failed on, and an operator pastes these lines into bug
// reports, so every path the process knows about (its `privatePaths`) is replaced
// before the line is printed.
//
// Redaction replaces known strings only. No regex and no guessing at path shapes:
// a path the process was never told about, and that is not an ancestor of one it
// was told about, is not redacted. The forms are built from each known path and
// each of its ancestors, because Foundation names the ancestor that blocked an
// operation ("couldn't be saved in the folder “q”", NSFilePath=<ancestor>) and
// quotes single folder names. An unrelated string that shares an ancestor prefix
// may be over-redacted; that is the safe direction.
//
// Forms are kept, ordered and matched as UTF-8 bytes, never as `String` values:
// Swift's `String ==`, `<` and `Set<String>` treat canonically equivalent
// spellings (NFC "é" and NFD "e" + U+0301) as one, which would drop the second
// spelling of a path and leave it unredacted. A form made only of "." and ".."
// components and separators is never a form, and neither is a quoted last
// component that is "." or "..", so text that merely contains dots is left alone.
//
// The Rust twin is `fatal_line.rs`. Both ports build the same forms from a path
// (the text, its escape layers and its quoted last component, for the path and
// each ancestor) and replace them in the same order. One form is Swift only: the
// percent-encoded file-URL form, because Foundation errors (a `CocoaError`
// carrying an `NSURL`) print a path that way and the Rust port has no such error
// source. Each port's escape layer is its own language's (`String(reflecting:)`
// here, `{:?}` in Rust), so escaped forms agree where the two escapes agree.

import Foundation

/// Builds moot-mgr's fatal stderr line and redacts known private paths from it.
public enum FatalLine {

    /// The text that replaces every occurrence of a known private path.
    public static let redactedPath = "[private-path]"

    /// How many escape layers are covered. An error description that embeds
    /// another error's `String(reflecting:)` form doubles each backslash and
    /// quote once per layer (PersistenceKit's `StorageError` does this to its
    /// payloads), so a path can appear escaped once, twice or three times.
    static let escapeLayers = 3

    /// Replaces every occurrence of each known path, and of its ancestors, in
    /// `text` with `redactedPath`.
    ///
    /// For each path: trailing `/` and `\` are trimmed and an empty result is
    /// skipped. Then, for the path and for each of its ancestors (the prefix
    /// before each `/` or `\`, kept only if it has a character that is not a
    /// separator and does not end with `:`, so `""`, `/`, `\` and a drive root
    /// such as `C:` are never forms), the forms replaced are:
    /// - the text itself;
    /// - its `String(reflecting:)` escape (outer quotes dropped) applied one to
    ///   three times, as error descriptions nest other errors' reflections;
    /// - its percent-encoded file-URL form, which Foundation errors (a
    ///   `CocoaError` carrying an `NSURL`) print;
    /// - its last component (the text after the final separator, skipped when
    ///   empty, ending with `:`, or `.` or `..`) inside “ and ”, as Foundation quotes a file or
    ///   folder name ("couldn't be saved in the folder “q”"). The quotes are part
    ///   of the form, so the replacement drops them.
    ///
    /// A path or ancestor made only of `.` and `..` components and separators
    /// (`.`, `..`, `./..`) is never a form. Ancestors are covered because
    /// Foundation names the ancestor that blocked the operation, not the path
    /// asked for. All forms of all paths are deduplicated, ordered and replaced
    /// as UTF-8 bytes, longest first (ties in byte order), so a path nested
    /// inside another never leaves the longer one's tail, and two canonically
    /// equivalent spellings of one path are both replaced.
    ///
    /// - Parameters:
    ///   - text:  The text to redact, usually an error's description.
    ///   - paths: The known private paths.
    /// - Returns: `text` with every form of every path and ancestor replaced.
    public static func redactKnownPaths(_ text: String, paths: [String]) -> String {
        // Keyed by UTF-8 bytes, so two spellings Swift calls equal both survive.
        var variants = Set<[UInt8]>()
        func add(_ form: String) { variants.insert(Array(form.utf8)) }
        for raw in paths {
            let path = trimTrailingSeparators(raw)
            if path.isEmpty || isDotOnly(path) { continue }
            for form in [path] + ancestors(of: path) {
                add(form)
                var escaped = form
                for _ in 0..<escapeLayers {
                    escaped = escapeOnce(escaped)
                    add(escaped)
                }
                let urlForm = fileURLForm(form)
                if !urlForm.isEmpty { add(urlForm) }
                if let quoted = quotedLastComponent(form) { add(quoted) }
            }
        }
        // Longest first so a prefix path never splits a longer one; ties in byte
        // order so the result does not depend on Set iteration order.
        let ordered = variants.sorted { a, b in
            if a.count != b.count { return a.count > b.count }
            return a.lexicographicallyPrecedes(b)
        }
        var result = Array(text.utf8)
        let replacement = Array(redactedPath.utf8)
        for variant in ordered {
            result = replaceAll(in: result, of: variant, with: replacement)
        }
        return String(decoding: result, as: UTF8.self)
    }

    /// The fatal line for `context` and `detail`, with known paths redacted from
    /// the detail: `"moot-mgr: <context>: <redacted detail>"`.
    ///
    /// - Parameters:
    ///   - context: What was being done: `cannot open store`, `command failed`
    ///     or `cannot start resident host`.
    ///   - detail:  The error's `String(describing:)` form.
    ///   - paths:   The known private paths (a config's `privatePaths`).
    /// - Returns: The line to print, without a trailing newline.
    public static func line(context: String, detail: String, paths: [String]) -> String {
        "moot-mgr: \(context): \(redactKnownPaths(detail, paths: paths))"
    }
}
