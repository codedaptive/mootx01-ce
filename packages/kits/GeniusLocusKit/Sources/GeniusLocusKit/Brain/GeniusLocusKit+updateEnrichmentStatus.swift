import Foundation
import LocusKit

public extension GeniusLocusKit {

    /// Update a drawer's provenance bitmap with a new enrichment status.
    ///
    /// Writes the new provenance value via `Estate.mutateProvenance`, which
    /// atomically appends an audit row (the same path `Estate.mutate(.confirm)`
    /// uses for the confirmation field). The caller supplies `newProvenance`
    /// as the full 64-bit provenance value constructed via
    /// `BitField.writeField`.
    ///
    /// B-1 compliant: routes through `Estate.mutateProvenance` — no SQL, no
    /// direct storage handle access from the caller or from NeuronKit.
    ///
    /// Determinism: `now` is the caller-supplied timestamp; never reads `Date()`
    /// internally per GENIUSLOCUSKIT_SPEC I-8.
    ///
    /// - Parameters:
    ///   - handle: the estate containing the drawer.
    ///   - rowID: the drawer whose provenance to update.
    ///   - newProvenance: the full new provenance bitmap value.
    ///   - changedBy: audit provenance — the agent driving the update.
    ///   - now: deterministic timestamp.
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if the handle is stale;
    ///   any LocusKit storage error if the row is absent.
    func updateEnrichmentStatus(
        in handle: EstateHandle,
        rowID: RowID,
        newProvenance: Int64,
        changedBy: String,
        now: Date
    ) async throws {
        let estate = try estate(for: handle)
        try await estate.mutateProvenance(
            rowID: rowID,
            newProvenance: newProvenance,
            changedBy: changedBy,
            reason: "maintenance: enrichment-status retry",
            now: now
        )
    }
}
