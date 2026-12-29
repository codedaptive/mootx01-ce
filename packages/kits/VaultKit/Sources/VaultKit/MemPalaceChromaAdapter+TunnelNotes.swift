import Foundation

// ### Store 2 — tunnels.json (one NoteIR per tunnel)
//
// | MemPalace field | NoteIR home                                               |
// |-----------------|-----------------------------------------------------------|
// | id              | `stableSourceKey` (raw)                                   |
// | label           | `body` (single block) + `links[0].raw`                    |
// | target.wing/room| `links[0].target` = `"<wing>/<room>"` +                   |
// |                 | `frontmatter["target_wing"]` / `["target_room"]`          |
// | source.wing/room| `pathComponents` = `[wing, room]` (drawer placement) +    |
// |                 | `frontmatter["source_wing"]` / `["source_room"]`          |
// | created_at      | `frontmatter["created_at"]` verbatim + `originDate`       |
// | (kind)          | `"tunnel"`                                                |
//
// An empty/absent label falls back to `"<src> -> <tgt>"` for `body` and
// `links[0].raw` so invariant I-5 (non-empty content) and the tunnel
// label both hold.

extension MemPalaceChromaAdapter {

    /// Size of a file on disk, or 0 when the attribute cannot be read.
    ///
    /// A file whose size is unreadable is charged as 0 rather than
    /// rejected: the read that follows will fail on its own terms with a
    /// filesystem error, and inventing a limit breach for a stat failure
    /// would report the wrong cause.
    static func fileByteCount(at url: URL) -> Int {
        let attributes = try? FileManager.default.attributesOfItem(atPath: url.path)
        return (attributes?[.size] as? NSNumber)?.intValue ?? 0
    }

    /// Read `tunnels.json` into one note per tunnel. A missing file is the
    /// empty list (MemPalace semantics); a present-but-malformed file
    /// throws — silently dropping links would violate full fidelity.
    /// The size is taken from the filesystem and charged to the budget
    /// BEFORE the file is opened, so an oversized `tunnels.json` is
    /// rejected without ever being read into memory.
    static func tunnelNotes(jsonURL: URL, budget: MemPalaceImportBudget) throws -> [NoteIR] {
        guard FileManager.default.fileExists(atPath: jsonURL.path) else { return [] }
        try budget.chargeTunnelsFile(
            byteCount: Self.fileByteCount(at: jsonURL), path: jsonURL.path)
        let data = try Data(contentsOf: jsonURL)
        let records: [TunnelRecord]
        do {
            records = try JSONDecoder().decode([TunnelRecord].self, from: data)
        } catch {
            throw VaultKitError.adapterError(
                "tunnels.json is malformed at \(jsonURL.path): \(error)")
        }
        return records.map(Self.tunnelNote(from:))
    }

    /// Pure mapping of one tunnel record → `NoteIR`. See the file
    /// header for the field table.
    static func tunnelNote(from record: TunnelRecord) -> NoteIR {
        let targetRef = "\(record.target.wing)/\(record.target.room)"
        let sourceRef = "\(record.source.wing)/\(record.source.room)"
        let label = record.label ?? ""
        // I-5: body must be non-empty; an unlabeled tunnel renders its
        // endpoints. The same fallback rides the wikilink's `raw` so the
        // substrate tunnel label is never empty either.
        let text = label.isEmpty ? "\(sourceRef) -> \(targetRef)" : label

        var frontmatter = [
            "source_wing": record.source.wing,
            "source_room": record.source.room,
            "target_wing": record.target.wing,
            "target_room": record.target.room,
        ]
        if let createdAt = record.created_at { frontmatter["created_at"] = createdAt }

        return NoteIR(
            stableSourceKey: record.id,
            body: [Block(kind: "markdown", text: text)],
            frontmatter: frontmatter,
            links: [WikiLink(target: targetRef, alias: nil, raw: text)],
            tags: [],
            originalPath: sourceRef,
            originDate: record.created_at
                .flatMap(Self.canonicalISO8601(fromMemPalace:))
                .map(OccurredAt.init(iso8601:)),
            source: nil,
            mootID: nil,
            facts: [],
            pathComponents: [record.source.wing, record.source.room],
            scope: [:],
            kind: "tunnel"
        )
    }
}
