import Foundation
#if canImport(Security)
import Security
#endif

/// The production CSPRNG: `SecRandomCopyBytes`,
/// status-checked and FAIL-CLOSED — a generator that cannot answer returns
/// an empty array, which every consumer treats as a broken security
/// primitive (wrong-count refusals), never as usable randomness.
///
/// This is composition-root material: engines never call it directly; the
/// shell injects `ProductionRandomness.secRandomBytes` as the
/// `ProviderRandomness` of every NON-proof mode. The proof race keeps its
/// deliberately pinnable `UInt8.random` fake — proof/test-only.
public enum ProductionRandomness {
    /// `count` cryptographically random bytes, or `[]` when the system
    /// generator fails (fail-closed).
    public static func secRandomBytes(_ count: Int) -> [UInt8] {
        guard count > 0 else { return [] }
        #if canImport(Security)
        var bytes = [UInt8](repeating: 0, count: count)
        guard SecRandomCopyBytes(kSecRandomDefault, count, &bytes) == errSecSuccess else {
            return []
        }
        return bytes
        #else
        // No Security framework: there is no production randomness to offer.
        return []
        #endif
    }
}
