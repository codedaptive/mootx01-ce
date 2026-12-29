// Why a drain-event wait in the Corpus drain tests ended without its event, thrown by
// awaitDrainEvent, queueTerminalEvents and awaitTerminalJobs.
import Foundation

enum DrainEventWaitError: Error {
    case watchdogExpired
    case eventStreamEnded
    /// The queue's backend is not a PersistenceKitBackend, so it has no row events to observe.
    case backendNotPersistenceKit
}
