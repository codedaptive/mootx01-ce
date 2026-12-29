import Foundation
import GeniusLocusKit
import OSLog

extension PalacePump {
    // MARK: - Full run (drawers-only NoteIR path)

    /// Run the whole pump for one estate: drift gate → project the estate to
    /// `[NoteIR]` → enqueue → paced drain with round-trip verification.
    ///
    /// - Parameters:
    ///   - handle: the estate to pump.
    ///   - kit: the open `GeniusLocusKit` whose estate is read.
    ///   - scope: which drawers to project. Defaults to `.exportable`; broader
    ///     scopes are explicit opt-ins. Secret-tier drawers are withheld under
    ///     every scope by ``DrawerMapping/export(kit:handle:now:scope:)`` after
    ///     its recall, and counted in the result.
    ///   - now: the caller's instant for the projection's recall frames. It
    ///     shadows the pump's stored clock, which this call does not read for
    ///     the projection; the stored clock still stamps the enqueued jobs'
    ///     HLC (``enqueue(notes:)``). Parity: Rust `PalacePump::run` takes
    ///     `now_millis` last, as Swift takes `now`.
    /// - Returns: the run result (per-item outcomes + withheld-secret count).
    /// - Throws: ``PalacePumpError/driftDetected`` if the surface moved
    ///   (nothing is written), ``PalacePumpError/counterExhausted(_:)`` if a
    ///   job cannot be stamped (nothing is written to MemPalace; jobs enqueued
    ///   before it stay queued), or a transport error.
    public func run(
        estate handle: EstateHandle,
        kit: GeniusLocusKit,
        scope: VaultExportScope = .exportable,
        now: Date
    ) async throws -> PalacePumpResult {
        // Refuse to write against a drifted surface.
        try await checkDrift()

        // Project the whole data model to NoteIR via the existing mapping.
        let mapping = DrawerMapping()
        let projection = try await mapping.export(kit: kit, handle: handle, now: now, scope: scope)

        _ = try await enqueue(notes: projection.notes)
        let items = try await drain()

        Self.log.info("pump complete: \(items.count, privacy: .public) items, \(items.filter { $0.verified }.count, privacy: .public) verified, \(items.filter { $0.drawerID == nil }.count, privacy: .public) failed")
        return PalacePumpResult(items: items, withheldSecretTier: projection.excludedSecretTier)
    }
}
