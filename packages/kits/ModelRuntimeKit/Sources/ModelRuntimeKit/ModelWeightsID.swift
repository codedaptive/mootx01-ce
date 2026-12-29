import Foundation

/// A model package's weights ID: `<name>@<sha256>`. It names the exact
/// weights a release carries, digest included, so a later release with
/// other weights is told apart from the one installed. The name is 1...200
/// characters of `A-Z a-z 0-9 . _ - / +`; the digest is 64 lowercase hex characters.
public enum ModelWeightsID {
    /// Whether `value` is a well-formed weights ID.
    public static func isValid(_ value: String) -> Bool {
        guard let at = value.lastIndex(of: "@") else { return false }
        let name = value[..<at], digest = value[value.index(after: at)...]
        guard (1...200).contains(name.count),
              name.unicodeScalars.allSatisfy({ allowedNameScalar($0) }) else { return false }
        return digest.count == 64 && digest.utf8.allSatisfy { (48...57).contains($0) || (97...102).contains($0) }
    }

    private static func allowedNameScalar(_ scalar: Unicode.Scalar) -> Bool {
        switch scalar {
        case "A"..."Z", "a"..."z", "0"..."9", ".", "_", "-", "/", "+": return true
        default: return false
        }
    }
}
