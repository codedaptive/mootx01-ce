import Foundation
import GeniusLocusKit
import LocusKit

// DrawerMapping.noteIR, the pure projection of one drawer to a NoteIR.
extension DrawerMapping {

    /// Pure projection of one drawer (+ its outgoing `.references` tunnels
    /// + its anchored KG facts) to a `NoteIR`. No substrate access beyond
    /// the pre-fetched parameters, so it is testable in isolation.
    ///
    /// `wing` and `room` are resolved by the caller from the node tree
    /// (`kit.resolveNodeNames`); `Drawer` does not store them.
    ///
    /// `kgFacts` is the subset of KG facts anchored to the drawer
    /// (`sourceDrawerID` matches `drawer.id`) that passed the export's tier
    /// rules. This function rebuilds `NoteIR.tags` and `NoteIR.kind`:
    ///
    ///   - Facts with `subject.hasPrefix("tag:")` and `predicate == "tagged"`
    ///     become the drawer's tag list.
    ///   - A fact with `subject == "record:kind"` and `predicate == "is"`
    ///     becomes the drawer's kind discriminator.
    ///
    /// ## Filename / path (Decision cp-vault-bidir)
    ///
    /// The vault path is `"<wing>/<room>/<slug>.md"`. The wing is the top-level
    /// folder, so the vault tree mirrors the estate's wings and export is
    /// wing-scopable. Hint drawers (`AI_Charter_Hint` room) are ordinary entries.
    ///
    /// The slug is derived from the first markdown heading or the first
    /// non-empty content line, sanitized to a safe filename character set. On
    /// collision within the caller's export set, a short suffix derived from
    /// `drawer.lineageID` is appended. The result is deterministic given the
    /// drawer.
    ///
    /// ## `moot_id` frontmatter (Decision cp-vault-bidir)
    ///
    /// `moot_id` is the stable lineage UUID (`drawer.lineageID`), not
    /// `drawer.id`, which the supersession cascade re-mints on every write.
    /// Re-importing an exported note maps back to the same lineage regardless
    /// of filename changes.
    ///
    /// ## Wing round-trip
    ///
    /// The wing is kept in the folder path and in the `wing` frontmatter key.
    /// On re-import, `makeCaptureFrame` reads `frontmatter["wing"]`, strips it
    /// from the room path, and sets `CaptureFrame.wing`, so a drawer exported
    /// from "User Canon" re-imports into "User Canon", not `defaultWingName`.
    static func noteIR(from drawer: Drawer, wing: String, room: String, references: [Tunnel], kgFacts: [KGFact] = []) -> NoteIR {
        let slug = Self.slug(from: drawer.content, id: drawer.lineageID)
        let stableKey = "\(wing)/\(room)/\(slug)"

        var frontmatter: [String: String] = [
            "wing": wing,
            "room": room,
            "udc": drawer.udcCode,
            "addedBy": drawer.addedBy,
            "embeddingModelID": drawer.embeddingModelID,
            "captureChannel": String(drawer.captureChannel.rawValue),
            "contentKind": String(drawer.contentKind.rawValue),
            // Origin date rides in frontmatter; there is no substrate origin-date
            // column. `created:` is the Obsidian key the adapter reads back.
            "created": OccurredAt(date: drawer.eventTime).iso8601,
            // moot_id: the STABLE lineage UUID, not drawer.id. This is the
            // round-trip identity anchor: a re-import maps via moot_id to
            // the same substrate lineage even if the user renames the file.
            "moot_id": drawer.lineageID.uuidString,
        ]
        if let qid = drawer.wikidataQID, !qid.isEmpty {
            frontmatter["wikidataQID"] = qid
        }
        // Sensitivity rides frontmatter so a round-trip preserves the tier
        // (data-movement privacy tiers; import reads the key back into
        // `CaptureFrame.sensitivity`). `.normal` is omitted — it is the
        // capture default, so absence round-trips to the same value and
        // pre-existing exports stay byte-identical.
        if drawer.adjectiveSensitivity != .normal {
            frontmatter["sensitivity"] = Self.sensitivityLabel(drawer.adjectiveSensitivity)
        }

        // Export builds a `WikiLink` from each `.references` tunnel's label, verbatim. A tunnel
        // labelled `_distilled_from` is dropped, so it is never exported as a link. The
        // `distilled_from_sources` key is not emitted.
        let links = references
            .filter { $0.label != "_distilled_from" }
            .map { WikiLink(target: $0.label, alias: nil, raw: $0.label) }

        // Rebuild tags: a `tag:<t>` subject with predicate `tagged` carries tag `t`.
        let tags: [String] = kgFacts
            .filter { $0.subject.hasPrefix("tag:") && $0.predicate == "tagged" }
            .map { String($0.subject.dropFirst("tag:".count)) }
            .sorted() // stable order so round-trip produces deterministic arrays

        // Rebuild kind: a `record:kind` / `is` fact exists only for non-"note" kinds.
        let kind: String = kgFacts
            .first { $0.subject == "record:kind" && $0.predicate == "is" }
            .map(\.object) ?? "note"

        return NoteIR(
            stableSourceKey: stableKey,
            body: [Block(kind: "markdown", text: drawer.content)],
            frontmatter: frontmatter,
            links: links,
            tags: tags,
            originalPath: room,
            originDate: OccurredAt(date: drawer.eventTime),
            source: nil,
            mootID: drawer.lineageID,
            kind: kind
        )
    }
}
