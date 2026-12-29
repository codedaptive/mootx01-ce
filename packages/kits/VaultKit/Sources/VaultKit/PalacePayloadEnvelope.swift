import Foundation

// PalacePayloadEnvelope.swift — the lossless encoding scheme for NoteIR
// fields MemPalace's `add_drawer` cannot carry natively.
//
// ## Why an envelope exists
//
// MemPalace's `mempalace_add_drawer` accepts exactly: `wing`, `room`,
// `content`, and the optional metadata `source_file` + `added_by`. A
// `NoteIR` carries far more than that — frontmatter, wikilinks, an origin
// date, an attachment ref, a substrate lineage UUID, KG facts, tags, a
// scope namespace, a kind discriminator, the full path hierarchy, and the
// stable source key. The pump's mandate is ZERO LOSS: whatever the target
// cannot accept as a native argument is ENCODED into the payload so a
// re-import recovers it.
//
// The mappable fields (`wing`/`room` derived from `pathComponents`, the
// note body as `content`, the stable key as `source_file`) ride the native
// args; PalacePumpMapping handles those. THIS codec owns the rest: the
// fields the native arg surface cannot express are serialized into a single
// fenced block appended to the drawer content.
//
// ## The encoding (versioned, self-describing, recoverable)
//
// The drawer's stored `content` is:
//
//     <verbatim note body>
//     \n
//     <!-- MOOT-ENVELOPE v1
//     { ...canonical JSON of the unmappable fields... }
//     MOOT-ENVELOPE -->
//
// - The body above the marker is the note's verbatim `flattenedBody`, so a
//   MemPalace `search` (which embeds the whole content) still indexes the
//   real prose, and a human reading the drawer sees their note first.
// - The marker is an HTML comment so it renders invisibly in any Markdown
//   viewer (MemPalace stores Markdown-ish prose) yet survives verbatim
//   storage byte-for-byte — MemPalace stores content unmodified (verified:
//   get_drawer returns `content` exactly as written).
// - The JSON is canonical (sorted keys, no slash escaping) so the Swift and
//   Rust ports emit byte-identical envelopes for the same `NoteIR` — the
//   cross-language conformance anchor for this codec.
// - `v1` is a format version: a future field addition bumps it, and decode
//   refuses a version it does not understand rather than silently dropping.
//
// ## What rides the envelope (the unmappable set)
//
// Enumerated against the `add_drawer` native arg surface. Every `NoteIR`
// field that is NOT (`body` → content, `pathComponents` → wing/room,
// `stableSourceKey` → source_file) is carried here:
//
//   frontmatter, links, tags, originDate, source, mootID, facts, scope,
//   kind, originalPath, stableSourceKey, pathComponents.
//
// `stableSourceKey` and `pathComponents` are encoded REDUNDANTLY (they also
// ride native args) so a re-import that reads ONLY the envelope reconstructs
// the full `NoteIR` without having to reverse-engineer wing/room back into a
// path or trust the lossy `source_file` round-trip. Redundancy is cheap and
// makes the envelope a complete, self-sufficient record.

/// The codec that folds a ``PalaceEnvelopePayload`` into (and back out of) a
/// MemPalace drawer's `content`, and reconstructs a full `NoteIR` from a
/// fetched drawer. Pure value transforms — no I/O, deterministic, and
/// byte-identical across the Swift and Rust ports.
public enum PalacePayloadEnvelope {

    /// Current envelope format version. Bumped only when the payload shape
    /// changes; ``decode(content:)`` refuses any other version.
    public static let formatVersion = 1

    /// The opening marker line. Carries the version so a decoder validates
    /// before parsing. An HTML comment so Markdown viewers hide it.
    static let openMarkerPrefix = "<!-- MOOT-ENVELOPE v"

    /// The closing marker line.
    static let closeMarker = "MOOT-ENVELOPE -->"

    /// Errors raised while decoding an envelope from stored drawer content.
    public enum DecodeError: Error, Sendable, Equatable {
        /// The content carried an open marker whose version is not one this
        /// build understands. Carries the offending version (loud failure,
        /// never a silent drop) — symmetry with `CorpusDocument` strictness.
        case unsupportedVersion(Int)
        /// The open marker was present but the matching close marker was not,
        /// so the envelope bytes are truncated/corrupt.
        case unterminated
        /// The bytes between the markers were not valid envelope JSON.
        case malformedJSON(String)
    }

    // MARK: - Encode

    /// Fold a note's body and its unmappable fields into the drawer content
    /// MemPalace will store: the verbatim body, then the fenced envelope.
    ///
    /// When the payload is entirely default (a plain note with nothing the
    /// native args dropped) the envelope is STILL emitted — `stableSourceKey`
    /// is always non-default, so a re-import always has the idempotency key.
    /// The body is emitted verbatim so the searchable prose is unchanged.
    ///
    /// - Parameters:
    ///   - body: the note's `flattenedBody` (the verbatim prose).
    ///   - payload: the unmappable-field record to fold in.
    /// - Returns: the `content` string to send as the `add_drawer` content
    ///   argument.
    public static func encode(body: String, payload: PalaceEnvelopePayload) throws -> String {
        let json = try canonicalJSON(payload)
        // Body, blank line, then the fenced block. A trailing newline after
        // the close marker is omitted so re-encoding is byte-stable.
        return "\(body)\n\n\(openMarkerPrefix)\(formatVersion)\n\(json)\n\(closeMarker)"
    }
}
