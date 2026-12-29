import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import LocusKit
import PersistenceKit
import PersistenceKitInMemory

/// The multi-estate coordinator surface on `GeniusLocusKit`.
///
/// Open admits an estate into the kit's registry by composing
/// `LocusKit.Estate.open` over a caller-supplied storage backend, then
/// issuing an `EstateHandle` that the caller uses to address that
/// estate from then on. Close removes the entry; list reports what is
/// currently open; `estate(for:)` reaches the live `LocusKit.Estate`
/// actor for a handle so callers can issue verbs through the LocusKit
/// surface.
///
/// Estates are isolated by design. A write into estate A through its
/// handle is invisible to estate B because each estate has its own
/// `Storage` instance with its own SQLite file; the coordinator never
/// shares storage across estates and the registry is keyed by handle
/// so cross-estate lookups are impossible by construction.
///
/// Declared as extensions on `GeniusLocusKit` (the actor lives in
/// `GeniusLocusKit.swift`): this file, GeniusLocusKit+open.swift and
/// GeniusLocusKit+close.swift own the coordinator surface while the actor
/// type and registry stay in their own file. The extensions reach the
/// actor's package-level `registry` property.
public extension GeniusLocusKit {

    // MARK: - estate(for:)

    /// Resolve the live `LocusKit.Estate` actor inside the composition layer.
    ///
    /// GLK's implementation uses this routing helper behind its public verbs.
    /// Consumers outside the package address an estate through those verbs and
    /// handle-scoped reads; they cannot obtain the underlying estate actor.
    ///
    /// - Throws: `.estateNotOpen` if the handle is not in the registry.
    package func estate(for handle: EstateHandle) throws -> LocusKit.Estate {
        guard let estate = registry[handle] else {
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
        return estate
    }
}
