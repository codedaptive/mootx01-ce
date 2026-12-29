#if canImport(Security)
import GeniusLocusKit

public enum RequestedPosture {
    public static func failureLine(command: String, _ error: any Error, otherwise: String) -> String {
        guard let mismatch = error as? EstateOpenPosture.PostureMismatch else { return otherwise }
        return refusalLine(command: command, mismatch)
    }

    public static func refusalLine(command: String, _ mismatch: EstateOpenPosture.PostureMismatch) -> String {
        let line = "mootx01 \(command): estate posture refused: \(mismatch.description)"
        guard mismatch == .plaintextRequestedOnNonPlaintextFile else { return line }
        return line + " If the estate is encrypted, run `mootx01 upgrade` to record its encrypted posture."
    }
}
#endif
