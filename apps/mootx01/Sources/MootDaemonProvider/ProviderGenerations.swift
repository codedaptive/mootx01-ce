// Wire encoding for every generation is a DECIMAL STRING (ARIA_MCP_SPEC
// 1.40.0: a JSON number cannot carry UInt64 exactly).

/// The three monotonic provider counters.
public struct ProviderGenerations: Sendable, Equatable {

    /// Bumped by explicit credential rotation; revokes every session and
    /// lease derived under the previous root.
    public var credential: UInt64
    /// Bumped by every provider activation and every handover, so a stale
    /// provider claim is detectable across restarts.
    public var provider: UInt64
    /// Bumped by every descriptor publication, so a stale descriptor cannot
    /// replay as current.
    public var descriptor: UInt64

    public init(credential: UInt64, provider: UInt64, descriptor: UInt64) {
        self.credential = credential
        self.provider = provider
        self.descriptor = descriptor
    }

    /// The canonical decimal-string wire spelling of one counter.
    public static func wireEncode(_ value: UInt64) -> String { String(value) }

    /// A copy with the credential counter advanced by one.
    /// - Throws: `.generationFault(.overflow)` at `UInt64.max` — a counter
    ///   that cannot advance refuses rather than wraps, because a wrapped
    ///   counter would make every stale credential look fresh.
    public func bumpedCredential() throws -> ProviderGenerations {
        guard credential != UInt64.max else { throw DaemonProviderError.generationFault(.overflow) }
        return ProviderGenerations(credential: credential + 1, provider: provider, descriptor: descriptor)
    }

    /// A copy with the provider counter advanced by one. Same overflow rule.
    public func bumpedProvider() throws -> ProviderGenerations {
        guard provider != UInt64.max else { throw DaemonProviderError.generationFault(.overflow) }
        return ProviderGenerations(credential: credential, provider: provider + 1, descriptor: descriptor)
    }

    /// A copy with the descriptor counter advanced by one. Same overflow rule.
    public func bumpedDescriptor() throws -> ProviderGenerations {
        guard descriptor != UInt64.max else { throw DaemonProviderError.generationFault(.overflow) }
        return ProviderGenerations(credential: credential, provider: provider, descriptor: descriptor + 1)
    }

    /// Parse the canonical decimal spelling: digits only, no sign, no
    /// leading zero (except "0" itself), no overflow.
    public static func wireDecode(_ raw: String) -> UInt64? {
        guard !raw.isEmpty, raw.allSatisfy({ $0.isASCII && $0.isNumber }) else { return nil }
        if raw.count > 1 && raw.first == "0" { return nil }
        return UInt64(raw)
    }
}
