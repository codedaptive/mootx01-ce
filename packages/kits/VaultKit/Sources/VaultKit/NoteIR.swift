import Foundation

// VaultKit — the canonical intermediate representation. `NoteIR` is here; its
// part types `Block`, `WikiLink`, `SourceRef`, `OccurredAt` and `FactIR` each
// have their own file, and `NoteIR+Decodable.swift` holds its decoding.
//
// `NoteIR` is the language-neutral contract that every vault adapter and every
// non-Swift content producer emits and consumes. It is expensive to reverse, so
// its shape is deliberately serializable JSON: every type is `Codable`, fields
// are flat, and no boundary type uses a Swift-only enum with associated values.
// The Swift types are the home of the contract, not the contract itself; a
// non-Swift producer round-trips the same IR through a mechanical port.
//
// ## Bidirectional identity (Decision cp-vault-bidir)
//
// `NoteIR.mootID` carries the STABLE lineage UUID from the substrate —
// the `lineageID` of the originating drawer, not `drawer.id` (which the
// supersession cascade re-mints). On export, `DrawerMapping.noteIR`
// writes `moot_id: <lineageID>` into frontmatter and sets this field. On
// import, `ObsidianAdapter.toIR` reads `moot_id` from frontmatter and
// sets this field. `DrawerMapping.makeCaptureFrame` uses it as the
// frame's `lineageID` so a re-import of an exported note maps to the
// same substrate lineage — even after the human renames the file
// (filename is no longer the identity anchor; `moot_id` is).

// MARK: - NoteIR

/// The canonical intermediate representation of one note.
///
/// `NoteIR` is the pivot of the whole bridge: every adapter maps
/// vault files ⇄ `NoteIR`, and `DrawerMapping` maps `NoteIR` ⇄ a
/// substrate `Drawer` (+ `.references` tunnels). Because it is the
/// shared contract for future adapters and a future non-Swift producer,
/// its shape is frozen-by-convention: flat, `Codable`, no Swift-only
/// boundary types. See Vault import/export (f).
public struct NoteIR: Codable, Sendable, Equatable {

    /// The stable identity of this note across re-imports. For the
    /// Obsidian adapter this is the vault-relative path without the
    /// `.md` extension. `DrawerMapping` derives a deterministic
    /// `lineageID` from this key so a re-import supersedes the existing
    /// drawer rather than duplicating it (idempotency).
    public var stableSourceKey: String

    /// Ordered body blocks. A single `"markdown"` block is a whole
    /// flat page — the V1 Obsidian shape.
    public var body: [Block]

    /// Parsed YAML frontmatter as a flat string map. Carries provenance,
    /// anchors, wing/room placement, and the origin date on export, and
    /// is the source of the same on import.
    public var frontmatter: [String: String]

    /// Parsed wikilinks. Become `.references` tunnels on import; are
    /// produced from `.references` tunnels on export.
    public var links: [WikiLink]

    /// Parsed `#tags` from the body.
    public var tags: [String]

    /// The note's folder path within the vault (vault-relative
    /// directory). Mirrors / is mirrored by the drawer's wing/room.
    public var originalPath: String

    /// When the note's content occurred/was authored, when the
    /// frontmatter carried a `created:` or `date:` key. Rides
    /// frontmatter; not a substrate column.
    public var originDate: OccurredAt?

    /// Optional pointer to an external source artifact (attachment).
    /// nil for plain notes; populated by producers that carry
    /// attachments. Drives the `.hasAttachments` feature flag on import.
    public var source: SourceRef?

    /// The substrate lineage UUID of the originating drawer, when known.
    ///
    /// Set by `DrawerMapping.noteIR` on export (from `drawer.lineageID`)
    /// and by `ObsidianAdapter.toIR` on import (parsed from the `moot_id`
    /// frontmatter key). `DrawerMapping.makeCaptureFrame` uses this value
    /// as the import frame's `lineageID` so the substrate's supersession
    /// cascade maps the re-import to the same lineage even after a human
    /// renames the file. When absent (a note VaultKit never exported), the
    /// stable-source-key FNV derivation is the lineage fallback.
    public var mootID: UUID?

    /// Subject / predicate / object assertions carried by this note.
    /// Empty for plain Markdown vaults (Obsidian emits none); populated
    /// by programmatic-tool adapters whose source has a graph layer.
    /// Full-fidelity field per data-movement privacy tiers
    public var facts: [FactIR]

    /// The full source hierarchy as ordered components (ancestor →
    /// leaf), e.g. `["projects", "alpha", "notes"]`. `originalPath`
    /// remains the joined back-compat view, but components are the
    /// authoritative representation — the substrate mapping may still
    /// flatten to the leaf, but the IR is not the lossy layer.
    public var pathComponents: [String]

    /// Generic namespace map for source-tool scoping dimensions
    /// (e.g. per-user / per-agent / per-session ids). Key names are
    /// tool-defined — the IR deliberately does not hardcode any
    /// vocabulary, so it accommodates the scoping-id shape class
    /// without overfitting to one tool. Empty for Obsidian.
    public var scope: [String: String]

    /// Discriminator distinguishing what this entry IS. Open string
    /// vocabulary (same rationale as `Block.kind`); well-known values
    /// are `"note"` (default), `"fact"` (a fact record standing alone),
    /// and `"journal"` (a journal/diary entry).
    public var kind: String

    public init(
        stableSourceKey: String,
        body: [Block],
        frontmatter: [String: String] = [:],
        links: [WikiLink] = [],
        tags: [String] = [],
        originalPath: String = "",
        originDate: OccurredAt? = nil,
        source: SourceRef? = nil,
        mootID: UUID? = nil,
        facts: [FactIR] = [],
        pathComponents: [String] = [],
        scope: [String: String] = [:],
        kind: String = "note"
    ) {
        self.stableSourceKey = stableSourceKey
        self.body = body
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

    /// The note body flattened to a single string — blocks joined in
    /// order. This is the verbatim content `DrawerMapping` files into a
    /// drawer's `content` field (and what export splits back out).
    public var flattenedBody: String {
        body.map(\.text).joined(separator: "\n")
    }
}
