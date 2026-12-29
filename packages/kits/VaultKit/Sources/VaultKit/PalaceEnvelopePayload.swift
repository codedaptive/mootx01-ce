import Foundation

/// The recoverable record of a `NoteIR`'s fields that MemPalace's
/// `add_drawer` native argument surface cannot carry. Serialized into the
/// drawer content as a fenced, versioned, canonical-JSON block by
/// ``PalacePayloadEnvelope`` so a re-import loses nothing.
///
/// Every field mirrors the `NoteIR` field of the same name. `Codable` with
/// canonical output; `Equatable` so the round-trip test asserts
/// `decode(encode(x)) == x`.
public struct PalaceEnvelopePayload: Codable, Sendable, Equatable {

    /// `NoteIR.stableSourceKey` — carried so a re-import recovers the exact
    /// idempotency key (redundant with the native `source_file` arg).
    public var stableSourceKey: String

    /// `NoteIR.frontmatter` — the flat provenance/anchor map. No native arg.
    public var frontmatter: [String: String]

    /// `NoteIR.links` — wikilinks. MemPalace has no wikilink concept.
    public var links: [WikiLink]

    /// `NoteIR.tags` — `#tags`. `add_drawer` carries no tag arg.
    public var tags: [String]

    /// `NoteIR.originalPath` — the joined hierarchy back-compat view.
    public var originalPath: String

    /// `NoteIR.originDate` — when the content occurred. No native arg.
    public var originDate: OccurredAt?

    /// `NoteIR.source` — an attachment ref. No native arg.
    public var source: SourceRef?

    /// `NoteIR.mootID` — the substrate lineage UUID. No native arg.
    public var mootID: UUID?

    /// `NoteIR.facts` — KG facts. MemPalace has its own KG, but the pump
    /// writes drawers; the facts ride the envelope so a re-import recovers
    /// them losslessly rather than dropping the graph layer.
    public var facts: [FactIR]

    /// `NoteIR.pathComponents` — the full ordered hierarchy (redundant with
    /// the native wing/room mapping, carried so re-import is exact).
    public var pathComponents: [String]

    /// `NoteIR.scope` — the source-tool scoping-id namespace. No native arg.
    public var scope: [String: String]

    /// `NoteIR.kind` — the entry discriminator (`note`/`fact`/`journal`).
    public var kind: String

    public init(
        stableSourceKey: String,
        frontmatter: [String: String],
        links: [WikiLink],
        tags: [String],
        originalPath: String,
        originDate: OccurredAt?,
        source: SourceRef?,
        mootID: UUID?,
        facts: [FactIR],
        pathComponents: [String],
        scope: [String: String],
        kind: String
    ) {
        self.stableSourceKey = stableSourceKey
        self.frontmatter = frontmatter
        self.links = links
        self.tags = tags
        self.originalPath = originalPath
        self.originDate = originDate
        self.source = source
        self.mootID = mootID
        self.facts = facts
        self.pathComponents = pathComponents
        self.scope = scope
        self.kind = kind
    }

    /// Build the payload from a `NoteIR`, copying every field the native
    /// `add_drawer` arg surface cannot carry (plus the redundant
    /// `stableSourceKey`/`pathComponents` for a self-sufficient record).
    public init(from note: NoteIR) {
        self.init(
            stableSourceKey: note.stableSourceKey,
            frontmatter: note.frontmatter,
            links: note.links,
            tags: note.tags,
            originalPath: note.originalPath,
            originDate: note.originDate,
            source: note.source,
            mootID: note.mootID,
            facts: note.facts,
            pathComponents: note.pathComponents,
            scope: note.scope,
            kind: note.kind
        )
    }
}
