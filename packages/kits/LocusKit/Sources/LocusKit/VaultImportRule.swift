import Foundation

/// The vault-import rule (LOCUSKIT_SPEC § operationalBitmap bit 30, *The
/// vault-import rule*): the one predicate that says a
/// drawer was captured by vault import, whether or not it carries the
/// vault-class mark (operational bit 30). A drawer matches when its
/// operational capture channel (bits 0-5) is `importedFile` and its `addedBy`
/// is not one of the other two importers' fixed actors (`otherImporters`).
///
/// Why a deny-list and not the vault's own actor: the JSON import, the palace
/// import and vault import write the `importedFile` channel. Drawers filed over
/// MCP that carry `importedFile` match and count as vault; the ARIA surface
/// does not write that channel. Vault import's actor is not
/// fixed: it is the note's frontmatter `addedBy`, which moot's own vault export
/// writes on every note. So the rule names the two importers that are not vault
/// import and errs toward matching: a drawer it matches wrongly only keeps its
/// text on the device. An unknown actor (nil) is not one of the
/// two, so it matches.
///
/// It lives in LocusKit, not VaultKit, because GeniusLocusKit cannot import
/// VaultKit and every user needs the same function:
/// - VaultKit's `JsonImportBridge.addedBy` and `PalaceBridge.addedBy` are
///   `jsonImporterActor` and `palaceImporterActor`, so the deny-list and the
///   importers' actors cannot drift apart;
/// - the `mootx01 upgrade` vault-class step (VaultKit `VaultClassMarker`)
///   marks the drawers it matches;
/// - the Jev judge's gate (GeniusLocusKit `FactQualificationWorkflow.sourceAccess`)
///   refuses a drawer that matches it, marked or not;
/// - the inbound sync seam (`InboundDeviceLocalBits`) sets bit 30 on an inbound
///   drawer that matches it (incoming or as stored) and lacks the mark;
/// - through `isVaultSourced`: GeniusLocusKit's consolidation builders, the
///   derived-drawer floor (`consolidateTransactionally`,
///   `foldInTransactionally`) and gated operational writes (`mutateOperational`).
///
/// Bit 30 written at capture is the going-forward contract; the rule exists for
/// rows written before the mark or without it (an older peer, an estate the
/// upgrade step has not reached, a PostgreSQL estate). It is not a pattern for
/// new properties: a new privacy property is a bit written at capture.
///
/// `CaptureChannel.importedFile` is reserved for the three VaultKit importers.
/// A new writer of that channel adds its fixed actor to `otherImporters` in the
/// same change or uses another channel; otherwise its drawers become
/// vault-class for good (the inbound seam adds bit 30 and nothing clears it).
public enum VaultImportRule {

    /// The JSON import's fixed actor (VaultKit `JsonImportBridge.addedBy`).
    public static let jsonImporterActor = "jsonimportbridge-import"

    /// The palace import's fixed actor (VaultKit `PalaceBridge.addedBy`).
    public static let palaceImporterActor = "palacebridge-import"

    /// The actors of the importers that share the `importedFile` channel and
    /// are not vault import.
    public static let otherImporters: Set<String> = [jsonImporterActor, palaceImporterActor]

    /// Operational capture-channel field (bits 0-5, `Drawer.captureChannel`).
    static let captureChannelMask: Int64 = 0x3F

    /// Whether a drawer with this operational bitmap and actor was captured by
    /// vault import: channel `importedFile` and an actor that is not one of
    /// `otherImporters` (nil, an unknown actor, matches). The raw channel
    /// bits are compared, not `Drawer.captureChannel`, which reads an unknown
    /// value as `.typed`.
    public static func matches(operationalBitmap: Int64, addedBy: String?) -> Bool {
        guard operationalBitmap & captureChannelMask == Int64(CaptureChannel.importedFile.rawValue) else { return false }
        guard let addedBy else { return true }
        return !otherImporters.contains(addedBy)
    }

    /// Whether a drawer is vault-sourced: it carries the vault-class mark (bit
    /// 30) or matches the rule. Every reader that keeps vault text on the
    /// device reads this, never bit 30 alone: the Jev gate, the consolidation
    /// builders and LocusKit's derived-drawer floor.
    public static func isVaultSourced(operationalBitmap: Int64, addedBy: String?) -> Bool {
        operationalBitmap & DrawerFeatureFlags.isVaultClass.rawValue != 0
            || matches(operationalBitmap: operationalBitmap, addedBy: addedBy)
    }
}
