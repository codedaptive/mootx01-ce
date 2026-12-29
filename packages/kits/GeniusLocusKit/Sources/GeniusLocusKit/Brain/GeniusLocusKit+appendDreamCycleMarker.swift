import Foundation
import LocusKit

/// Dreaming daemon write surface — the estate-handle-scoped writes the
/// dreaming daemon's sink seam performs (NEURONKIT_SPEC § 4 I-1), and
/// the R-284 dreamed-tunnel writes (`writeDreamedTunnels(in:_:limit:changedBy:now:)`).
///
/// These methods follow the same handle-resolution pattern as
/// `GeniusLocusKit+propose.swift`'s `propose` and the read extension in
/// `GeniusLocusKit+drainDreamingItems.swift`. `NeuronKit`'s `EstateDreamingSink` calls the
/// diary and marker methods and `writeDreamedTunnels(in:_:limit:changedBy:now:)`
/// through GeniusLocusKit (B-1).
///
/// The `addDiaryEntry(in:_:now:)` method builds a `DrawerStore` lazily from the
/// estate's retained storage and caches it per handle. The Estate's own
/// `DrawerStore` (internal to LocusKit) handles all nine-verb operations and
/// audited dreamed-tunnel writes. The cached store is a separate facade on
/// the same PersistenceKit `Storage` for diary access. Both facades share the
/// underlying actor-isolated storage, so writes are serialised at the
/// `Storage` layer.
public extension GeniusLocusKit {

    /// Append a dream-cycle bracket marker to the estate audit log. Flag-gated
    /// with the encode markers (`MOOTX01_ENCODE_MARKERS=off` disables both —
    /// they are one recording facility). Called by `EstateDreamingSink`'s
    /// lifecycle hooks; the caller supplies one session id per cycle, and
    /// both ends carry it unchanged.
    func appendDreamCycleMarker(
        in handle: EstateHandle,
        phase: DrawerStore.DreamCyclePhase,
        sessionID: String,
        now: Date
    ) async throws {
        guard Self.encodeMarkersEnabled else { return }
        let estate = try estate(for: handle)
        try await estate.appendDreamCycleMarker(
            phase: phase, unitSessionID: sessionID, at: now)
    }
}
