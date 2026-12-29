import AriaMCPWire
import Foundation
import GeniusLocusKit
import NeuronKit

/// Typed seam for `moot_dream`.  Selected-surface admission owns the
/// caller, selected estate, and clock; this seam neither invokes a v1 runner
/// nor infers a scheduler state from a completed lower-engine receipt.
public enum AriaV2Dream {
    public static let toolName = "moot_dream"

    /// Mints the dream session id for one `moot_dream` call: a random UUID in
    /// lowercase hyphenated form (36 characters, hyphens at 8, 13, 18, 23).
    ///
    /// The access surface mints the id once per request, at admission, so
    /// every marker of that call's cycle carries the same id and NeuronKit
    /// never invents one. The form is lowercase, so the Swift id has the same
    /// form as the Rust `Uuid::hyphenated()` text.
    /// Randomness here is deliberate: the id names a session, it is not a
    /// computed value, so it is not subject to replay determinism.
    static func mintSessionID() -> String {
        UUID().uuidString.lowercased()
    }
}
