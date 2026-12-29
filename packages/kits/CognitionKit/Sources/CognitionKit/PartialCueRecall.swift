import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import SubstrateTypes

/// PartialCueRecall (FeelsLike / AboutThis / FromThen) — the conscious
/// partial-cue recall recipe (Lens 7, Associative). One anchor memory,
/// three different recalls depending which fingerprint block you query:
/// memories that FEEL structurally like it, that are ABOUT the same
/// concept, or that are FROM the same period. The cue is one drawer;
/// the lens is which facet you match on.
///
/// Layer discipline (SPEC § 7 B-1/B-2): sequencing. Recall via GLK,
/// compute each drawer's 4-block fingerprint via LocusKit's
/// `EstateFingerprintFamilies`, and rank by NeuronKit `partialRecall`
/// (SubstrateML PartialStateRecall). Read-only (B-6, I-6).
public enum PartialCueRecall {

    /// Recall via `frame`, then rank the recalled memories (excluding
    /// the anchor) by partial-cue similarity to `anchorID` under `mode`,
    /// top `k`. Throws `AnchorNotInRecalledSetError` if `anchorID` is
    /// not in the recalled set. Read-only; a recall failure propagates.
    ///
    /// `now` is the caller's instant: every GLK recall the recipe makes runs
    /// at it; GLK uses it for the lanes, the fetch window and the trace stamps.
    public static func run(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        frame: LocusKit.RecallFrame,
        anchorID: String,
        mode: CueMode,
        k: Int,
        now: Date
    ) async throws -> [CueMatch] {
        try await run(reads: kit, handle: handle, frame: frame, anchorID: anchorID, mode: mode, k: k, now: now)
    }

    static func run(
        reads: some RecipeEstateReads,
        handle: EstateHandle,
        frame: LocusKit.RecallFrame,
        anchorID: String,
        mode: CueMode,
        k: Int,
        now: Date
    ) async throws -> [CueMatch] {
        let drawers = try await reads.recall(handle, frame, now: now)

        // Fingerprint families seeded by the estate uuid so the four
        // blocks are computed consistently for every drawer in this call.
        let families = EstateFingerprintFamilies(
            estateUUID: handle.estateUUID.uuidString)

        // Compute fingerprints; pull out the anchor; key the rest by a
        // fresh per-call UUID (the primitive's row key) mapped back to
        // the drawer id on the way out.
        var anchorFingerprint: Fingerprint256?
        var rows: [(rowID: UUID, fingerprint: Fingerprint256)] = []
        var drawerIDByRowID: [UUID: String] = [:]
        for drawer in drawers {
            let fingerprint = families.fingerprint(of: drawer)
            if drawer.id == anchorID {
                anchorFingerprint = fingerprint
                continue   // never rank the anchor against itself
            }
            let rowID = UUID()
            rows.append((rowID, fingerprint))
            drawerIDByRowID[rowID] = drawer.id
        }
        guard let anchorFingerprint else {
            throw AnchorNotInRecalledSetError(anchorID: anchorID)
        }

        let (matchBlocks, differBlocks) = mode.blocks
        let ranked = NeuronKit.partialRecall(
            anchor: anchorFingerprint, rows: rows,
            matchBlocks: matchBlocks, differBlocks: differBlocks, k: k)

        return ranked.map { CueMatch(id: drawerIDByRowID[$0.rowID]!, score: $0.score) }
    }
}
