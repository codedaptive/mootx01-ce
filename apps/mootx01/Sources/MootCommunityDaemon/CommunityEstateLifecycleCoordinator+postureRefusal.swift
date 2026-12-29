import GeniusLocusKit
import MootProductIdentity
import OSLog
import ServingLib

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootCommunityDaemon.EstateLifecycle")

extension CommunityEstateLifecycleCoordinator {
    static func postureRefusal(for error: any Error) -> [String: JSONValue]? {
        guard let mismatch = error as? EstateOpenPosture.PostureMismatch else { return nil }
        log.error("\(mismatch.description, privacy: .public)")
        return LifecycleStateBuilder.blocked(reason: "posture-mismatch")
    }
}
