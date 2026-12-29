import Foundation

/// The lineages a resident import of one vault note can write (S-567).
enum ResidentInboundLineageIDs {
    /// Both lineages the mapping can write: the resolved explicit identity and
    /// the stable-source-key fallback used when an explicit claim is rejected.
    static func ids(for note: NoteIR) -> Set<UUID> {
        var lineages: Set<UUID> = [DrawerMapping.lineageID(forStableSourceKey: note.stableSourceKey)]
        let frontmatterID = note.frontmatter["moot_id"].flatMap { value in
            value.isEmpty ? nil : UUID(uuidString: value)
        }
        if let explicitID = note.mootID ?? frontmatterID {
            lineages.insert(explicitID)
        }
        return lineages
    }
}
