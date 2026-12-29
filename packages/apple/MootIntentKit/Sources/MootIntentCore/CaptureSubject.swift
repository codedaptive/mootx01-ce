import Foundation

// MARK: - CaptureSubject  (derived-subject fallback for capture surfaces)
//
// `moot_file_memory` requires a `subject`: one sentence, at most 120
// characters, stating what the memory asserts. It is the field the dense
// recall row renders, so the tool refuses a capture that omits it rather
// than defaulting to a content prefix.
//
// Capture surfaces fall into two kinds:
//
//   Surfaces with real material (a subject a person typed, a @Guide'd field
//   an on-device model wrote, a shared web page's title) pass their subject
//   through verbatim and never reach this type.
//
//   Surfaces with only an opaque body (a Share-Sheet selection is text and a
//   room name) derive one here.
//
// The derivation is deliberately second-best. A leading sentence states what
// the content OPENS WITH, not what it CLAIMS, and no string work closes that
// gap. Improving a call site means giving it real material, not changing this
// file.
//
// Register authority: LocusKit's `SubjectRegister` owns the register contract
// (length, single line, trimmed, no narrative-frame prefix), and the tool
// boundary (`ToolDispatch.runFileMemory`) enforces non-empty-after-trim and the
// length cap. This file reaches the substrate only through the ARIA tool
// surface, so two of those rules are restated here instead of imported: the
// length cap (`maxLength`) and the single-line rule (`normalize`).

public enum CaptureSubject {

    /// Subject length cap, mirrored from LocusKit `DrawerStore.subjectLengthContract`
    /// (120). Mirrored rather than imported so this file depends only on the ARIA
    /// tool surface; if the store contract changes, this constant must follow.
    public static let maxLength = 120

    private static let sentenceTerminators: Set<Character> = [".", "!", "?"]

    /// A candidate sentence shorter than this is more likely an abbreviation or
    /// list marker ("e.g.", "Mr.", "1.") than a sentence end, so scanning
    /// continues past it. A length floor is enough here; a full abbreviation
    /// lexicon is not worth its weight, and the worst case is a subject that
    /// runs to the next terminator.
    private static let minimumSentenceLength = 12

    /// Derive a register-conformant subject from an opaque body: leading
    /// sentence, flattened to one line, trimmed, truncated on a word boundary
    /// at `maxLength`.
    ///
    /// Returns the empty string only when `body` has no non-whitespace
    /// characters. No placeholder is substituted: an empty body has nothing to
    /// assert, and an invented subject would file an empty drawer that looks
    /// summarised, which is worse than the substrate's refusal.
    public static func derive(fromBody body: String) -> String {
        let flat = normalize(body)
        guard !flat.isEmpty else { return "" }
        return truncateOnWordBoundary(leadingSentence(of: flat))
    }

    /// Brings a supplied subject into mechanical conformance: every whitespace
    /// run (newlines and tabs included) collapses to one space and ends are
    /// trimmed. Length is deliberately not touched.
    ///
    /// Not cosmetic. The dense row is one line by contract, but the tool
    /// boundary checks only non-empty-after-trim and the length cap, so an
    /// interior newline would pass dispatch and split one row into two at the
    /// reply surface. That is a corrupt row, and the shape a line-oriented
    /// consumer can be fed a forged record through. Every caller-supplied
    /// subject passes through here before it reaches the tool.
    ///
    /// Over-length subjects pass through unchanged so the substrate refuses
    /// them. A human author or model can be told to compress and fix the
    /// wording; silently cutting an author's sentence would file a subject they
    /// never wrote. Derived subjects truncate instead, because there is no
    /// author to tell.
    public static func normalize(_ subject: String) -> String {
        subject.split(whereSeparator: { $0.isWhitespace })
            .joined(separator: " ")
    }

    /// The single seam every capture surface resolves its subject through: the
    /// supplied subject when it normalizes to something, otherwise a subject
    /// derived from the body.
    ///
    /// A supplied subject that normalizes to empty (absent, empty, or only
    /// whitespace) counts as absent, since the tool would refuse it and a body
    /// is better material than a rejection. Kept here, not repeated at each call
    /// site, so the precedence rule has one definition.
    public static func resolve(supplied: String?, body: String) -> String {
        let normalized = normalize(supplied ?? "")
        return normalized.isEmpty ? derive(fromBody: body) : normalized
    }

    // MARK: - Steps

    /// The leading sentence of already-flattened text, including its
    /// terminator. A terminator counts as a sentence end only when it is
    /// followed by a space or the end of the text — "3.5x" and "example.com"
    /// must not split — and only once the candidate has reached
    /// `minimumSentenceLength`. Text with no qualifying terminator yields
    /// itself; truncation then does the bounding.
    private static func leadingSentence(of flat: String) -> String {
        var index = flat.startIndex
        var length = 0
        while index < flat.endIndex {
            length += 1
            if sentenceTerminators.contains(flat[index]), length >= minimumSentenceLength {
                let next = flat.index(after: index)
                if next == flat.endIndex || flat[next] == " " {
                    return String(flat[..<next])
                }
            }
            index = flat.index(after: index)
        }
        return flat
    }

    /// Truncate to at most `maxLength` characters, cutting at the last word
    /// boundary that fits so the subject ends on a whole word.
    ///
    /// No ellipsis is appended: a subject is an assertion, and a trailing "…"
    /// both spends scarce characters and signals "preview" to the reader it
    /// is written for. A single word longer than the cap is hard-cut, since
    /// there is no boundary to prefer.
    private static func truncateOnWordBoundary(_ sentence: String) -> String {
        guard sentence.count > maxLength else { return sentence }
        let cap = sentence.index(sentence.startIndex, offsetBy: maxLength)
        let head = sentence[..<cap]
        if let lastSpace = head.lastIndex(of: " ") {
            let wholeWords = String(head[..<lastSpace])
            if !wholeWords.isEmpty { return wholeWords }
        }
        return String(head)
    }
}
