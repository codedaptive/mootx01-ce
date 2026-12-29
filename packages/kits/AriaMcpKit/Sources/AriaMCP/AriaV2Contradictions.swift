import Foundation
import CryptoKit

/// Typed v2 contradiction hunt and selected-candidate custody.
///
/// Hunts retain caller-bound analysis references; proposals persist only the
/// selected candidates through GeniusLocusKit's selected-conflict API.
public enum AriaV2Contradictions {
    public static let huntToolName = "moot_hunt_contradictions"
    public static let proposeToolName = "moot_propose_contradictions"
    public static let analysisLifetime: TimeInterval = 10 * 60
    public static let maximumCandidates = 1_000
    // Bound candidate discovery separately from the requested result count.
    public static let maximumProbeMemories = 1_000

    /// Prefix the lowercase SHA-256 of the UTF-8 reference, NUL, and UTF-8 candidate ID
    /// with `aria-v2:`. This must match Rust's `replay_identity` byte for byte;
    /// both ports check `Tests/Conformance/aria_v2_contradiction_replay_identity.json`.
    static func replayIdentity(analysisReference: String, candidateID: String) -> String {
        var material = Data(analysisReference.utf8)
        // Separate the opaque parts so shifting a character across their boundary changes the identity.
        material.append(0)
        material.append(contentsOf: candidateID.utf8)
        return "aria-v2:" + SHA256.hash(data: material).map { String(format: "%02x", $0) }.joined()
    }
}
