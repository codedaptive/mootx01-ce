import GeniusLocusKit

extension UpgradeCommand {
    /// Report the posture conflict and preserve it as a refusal that a retry cannot clear.
    static func refusePosture(_ mismatch: EstateOpenPosture.PostureMismatch) -> StepRefusal {
        print(postureRefusalLine(mismatch))
        return .postureRefused(mismatch)
    }
}
