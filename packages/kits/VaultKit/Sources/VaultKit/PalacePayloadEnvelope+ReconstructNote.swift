import Foundation

extension PalacePayloadEnvelope {
    /// Reconstruct a full `NoteIR` from a fetched drawer's content. Decodes
    /// the envelope and rebuilds the note from the recovered payload, with
    /// the body above the marker as the single markdown block. When the
    /// content carries no envelope (a foreign drawer), a minimal `NoteIR` is
    /// built from the prose alone with `stableSourceKey = fallbackKey`.
    ///
    /// - Parameters:
    ///   - content: the drawer content as returned by `get_drawer`.
    ///   - fallbackKey: the stable key to use when no envelope is present
    ///     (e.g. the drawer id) so the reconstructed note still has identity.
    /// - Returns: the reconstructed `NoteIR`.
    public static func reconstructNote(content: String, fallbackKey: String) throws -> NoteIR {
        let decoded = try decode(content: content)
        guard let payload = decoded.payload else {
            return NoteIR(
                stableSourceKey: fallbackKey,
                body: [Block(kind: "markdown", text: decoded.body)]
            )
        }
        return NoteIR(
            stableSourceKey: payload.stableSourceKey,
            body: [Block(kind: "markdown", text: decoded.body)],
            frontmatter: payload.frontmatter,
            links: payload.links,
            tags: payload.tags,
            originalPath: payload.originalPath,
            originDate: payload.originDate,
            source: payload.source,
            mootID: payload.mootID,
            facts: payload.facts,
            pathComponents: payload.pathComponents,
            scope: payload.scope,
            kind: payload.kind
        )
    }
}
