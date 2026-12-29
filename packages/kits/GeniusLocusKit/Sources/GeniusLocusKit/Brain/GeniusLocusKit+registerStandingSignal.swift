import Foundation
import SubstrateTypes
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import QueueKit

/// The standing-signals API on `GeniusLocusKit`.
///
/// Architecture spec §7.8.5 declares this as four methods on the
/// `Estate` handle. In the MOOTx01 composition shape the surface
/// lives on the `GeniusLocusKit` actor with an `EstateHandle`
/// argument, matching the per-handle dispatch model of the unified
/// verb surface. One scheduler is
/// minted per estate the first time `registerStandingSignal` is
/// invoked against that handle; subsequent calls reuse it.
///
/// Concurrency: the GLK actor isolates the scheduler registry and
/// the dispatcher closure both. The scheduler is itself an actor,
/// so the path is GLK actor → StandingSignalScheduler actor →
/// QueueKit (which has its own internal serialization via
/// `.serializable` transactions on its storage backend). The
/// single-serial-lane decision holds across the full pipeline.
public extension GeniusLocusKit {

    /// Register a custom signal against the addressed estate's
    /// scheduler. Architecture spec §7.8.5:
    /// `registerStandingSignal(spec) -> SignalID`. The first call
    /// against a given `handle` lazily mints the scheduler for that
    /// estate.
    func registerStandingSignal(
        _ spec: SignalSpec,
        in handle: EstateHandle,
        now: Date
    ) async throws -> SignalID {
        _ = try estate(for: handle)
        let scheduler = try await ensureScheduler(for: handle)
        return await scheduler.register(spec, registeredAt: now)
    }
}
