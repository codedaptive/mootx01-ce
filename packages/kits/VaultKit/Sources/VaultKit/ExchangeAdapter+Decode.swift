import Foundation

extension ExchangeAdapter {
    /// The export's top-level JSON object. Strict on `name` + `entries`;
    /// throws `DecodingError` when either is missing or mistyped.
    private struct ExportPayload: Decodable {
        let name: String
        let entries: [ExportEntry]
    }

    /// One export entry. `id` and `content` are required; every other
    /// key is optional and lands its `NoteIR` default when absent.
    /// `facts` decodes directly as `[FactIR]` — the IR fact shape IS the
    /// boundary contract (subject/predicate/object + optional validity
    /// window and confidence), so no separate wire struct is needed.
    private struct ExportEntry: Decodable {
        let id: String
        let content: String
        let tags: [String]?
        let facts: [FactIR]?
        let pathComponents: [String]?
        let scope: [String: String]?
        let kind: String?
    }

    /// The pure transform: export bytes → decoded corpus.
    ///
    /// Field mapping: `id` → `stableSourceKey` (the idempotency key the bridge
    /// derives the lineage from), `content` → a single `"markdown"` body block,
    /// `tags` → `tags`, and the extended fields populated when present. `originalPath`
    /// is the joined `pathComponents` back-compat view, matching the
    /// `NoteIR` doc contract.
    ///
    /// - Throws: `DecodingError` on malformed JSON or a missing required
    ///   field (`name`, `id`, `content`), or `VaultKitError.adapterError`
    ///   when an entry's `pathComponents` contains traversal sequences (`..`),
    ///   embedded separators (`/`, `\`), absolute-path markers, or empty strings.
    public func decode(_ data: Data) throws -> ExchangeExport {
        let payload = try JSONDecoder().decode(ExportPayload.self, from: data)
        let notes = try payload.entries.map { entry in
            let pathComponents = try Self.validatedPathComponents(
                entry.pathComponents ?? [], entryID: entry.id)
            return NoteIR(
                stableSourceKey: entry.id,
                body: [Block(kind: "markdown", text: entry.content)],
                tags: entry.tags ?? [],
                originalPath: pathComponents.joined(separator: "/"),
                facts: entry.facts ?? [],
                pathComponents: pathComponents,
                scope: entry.scope ?? [:],
                kind: entry.kind ?? "note"
            )
        }
        // Deterministic order, sorted by stableSourceKey — the
        // VaultAdapter contract, so repeated decodes are stable.
        .sorted { $0.stableSourceKey < $1.stableSourceKey }
        return ExchangeExport(name: payload.name, notes: notes)
    }

    /// Validate the `pathComponents` array from a decoded export entry.
    ///
    /// Path components are semantic labels, not filesystem paths. Embedded
    /// separators, traversal sequences, absolute-path markers, and empty
    /// strings are invalid because they may be reinterpreted as filesystem
    /// escape paths when a downstream adapter (e.g. `ObsidianAdapter.fromIR`)
    /// projects them into a vault directory tree. The separator and `~` checks
    /// are per Unicode scalar, as in the Rust port, so a combining mark glued
    /// to `/`, `\` or `~` cannot hide it.
    ///
    /// - Throws: `VaultKitError.adapterError` on the first forbidden component.
    private static func validatedPathComponents(
        _ components: [String], entryID: String
    ) throws -> [String] {
        for component in components {
            guard !component.isEmpty,
                  component != ".",
                  component != "..",
                  !component.unicodeScalars.contains("/"),
                  !component.unicodeScalars.contains("\\"),
                  component.unicodeScalars.first != "~" else {
                throw VaultKitError.adapterError(
                    "unsafe pathComponents entry \(String(reflecting: component)) in export entry \(entryID)")
            }
        }
        return components
    }
}
