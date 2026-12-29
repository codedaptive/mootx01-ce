// ManagerLaneClient.swift
//
// moot-mgr's client for the daemon's manager lane (S-522, S-527; MOOT_MGR_SPEC
// §17.1). Every setup and connect is a SCRAM-SHA-256 exchange
// (ManagerLaneSCRAM.swift): the daemon proves its verifier with its server
// signature before moot-mgr uses the session or sends any call, and the password
// never crosses the lane. A status pings with the held session token, only on the
// port whose exchange verified it, and runs the exchange when it holds none or the
// ping answers `token_invalid` (S-573); any failed ping clears the token, so the
// status after one that failed otherwise runs the exchange (S-577). The token is held only while no action has
// read another port, or found none, since its exchange began: a move away clears
// it, so a return to the old port proves itself again (M-1, §5.23). A `call`
// (ManagerLaneClient+Call.swift) sends one JSON-RPC method with the held token,
// under the same token and port rules. moot-mgr holds the derived keys and the
// current verified session token in memory for its run, never the password; a
// fresh client holds nothing.
//
// The lane's HTTP framing lives only in `ManagerLaneWire`. The network code is
// only `URLSessionManagerLaneTransport`.
//
// The actor's stored state stays here, as an extension cannot hold stored
// properties; the verbs and the helpers that use it are in the ManagerLaneClient+*.swift
// extensions (the lane lock and stop latch helpers in ManagerLaneClient+Lane.swift).

import Foundation

// MARK: - Client

/// The manager-lane client. Callers see only the user verbs `setUp`, `connect`,
/// `status` (and `setUpCheck`, `connectCheck` and `statusCheck`, the same verbs
/// as keep-alive checks), the automatic `check`, `call` (one JSON-RPC method on
/// the lane, not a user verb), and their outcomes. Each verb and each call runs
/// whole under the lane lock, in the order they began; everything that crosses
/// the lane goes through `ManagerLaneWire` and the transport.
/// At most one exchange per action; a status runs its exchange only when it holds
/// no token or its held token answered `token_invalid`; a held token's ping that
/// fails any other way clears the token and returns the failure. An action that reads the
/// port and finds it changed (a different port, or none) clears the token and
/// starts a new port epoch; a status or exchange whose epoch has moved stores no
/// token, and a status then clears or drops nothing (under the lane lock the epoch
/// never moves within a verb, so these guards always hold).
public actor ManagerLaneClient {
    let portReader: @Sendable () -> UInt16?
    let transport: any ManagerLaneTransport
    let deriveSaltedPassword: @Sendable (String, Data, Int) -> Data?
    let randomBytes: @Sendable (Int) -> [UInt8]
    let laneVerbBegun: @Sendable () -> Void
    var credential: ManagerLaneCredential?
    /// The session token from the last exchange whose server signature checked,
    /// for the credential held (S-573). Memory only; never in an outcome, a log or
    /// a description.
    /// It is bound to the port of the exchange that verified it and is pinged only
    /// there, and it is held only while no action has read another port or found
    /// none since that exchange began: a move away clears it, so a listener the
    /// lane moves to, or back to, gets a fresh exchange, never this token (M-1,
    /// §5.23).
    var token: (value: String, port: UInt16)?
    /// The last port an action read (`.some(nil)`: it found none); `.none` before
    /// the first read.
    var lastPort: UInt16??
    /// Counts the changes of `lastPort`. An action notes it when it reads the port,
    /// and stores a token, or clears or drops anything, only while it is unchanged.
    /// Under the lane lock no other verb runs while one is mid-verb, so each
    /// verb's in-verb epoch checks always find the epoch it noted.
    var portEpoch = 0
    /// The lane lock: true while a verb holds it. Release hands it straight to
    /// the first waiter, so it stays true until no verb waits.
    var laneHeld = false
    var laneWaiters: [CheckedContinuation<Void, Never>] = []
    /// Counts lane events: each verb's and each call's start, and each stop the latch records.
    var laneEvents = 0
    /// The lane event of the last unverified finish failure and that failure's
    /// check, until a user verb that started after it clears it. While set and a
    /// credential is held, the automatic check sends nothing and returns the check.
    var stopLatch: (event: Int, check: ManagerLaneCheck)?

    /// The client nonce is base64 of this many random bytes (§5.6: at least 18).
    static let nonceByteCount = 18
    /// moot-mgr refuses a shorter new password, in Characters of its NFC form (§5.6).
    static let minimumPasswordLength = 12

    /// - Parameters:
    ///   - portReader: The lane's port, or nil when no lane is published. Read on each action that reaches the lane.
    ///   - transport: Sends one request.
    ///   - deriveSaltedPassword: PBKDF2-HMAC-SHA256 (normalized password, salt, iterations).
    ///   - randomBytes: `count` random bytes, for nonces and the setup salt.
    ///   - laneVerbBegun: Told once when each lane verb (setUp, connect, status, the automatic check, and call) begins,
    ///     after it numbers its start and in the same actor turn as it queues for the lane lock; tests use it to
    ///     order concurrent verbs. Production passes nothing.
    init(
        portReader: @escaping @Sendable () -> UInt16? = { ManagerLaneClient.publishedPort() },
        transport: any ManagerLaneTransport = URLSessionManagerLaneTransport(),
        deriveSaltedPassword: @escaping @Sendable (String, Data, Int) -> Data? = {
            ManagerLaneSCRAM.saltedPassword(password: $0, salt: $1, iterations: $2)
        },
        randomBytes: @escaping @Sendable (Int) -> [UInt8] = { ManagerLaneClient.systemRandomBytes($0) },
        laneVerbBegun: @escaping @Sendable () -> Void = {}
    ) {
        self.portReader = portReader
        self.transport = transport
        self.deriveSaltedPassword = deriveSaltedPassword
        self.randomBytes = randomBytes
        self.laneVerbBegun = laneVerbBegun
    }
}
