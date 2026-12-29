import Foundation
import GeniusLocusKit

/// The one writer of sensitivity read-under-grant audit rows in this kit.
/// A drawer id that is not a UUID throws `MalformedDrawerID` before
/// GeniusLocusKit is called, since GeniusLocusKit records nothing for such an
/// id and returns normally; a GeniusLocusKit error is thrown as it comes. The
/// caller treats either as a failed audit.
struct ReadUnderGrantWriter: Sendable {
    let kit: GeniusLocusKit
    let handle: EstateHandle
    let now: Date

    /// The drawer id a write refused because it is not a UUID.
    struct MalformedDrawerID: Error, Equatable {
        let drawerID: String
    }

    func write(_ candidate: ReadUnderGrantCandidate) async throws {
        guard UUID(uuidString: candidate.id) != nil else { throw MalformedDrawerID(drawerID: candidate.id) }
        try await kit.recordSensitivityReadUnderGrant(handle, tier: candidate.sensitivity, drawerID: candidate.id, now: now)
    }
}
