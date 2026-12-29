// Cross-platform on purpose: this file sits outside the macOS guard that covers the
// rest of the daemon contract. CommunityDaemonConnectionState and GatewayRuntimeError
// carry versions on every platform, including iOS (embedded-only), so the type they
// name must compile there too. Standard library only.

// MARK: - Semantic version

/// A `MAJOR.MINOR.PATCH` version, compared numerically.
///
/// Spelled out rather than compared as strings: string ordering puts "10.0.0"
/// before "9.0.0", which would silently invert the compatibility range at
/// exactly the moment the daemon crosses a version-number digit boundary.
public struct SemanticVersion: Sendable, Equatable, Comparable {
    public let major: Int
    public let minor: Int
    public let patch: Int

    public init(major: Int, minor: Int, patch: Int) {
        self.major = major
        self.minor = minor
        self.patch = patch
    }

    /// Parse `MAJOR.MINOR.PATCH`, strictly.
    ///
    /// Exactly three non-negative decimal components, no pre-release or build
    /// metadata, no leading zeroes, no leading `v`. A version this client cannot
    /// parse exactly is one it cannot bound, so it is refused rather than
    /// guessed at.
    public init?(_ raw: String) {
        let parts = raw.split(separator: ".", omittingEmptySubsequences: false)
        guard parts.count == 3 else { return nil }
        var values: [Int] = []
        for part in parts {
            guard !part.isEmpty, part.allSatisfy({ $0.isASCII && $0.isNumber }) else { return nil }
            if part.count > 1 && part.first == "0" { return nil }
            guard let value = Int(part) else { return nil }
            values.append(value)
        }
        self.init(major: values[0], minor: values[1], patch: values[2])
    }

    public static func < (lhs: SemanticVersion, rhs: SemanticVersion) -> Bool {
        (lhs.major, lhs.minor, lhs.patch) < (rhs.major, rhs.minor, rhs.patch)
    }
}
