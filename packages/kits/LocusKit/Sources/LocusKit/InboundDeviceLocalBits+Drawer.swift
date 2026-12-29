import Foundation
import PersistenceKit
import SubstrateTypes

extension InboundDeviceLocalBits {
    static func drawer(_ values: [String: TypedValue], rows: any RowStore) async throws -> [String: TypedValue] {
        let incoming = try readable(values["operationalBitmap"])
        guard let id = values["id"] else { return values }
        let row: StorageRow?
        switch id {
        case .text(let text):
            row = try await LocusID.preferredRow(table: "drawers", id: text, rows: rows)
        case .uuid(let uuid):
            row = try await LocusID.preferredRow(table: "drawers", id: uuid.uuidString, rows: rows)
        default:
            // Non-text keys retain storage's own typed comparison; only text
            // identities participate in the shared spelling lookup.
            let column = Column(table: "drawers", name: "id")
            row = try await rows.query(table: "drawers", where: .eq(column, id),
                orderBy: [], limit: 1, offset: nil).first
        }
        let current = bits(row?["operationalBitmap"])
        let sameContent = row.map { row in values["content"].map({ $0 == row["content"] }) ?? true } ?? false
        // The vault-import rule's actor: the sent `addedBy`, else the stored row's.
        let actor = text(values["addedBy"]) ?? text(row?["addedBy"])
        // A stored row the rule matches (its own bits and actor) is vault
        // import whatever the peer now sends: a write may add the mark, never
        // move a row out of the rule by changing the actor or the channel.
        let storedMatches = current.map {
            VaultImportRule.matches(operationalBitmap: $0, addedBy: text(row?["addedBy"]))
        } ?? false
        let everAccepted = everAcceptedMark(held: current, incomingAdjective: bits(values["adjectiveBitmap"]),
                                            storedAdjective: bits(row?["adjectiveBitmap"]))
        guard let incoming else {
            // No bits sent: the stored bits stay, except that changed content
            // owes the work again, a stored bitmap that matches the
            // vault-import rule gains bit 30, and an accepted state marks bit
            // 31. A new row takes the column default, plus bit 31 when it
            // arrives accepted.
            var adjusted = values
            if let current {
                let kept = markVaultImport(sameContent ? current : current & ~drawerMask, actor: actor,
                                           storedMatches: storedMatches) | everAccepted
                if kept != current { adjusted["operationalBitmap"] = .bitmap(kept) }
            } else if everAccepted != 0 {
                adjusted["operationalBitmap"] = .bitmap(everAccepted)
            }
            return adjusted
        }
        var kept: Int64 = 0
        // Content kind: bits 6-11 (`Drawer.contentKind`).
        if let current, sameContent, (current >> 6) & 63 == (incoming >> 6) & 63 {
            kept = current & drawerMask
        }
        // A held vault-class mark (bit 30) is never cleared by a peer.
        let heldVaultClass = (current ?? 0) & DrawerFeatureFlags.isVaultClass.rawValue
        return echo(values, markVaultImport((incoming & ~drawerMask) | kept | heldVaultClass, actor: actor,
                                            storedMatches: storedMatches) | everAccepted)
    }

    /// Bit 31 (`DrawerFeatureFlags.everAccepted`) when the stored row holds
    /// it, or the incoming or the stored state is accepted; otherwise 0. A
    /// peer can add the mark, never clear it.
    private static func everAcceptedMark(held: Int64?, incomingAdjective: Int64?, storedAdjective: Int64?) -> Int64 {
        let mark = DrawerFeatureFlags.everAccepted.rawValue
        let accepted = Int64(State.accepted.rawValue)
        if (held ?? 0) & mark != 0 { return mark }
        if let adjective = incomingAdjective, adjective & 63 == accepted { return mark }
        if let adjective = storedAdjective, adjective & 63 == accepted { return mark }
        return 0
    }

    /// `bitmap` with bit 30 set when the stored row matched the vault-import
    /// rule or `bitmap` matches it for `actor` (`VaultImportRule.matches`);
    /// otherwise unchanged.
    private static func markVaultImport(_ bitmap: Int64, actor: String?, storedMatches: Bool) -> Int64 {
        storedMatches || VaultImportRule.matches(operationalBitmap: bitmap, addedBy: actor)
            ? bitmap | DrawerFeatureFlags.isVaultClass.rawValue : bitmap
    }

    /// The text of a column value; nil for any other type or an absent one.
    private static func text(_ value: TypedValue?) -> String? {
        if case .text(let text)? = value { return text }
        return nil
    }
}
