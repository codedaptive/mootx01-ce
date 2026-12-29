import Foundation

/// The selected public v2 lane has one immutable caller, policy, and default
/// estate for the lifetime of a dispatcher session.  The authorization
/// generation is derived only from those immutable fields, so grants, clocks,
/// and pagination calls cannot change it under an active cursor.
struct DispatcherV2MemoryListAuthorizationAuthority: AriaV2MemoryListAuthorizationAuthority {
    let state: AriaV2MemoryListAuthorizationState

    init(estateID: UUID, callerID: String) {
        let canonicalEstateID = AriaV2ArgumentDecoder.canonicalUUID(estateID)
        let contextID = "selected-v2-public"
        let policyVersion = "aria-v2-memory-list-public-v1"
        self.state = .init(
            estateID: estateID,
            callerID: callerID,
            contextID: contextID,
            policyVersion: policyVersion,
            generation: "v1:\(canonicalEstateID):\(callerID.utf8.count):\(callerID)"
        )
    }

    func authorizeMemoryList(
        estateID: UUID,
        authorization: AriaV2MemoryListAuthorization
    ) async throws -> AriaV2MemoryListAuthorizationState {
        guard estateID == state.estateID,
              authorization.callerID == state.callerID,
              authorization.contextID == state.contextID,
              authorization.policyVersion == state.policyVersion else {
            throw AriaV2MemoryListProductionSnapshotError.authorizationMismatch
        }
        return state
    }
}
