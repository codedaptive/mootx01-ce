import Foundation
import Testing
@testable import MootDaemonProvider

// MARK: - The twelve arbiter states and the deterministic winner rule

let ownerInstance = UUID(uuidString: "CCCCCCCC-0000-0000-0000-000000000003")!
let ownerEstate = UUID(uuidString: "AAAAAAAA-0000-0000-0000-000000000001")!

func liveOwner(
    kind: ProviderKind = .direct,
    version: String = "1.0.18",
    authentication: AuthenticationObservation = .authenticated,
    compatibility: ContractCompatibility = .compatible,
    liveness: ProcessLiveness = .live
) -> LockClaim {
    LockClaim(
        kind: kind, instance: ownerInstance, estate: ownerEstate, version: version,
        authentication: authentication, compatibility: compatibility, liveness: liveness
    )
}
