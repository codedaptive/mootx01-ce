import Foundation

extension ExchangeAdapter {
    /// One export entry in canonical write form. Encode-only twin of
    /// `ExportEntry`: `id` and `content` always serialize; the extended
    /// keys (`tags`, `facts`, `pathComponents`, `scope`, `kind`) serialize
    /// only when off their documented `NoteIR` defaults, so a legacy flat
    /// note re-encodes in the legacy flat shape and the document's bytes
    /// never carry redundant defaults. `FactIR` uses its synthesized
    /// `Codable`, which already omits nil optional keys.
    private struct ExportEntryOut: Encodable {
        let note: NoteIR

        private enum CodingKeys: String, CodingKey {
            case id, content, tags, facts, pathComponents, scope, kind
        }

        func encode(to encoder: Encoder) throws {
            var c = encoder.container(keyedBy: CodingKeys.self)
            try c.encode(note.stableSourceKey, forKey: .id)
            try c.encode(note.flattenedBody, forKey: .content)
            if !note.tags.isEmpty { try c.encode(note.tags, forKey: .tags) }
            if !note.facts.isEmpty { try c.encode(note.facts, forKey: .facts) }
            if !note.pathComponents.isEmpty { try c.encode(note.pathComponents, forKey: .pathComponents) }
            if !note.scope.isEmpty { try c.encode(note.scope, forKey: .scope) }
            if note.kind != "note" { try c.encode(note.kind, forKey: .kind) }
        }
    }

    /// The export's top-level JSON object in canonical write form.
    private struct ExportPayloadOut: Encodable {
        let name: String
        let entries: [ExportEntryOut]
    }

    /// The pure transform: decoded corpus → canonical export bytes. The
    /// inverse of `decode(_:)`: `decode(encode(x)) == x` for every
    /// `ExchangeExport` whose notes carry only format-representable
    /// fields, and `encode(decode(bytes))` is the canonical form of any
    /// valid export — idempotent, so re-encoding is byte-stable.
    ///
    /// Canonical form (cross-language byte-equality contract, same
    /// conventions as `CorpusDocument.canonicalJSON`):
    ///
    /// - Entries sorted ascending by `id` (the deterministic-order
    ///   contract), regardless of input order.
    /// - Object keys sorted ascending; compact output; forward slashes
    ///   NOT escaped.
    /// - Extended entry keys omitted at their documented defaults
    ///   (`tags`/`facts`/`pathComponents` empty, `scope` empty,
    ///   `kind == "note"`); `FactIR` optional keys omitted when nil.
    ///
    /// The shared fixture `Tests/VaultKitTests/Fixtures/exchange_export_canonical.json`
    /// is the canonical encode of the golden fixture, asserted byte-for-byte by
    /// both port test suites.
    ///
    /// Fields the export format cannot carry. The entry shape is
    /// `{ id, content, tags?, facts?, pathComponents?, scope?, kind? }`, so these
    /// `NoteIR` fields do not survive `encode` and are never dropped silently:
    ///
    /// - `frontmatter` — no frontmatter map in the export shape
    /// - `links` — the tool has no wikilink concept; link relations
    ///   travel as `facts` when the producer models them
    /// - `originDate` — no per-entry timestamp key
    /// - `source` — no attachment/source-ref key
    /// - `mootID` — no lineage key; a re-import resolves identity from
    ///   `id` → `stableSourceKey` (FNV fallback), not `moot_id`
    /// - `body` block structure — `content` is the flattened body
    ///   (blocks joined by newline); multiple blocks collapse to one
    ///   `"markdown"` block on re-read, and non-`"markdown"` block kinds
    ///   are not preserved
    /// - `originalPath` is NOT lost but is derived: it re-materializes as
    ///   `pathComponents.joined(separator: "/")` on decode, so a note
    ///   whose `originalPath` disagrees with its `pathComponents` reads
    ///   back with the components-derived view
    public func encode(_ export: ExchangeExport) throws -> Data {
        let entries = export.notes
            .sorted { $0.stableSourceKey < $1.stableSourceKey }
            .map(ExportEntryOut.init)
        let encoder = JSONEncoder()
        // sortedKeys and withoutEscapingSlashes implement the canonical form above.
        encoder.outputFormatting = [.sortedKeys, .withoutEscapingSlashes]
        return try encoder.encode(ExportPayloadOut(name: export.name, entries: entries))
    }
}
