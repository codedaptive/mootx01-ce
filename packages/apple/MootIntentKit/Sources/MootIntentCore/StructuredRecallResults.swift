import AriaMCP
import ServingLib

// MARK: - StructuredRecallResults
//
// Builds plain recalled-drawer values from the `structuredContent` block of a
// recall-family tools/call result.
//
// Display text is NEVER a source of entity data. Drawer content is user- and
// import-controlled and the text block interpolates it verbatim, so content can
// embed lines shaped exactly like the display format. Parsing the text would
// let a drawer's CONTENT mint an extra entity with an attacker-chosen id and
// room. The structured block is a declared contract (the tool's outputSchema),
// and its rows are built server-side from the drawer row itself, so JSON field
// boundaries keep content inside its own slot.

public enum StructuredRecallResults {
    /// Decode the recall family's structured rows into recalled-drawer values.
    ///
    /// A row is admissible when it carries usable text: a `subject` that is not
    /// the server's absence marker (every normal search row), or a `content`
    /// (memory-get depths). Gated rows arrive with `subject` set to the server's
    /// `noSubjectMarker` and are skipped, so callers never see an unexplained
    /// "(no subject)" entry for a memory they may not acknowledge. Malformed rows
    /// are skipped too. Restricted and secret rows carry the server's redaction
    /// markers and are admitted normally, since the markers are meaningful text.
    /// Optional fields are absent, never null, when the text column rendered the
    /// placeholder (spec § 8 invariants).
    public static func drawers(from structured: JSONValue?) -> [RecalledDrawer] {
        // Opaque (gated or unhydrated) rows carry the absence marker in `subject`
        // and must not reach callers, who cannot see their content.
        let noSubjectMarker = ResultComposer.noSubjectMarker
        // ARIA v2 rows: `memory_id`, `subject`, `excerpt` (search) or
        // `content` + `placement.room` (memory-get depth full). The v2
        // envelope nests the rows under `data.results` (the recall family)
        // or `data.memories` (memory get and list).
        let container = structured?.objectValue?["data"]?.objectValue
        guard let results = container?["results"]?.arrayValue ?? container?["memories"]?.arrayValue else { return [] }
        return results.compactMap { row -> RecalledDrawer? in
            guard let object = row.objectValue,
                  let id = object["memory_id"]?.stringValue else { return nil }
            let subject = object["subject"]?.stringValue
            let content = object["content"]?.stringValue
            guard subject != noSubjectMarker else { return nil }
            guard subject != nil || content != nil else { return nil }
            return RecalledDrawer(
                id: id,
                subject: subject,
                bestSpan: object["excerpt"]?.stringValue,
                room: object["placement"]?.objectValue?["room"]?.stringValue,
                content: content)
        }
    }
}
