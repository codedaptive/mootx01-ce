import Foundation
import MootProductIdentity
import OSLog
import GeniusLocusKit
import LocusKit

/// Direct palace → substrate import, bypassing NoteIR.
///
/// `PalaceBridge` reads the three MemPalace stores (chroma.sqlite3,
/// tunnels.json, knowledge_graph.sqlite3) and builds `CaptureFrame`s
/// natively. It is a parallel import path to the NoteIR pipeline
/// (`VaultBridge.importMemPalace`) — both exist; neither replaces the other.
///
/// ## Import guards (identical to VaultBridge)
///
/// 1. **Tombstone protection** — lineages that were withdrawn or erased
///    are never resurrected by a re-import.
/// 2. **Content-idempotent dedup** — a drawer whose lineageID is already
///    active and whose content, sensitivity, and exportability are all unchanged
///    is counted as `drawersSkippedUnchanged`. An exportability change (e.g.
///    public → private) on otherwise-identical content is a meaningful update
///    that must NOT be suppressed by the skip guard.
/// 3. **Sensitivity floor** — the import never lowers an existing drawer's
///    sensitivity tier.
/// 4. **Tunnel signature dedup** — a tunnel already present is not recreated.
///
/// ## KGFact temporal validity
///
/// `KGFact` has no `validFrom` / `validTo` / `confidence` stored fields.
/// When a KG triple carries those values, additional KGFacts are filed
/// with predicates `"temporal:valid_from"`, `"temporal:valid_to"`, and
/// `"temporal:confidence"`, anchored to the source triple ID. This
/// preserves temporal provenance without a schema change.
///
/// ## Usage
///
/// ```swift
/// let bridge = PalaceBridge(kit: glk)
/// let report = try await bridge.importPalace(at: palaceRoot, into: handle, now: now)
/// ```
public struct PalaceBridge: Sendable {

    let kit: GeniusLocusKit
    let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "VaultKit")

    // Default field values that mirror VaultBridge / DrawerMapping defaults.
    // The actor is LocusKit's vault-import rule deny-list entry, so the rule
    // and this importer cannot drift apart.
    static let addedBy = VaultImportRule.palaceImporterActor
    static let embeddingModelID = importEmbeddingModelID
    // UDC sentinel for items without a pre-classified code.
    static let fallbackUDC = "000"

    // Collection names match MemPalaceChromaAdapter defaults — all palace files
    // created by MemPalaceChromaAdapter use these names.
    static let drawersCollection = "mempalace_drawers"
    static let closetsCollection = "mempalace_closets"

    /// The ceilings this bridge enforces on an untrusted palace root.
    /// Identical defaults to `MemPalaceChromaAdapter.limits` — the two
    /// entry points read the same palaces and must not disagree about
    /// what is too large.
    public var limits: MemPalaceImportLimits

    public init(kit: GeniusLocusKit, limits: MemPalaceImportLimits = .default) {
        self.kit = kit
        self.limits = limits
    }
}
