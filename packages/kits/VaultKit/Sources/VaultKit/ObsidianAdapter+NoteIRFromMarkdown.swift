import Foundation

extension ObsidianAdapter {

    /// The canonical note for the Markdown text `raw` read from the vault at
    /// `relativePath` (forward slashes, with the `.md` extension, e.g.
    /// `"Area/Note.md"`).
    static func noteIR(relativePath: String, raw: String) -> NoteIR {
        let stableKey = dropMarkdownExtension(relativePath)
        // Folder portion only (the note's directory inside the vault).
        let folder = (relativePath as NSString).deletingLastPathComponent

        let (frontmatter, body) = splitFrontmatter(raw)
        // Parse both wikilinks [[Target]] and standard-md [text](path.md)
        // so vaults written in either mode round-trip correctly.
        let links = parseAllLinks(in: body)
        let tags = parseTags(in: body)
        // Origin date rides frontmatter (`created:` preferred, `date:`
        // as the fallback Obsidian key). It is NOT separately
        // serialized, so it round-trips through the frontmatter map.
        let originISO = frontmatter["created"] ?? frontmatter["date"]
        let originDate = originISO.map { OccurredAt(iso8601: $0) }
        // moot_id: the stable substrate lineage UUID. When present, this
        // makes the re-import identity-preserving regardless of filename
        // changes — the UUID wins over the stable-source-key FNV hash as
        // the lineageID for the capture frame.
        let mootID = frontmatter["moot_id"].flatMap { UUID(uuidString: $0) }

        return NoteIR(
            stableSourceKey: stableKey,
            body: [Block(kind: "markdown", text: body)],
            frontmatter: frontmatter,
            links: links,
            tags: tags,
            originalPath: folder,
            originDate: originDate,
            source: nil,
            mootID: mootID
        )
    }
}
