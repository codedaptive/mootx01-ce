import Foundation
import MootProductIdentity
import OSLog
import LocusKit
import GeniusLocusKit

// JsonImportBridge — the fourth import lane (seed-file JSON, schema v1).
//
// Sits beside the three shipping lanes (Obsidian/Markdown via VaultBridge,
// MemPalace via PalaceBridge, GKF via the exchange adapter) and follows their
// common bulk-import topology with three deliberate mutations:
//
//   1. TOTAL PRE-WRITE VALIDATION replaces count-and-skip guards. The seed
//      file is machine-generated interchange, not human vault content: any
//      schema violation means the producer is broken, so the import performs
//      ZERO writes and returns one error naming the FIRST offending element.
//      Never a partial estate.
//   2. FILE ORDER IS INGESTION ORDER. `records` array order is semantic
//      (supersession chains, timelines); the importer never sorts.
//   3. THE IMPORTER ENDS AT ENCODE ENQUEUE. Drain barrier and dream are
//      caller protocol steps (the seed-run protocol), not import steps.
//
// The canonical schema definition is `docs/reference/VAULTKIT_JSON_IMPORT_FORMAT.md`.
// Validator error messages are pinned byte-identical across ports, so the
// determinism check can compare failure output as well as estate inventories.

// MARK: - Bridge (phases 3–8)

/// The JSON import lane's estate-facing half. Phases 1–2 (parse + total
/// validation) live on `JsonSeedFile.parse`; this type owns the occupied-lineage
/// lookup, the resume check against records already in the estate, the pure frame
/// build, and the windowed write, relationship pass, encode enqueue, and receipt.
public struct JsonImportBridge: Sendable {

    let kit: GeniusLocusKit
    let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "VaultKit")

    /// The ceilings this bridge enforces on an untrusted seed file.
    public var limits: JsonImportLimits

    // Default field values that mirror VaultBridge / PalaceBridge defaults.
    // The actor is LocusKit's vault-import rule deny-list entry, so the rule
    // and this importer cannot drift apart.
    static let addedBy = VaultImportRule.jsonImporterActor
    static let embeddingModelID = importEmbeddingModelID
    /// UDC sentinel for unclassified content — exactly the anchor
    /// `PalaceBridge.buildChromaFrame` stamps; the GLK capture seam
    /// classifies on ingestion when the sentinel is present.
    static let fallbackUDC = "000"

    public init(kit: GeniusLocusKit, limits: JsonImportLimits = .default) {
        self.kit = kit
        self.limits = limits
    }

    // MARK: Phase 3 — occupied-lineage lookup + resume check

    /// The lineages `file` asks to write, in file order (one per record,
    /// derived from the record id). These are the ONLY lineages the
    /// resume check can meet in the estate, so they are the only ones looked
    /// up there.
    static func seedLineageIDs(file: JsonSeedFile) -> [UUID] {
        file.records.map { DrawerMapping.lineageID(forStableSourceKey: $0.id) }
    }

    /// Which of `lineageIDs` the estate already carries, by ONE indexed
    /// lookup of just those lineages before any write; no per-row probes and
    /// no scan of the estate, so the cost is O(records in the seed) however
    /// large the estate has grown. No row limit applies, so a large estate
    /// can never truncate the check. `LineageOccupancy.rowsRead` is the test
    /// seam for the cost.
    ///
    /// A lineage is occupied when any drawer row carries it — live,
    /// withdrawn, erased, absorbed constituent, at every trust and
    /// sensitivity level, whatever its bitmaps say. Occupied only means
    /// "look at the stored rows": `presentRecords` then skips a record whose
    /// stored row is exactly the seed record and refuses every other kind of
    /// overlap, so no record is ever written under an existing lineage.
    func occupiedLineageIDs(
        handle: EstateHandle, among lineageIDs: [UUID]
    ) async throws -> LineageOccupancy {
        try await kit.occupiedLineageIDs(handle, among: lineageIDs)
    }

    /// A record of the seed that the estate already holds, unchanged: the
    /// drawer id the earlier import minted, the node that holds it (the
    /// tunnel pass resolves wing/room names from it), and whether the seed
    /// carries a subject the stored row still lacks (an earlier import that
    /// stopped between the row write and the subject write).
    struct PresentRecord: Sendable, Equatable {
        let drawerID: String
        let parentNodeID: String
        let subjectMissing: Bool
    }
}
