import Foundation
import SubstrateTypes
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import QueueKit

/// Default dispatcher: routes `propose` and `associate` emissions
/// through the GLK actor's verb surface. The scheduler holds a typed
/// reference so the dispatch is a single call-site whose contract is
/// checked at compile time.
///
/// The scheduler records `VerbError.notSupportedByEstate` as
/// `routedButVerbStubbed` for verbs that remain stubbed (e.g.,
/// `mutate` state-axis kinds). This dispatcher needs no change as
/// verb bodies are completed.
internal struct SchedulerDispatcher: SignalDispatcher {
    /// The owning GLK actor, held as a strong reference.
    let kit: GeniusLocusKit

    func dispatchPropose(handle: EstateHandle, frame: ProposeFrame, now: Date) async throws {
        try await kit.propose(handle, frame, now: now)
    }

    func dispatchAssociate(handle: EstateHandle, frame: AssociateFrame, now: Date) async throws {
        try await kit.associate(handle, frame, now: now)
    }
}
