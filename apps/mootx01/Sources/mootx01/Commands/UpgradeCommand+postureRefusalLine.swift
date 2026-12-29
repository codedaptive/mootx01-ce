import GeniusLocusKit

extension UpgradeCommand {
    /// Add no upgrade advice because upgrade is already running.
    static func postureRefusalLine(_ mismatch: EstateOpenPosture.PostureMismatch) -> String {
        "mootx01 upgrade: estate posture refused: " + mismatch.description
    }
}
