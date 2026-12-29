// ManagerLaneGate.swift
//
// The manager lane's gate: the setup window that stores a SCRAM-SHA-256 verifier, the
// two-step exchange that proves the password without sending it, and the session tokens
// every later request presents. The gate never sees the password. Nothing here logs or
// writes a setup code, nonce, proof, key or token; tokens are kept only as their SHA-256.
// This file holds the gate's state and the helpers its extensions share; the setup
// window is in ManagerLaneGate+Setup.swift, the exchange in ManagerLaneGate+Exchange.swift
// and the tokens in ManagerLaneGate+Token.swift.

import Foundation

/// Holds the setup window, the open exchanges, the live tokens and the throttle. One
/// throttle covers setup codes and client proofs.
public actor ManagerLaneGate {
    /// An exchange lapses 30 seconds after `startExchange`.
    public static let exchangeLifetimeSeconds: TimeInterval = 30
    /// At most 16 open exchanges; a 17th drops the oldest.
    public static let maximumOpenExchanges = 16
    /// A token expires 1800 seconds (30 minutes) after its last use.
    public static let tokenIdleSeconds: TimeInterval = 1800
    /// A token expires 43,200 seconds (12 hours) after it was issued, however often used.
    public static let tokenLifetimeSeconds: TimeInterval = 43_200
    /// At most 8 live tokens; a 9th drops the oldest.
    public static let maximumLiveTokens = 8
    /// The client nonce is base64 of at least 18 bytes.
    public static let clientNonceMinimumBytes = 18
    /// The server appends base64 of 18 random bytes to the client nonce.
    public static let serverNonceBytes = 18
    /// An exchange id is 16 random bytes.
    static let exchangeIDBytes = 16
    /// A token is 32 random bytes.
    static let tokenBytes = 32

    struct SetupWindow {
        let code: String
        let openedAt: Date
        var wrongCodes = 0
    }

    struct Exchange {
        let id: String
        /// `n=,r=<client nonce>`.
        let clientFirstBare: String
        let serverFirst: String
        /// The client nonce followed by the server nonce.
        let nonce: String
        let verifier: ManagerLaneVerifier
        let expiresAt: Date
    }

    struct Token {
        /// SHA-256 of the token's UTF-8; the token itself is never kept.
        let hash: Data
        let issuedAt: Date
        var lastUsed: Date
    }

    let store: any ManagerLaneVerifierStore
    let iterations: Int
    let clock: @Sendable () -> Date
    let randomBytes: @Sendable (Int) -> [UInt8]
    var window: SetupWindow?
    var throttle = ManagerLaneThrottle()
    /// Oldest first.
    var exchanges: [Exchange] = []
    /// Oldest first.
    var tokens: [Token] = []
    /// Counts successful sets, so a `startExchange` whose store load spanned a set can
    /// tell that the verifier it loaded may be the replaced one.
    var generation = 0

    /// - Parameters:
    ///   - iterations: The one PBKDF2 count the gate accepts at setup and advertises in
    ///     `serverFirst`.
    ///   - randomBytes: Returns that many random bytes, or fewer (empty included) when
    ///     randomness is unavailable; a short draw refuses with `.unavailable`.
    public init(
        store: any ManagerLaneVerifierStore,
        iterations: Int = ManagerLaneKDF.productionIterations,
        clock: @escaping @Sendable () -> Date = { Date() },
        randomBytes: @escaping @Sendable (Int) -> [UInt8]
    ) {
        self.store = store
        self.iterations = iterations
        self.clock = clock
        self.randomBytes = randomBytes
    }

    /// Exactly `count` random bytes, or `.unavailable` on a short draw.
    func draw(_ count: Int) throws -> Data {
        let bytes = randomBytes(count)
        guard bytes.count >= count else { throw ManagerLaneRefusal.unavailable }
        return Data(bytes.prefix(count))
    }

    func refuseIfThrottled(now: Date) throws {
        guard let left = throttle.retryAfter(now: now) else { return }
        // `left` is at most maxLockoutSeconds, so the conversion cannot trap.
        throw ManagerLaneRefusal.throttled(
            retryAfterSeconds: max(1, Int(min(left, ManagerLaneThrottle.maxLockoutSeconds).rounded(.up))))
    }

    /// `.unavailable` when the platform has no SCRAM primitives.
    static func requirePrimitives() throws {
        guard ManagerLaneSCRAM.sha256(Data()) != nil else { throw ManagerLaneRefusal.unavailable }
    }

    /// Base64url without padding (RFC 4648 § 5).
    static func base64URL(_ data: Data) -> String {
        data.base64EncodedString()
            .replacingOccurrences(of: "+", with: "-")
            .replacingOccurrences(of: "/", with: "_")
            .replacingOccurrences(of: "=", with: "")
    }
}
