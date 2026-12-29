import Foundation
import MootProductIdentity
import OSLog
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
import LocusKit

/// Routing surface the scheduler calls back into. Implemented for
/// `GeniusLocusKit` by `SchedulerDispatcher` (SchedulerDispatcher.swift). The indirection keeps the
/// scheduler unit-testable against a mock dispatcher and keeps the
/// dependency direction "scheduler → GLK actor" through a value
/// instead of a back-reference, which lets the scheduler exist as a
/// standalone actor.
public protocol SignalDispatcher: Sendable {
    /// Route a propose emission. `now` is the drain's instant
    /// (`drainAll(now:)`); it stamps the proposal's `filedAt`.
    func dispatchPropose(handle: EstateHandle, frame: ProposeFrame, now: Date) async throws
    /// Route an associate emission. `now` is the drain's instant
    /// (`drainAll(now:)`); it stamps the association's `filedAt`.
    func dispatchAssociate(handle: EstateHandle, frame: AssociateFrame, now: Date) async throws
}
