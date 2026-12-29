import Foundation

// VaultKit — the canonical interchange envelope.
//
// `CorpusDocument` is the versioned canonical JSON representation of a
// corpus. The JSON is the payload, never a per-tool mapping DSL. `[NoteIR]`
// passed in memory has no version or identity; this envelope gives it both,
// so a serialized corpus can be stored, shipped, and decoded years later
// with an explicit compatibility contract.
//
// ## Canonical form (cross-language conformance contract)
//
// Both ports must produce byte-identical bytes for the same document.
// The canonical form is defined as:
//
// - Object keys sorted ascending (`.sortedKeys`).
// - Compact output, no insignificant whitespace.
// - Forward slashes NOT escaped (`.withoutEscapingSlashes`). Foundation escapes
//   `/` by default, and without this option byte-equality is impossible.
// - Optional fields omit their key entirely when nil.
// - The four full-fidelity NoteIR fields always serialize, even when empty
//   (`facts: []`, `pathComponents: []`, `scope: {}`, `kind: "note"`), so a
//   document's shape does not depend on content.
// - `mootID` serializes as the uppercase hyphenated UUID string (Foundation's
//   `UUID` encoding).
//
// The shared golden fixture `Tests/VaultKitTests/Fixtures/corpus_document_v1.json`
// is checked byte-for-byte by both port test suites; it is the executable form of
// this contract.

// MARK: - CorpusDocument

/// The versioned canonical envelope around a corpus of `NoteIR` entries.
///
/// `{ formatVersion, name, notes }` — nothing else. The envelope is the
/// unit of mass data movement: exporters produce
/// one, importers consume one, and `formatVersion` is the explicit
/// compatibility gate between producers and consumers built years apart.
public struct CorpusDocument: Codable, Sendable, Equatable {

    /// The format version this build reads and writes. Bumping it is a
    /// deliberate compatibility change that requires the versioned interface
    /// specification, fixtures, and both language implementations to advance together.
    public static let currentFormatVersion = 1

    /// The document's declared format version. Always
    /// `currentFormatVersion` for documents this build produces.
    public var formatVersion: Int

    /// Human-readable corpus name — typically the estate or vault name
    /// the corpus was produced from. Identification only; carries no
    /// routing semantics.
    public var name: String

    /// The corpus content, in producer order.
    public var notes: [NoteIR]

    public init(name: String, notes: [NoteIR]) {
        self.formatVersion = Self.currentFormatVersion
        self.name = name
        self.notes = notes
    }

    private enum CodingKeys: String, CodingKey {
        case formatVersion, name, notes
    }

    /// Strict versioned decode: `formatVersion` is read FIRST and an
    /// unknown value throws `VaultKitError.unsupportedFormatVersion`
    /// before any note is parsed — never silent best-effort decoding
    /// of a shape this build does not know.
    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        let version = try c.decode(Int.self, forKey: .formatVersion)
        guard version == Self.currentFormatVersion else {
            throw VaultKitError.unsupportedFormatVersion(version)
        }
        self.formatVersion = version
        self.name = try c.decode(String.self, forKey: .name)
        self.notes = try c.decode([NoteIR].self, forKey: .notes)
    }

    /// Encode to the canonical interchange bytes (see the canonical-form
    /// contract in the file header). Deterministic: the same document
    /// always yields the same bytes, in both ports.
    public func canonicalJSON() throws -> Data {
        let encoder = JSONEncoder()
        // Implements the canonical form described in the file header.
        encoder.outputFormatting = [.sortedKeys, .withoutEscapingSlashes]
        return try encoder.encode(self)
    }

    /// Decode a canonical interchange payload. Throws
    /// `VaultKitError.unsupportedFormatVersion` for unknown versions,
    /// `DecodingError` for malformed JSON.
    public static func decode(_ data: Data) throws -> CorpusDocument {
        try JSONDecoder().decode(CorpusDocument.self, from: data)
    }
}
