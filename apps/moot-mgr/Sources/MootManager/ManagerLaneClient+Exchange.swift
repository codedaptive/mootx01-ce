// ManagerLaneClient+Exchange.swift
//
// The port read, the exchange, ping and send steps the verbs share, and the
// setUp and connect failure rule.

import Foundation

extension ManagerLaneClient {
    typealias Started = (exchange: String, serverFirst: ManagerLaneSCRAM.ServerFirst, clientFirstBare: String)

    /// Apply the credential rules to a `setUp` or `connect` failure:
    /// `dropsCredential` drops whatever credential and token are held; every other
    /// failure keeps both. `status` applies its own rule (see there).
    func failed(_ error: ManagerLaneError) -> ManagerLaneOutcome {
        if error.dropsCredential {
            credential = nil
            token = nil
        }
        return .failed(error)
    }

    /// Read the lane's port and return it with the epoch the action notes. A read
    /// that differs from the last one (another port, or none) clears the token and
    /// starts a new epoch, before a missing port throws.
    func lanePort() throws(ManagerLaneError) -> (port: UInt16, epoch: Int) {
        let read = portReader()
        if read != lastPort {
            lastPort = read
            portEpoch += 1
            token = nil
        }
        guard let read else { throw .laneNotRunning }
        return (read, portEpoch)
    }

    /// One exchange with held keys (`exchange`), then a ping with its token. Any
    /// failed ping on that token clears it, if it is still the token held and the
    /// epoch is still `epoch`, and the failure is returned with no retry. On any
    /// failure the caller applies its credential rule (`failed(_:)` in `setUp`,
    /// its own in `status`).
    func exchangeAndPing(
        port: UInt16, epoch: Int, held: ManagerLaneCredential, reached: (ManagerLaneStep) -> Void = { _ in }
    ) async throws(ManagerLaneError) {
        let fresh = try await exchange(port: port, epoch: epoch, held: held, reached: reached)
        reached(.ping)
        do throws(ManagerLaneError) {
            try await ping(port: port, token: fresh)
        } catch {
            if portEpoch == epoch && token?.value == fresh && token?.port == port { token = nil }
            throw error
        }
    }

    /// One exchange with held keys; returns its token. A daemon whose verifier
    /// salt or count differs is not the one the keys were derived for: no proof is
    /// sent. The token is held, bound to `port`, only once its server signature
    /// checks, only while `held` is still the credential, and only while the port
    /// epoch is still `epoch`; a finish that fails or does not verify holds no new
    /// token (M-1). If the epoch moved during the exchange, its token is neither
    /// held nor returned and the exchange fails `unreachable`: the listener it
    /// reached is no longer the one the lane last named. The caller applies its
    /// credential rule on any failure.
    ///
    /// - Parameter reached: Told `.start` and `.finish` before each request is sent.
    func exchange(
        port: UInt16, epoch: Int, held: ManagerLaneCredential, reached: (ManagerLaneStep) -> Void
    ) async throws(ManagerLaneError) -> String {
        reached(.start)
        let started = try await start(port: port)
        guard started.serverFirst.salt == held.salt, started.serverFirst.iterations == held.iterations else {
            throw .credentialStale
        }
        reached(.finish)
        let fresh = try await finish(port: port, started: started, keys: held.keys)
        guard portEpoch == epoch else { throw .unreachable }
        if credential == held { token = (fresh, port) }
        return fresh
    }

    /// Start an exchange and check the server-first message, policy included,
    /// before any proof is computed.
    func start(port: UInt16) async throws(ManagerLaneError) -> Started {
        let nonce = Data(randomBytes(Self.nonceByteCount)).base64EncodedString()
        let bare = ManagerLaneSCRAM.clientFirstBare(nonce: nonce)
        let reply = try await ManagerLaneWire.parseStart(send(ManagerLaneWire.startRequest(port: port, clientFirst: ManagerLaneSCRAM.gs2Header + bare)))
        let serverFirst = try ManagerLaneSCRAM.parseServerFirst(reply.serverFirst, clientNonce: nonce)
        try ManagerLaneSCRAM.checkPolicy(serverFirst)
        return (reply.exchange, serverFirst, bare)
    }

    /// Send the proof and verify the daemon's signature; return the exchange's
    /// token. Holds nothing: the caller decides when the credential is held.
    func finish(port: UInt16, started: Started, keys: ManagerLaneKeys) async throws(ManagerLaneError) -> String {
        let clientFinal = ManagerLaneSCRAM.clientFinal(keys: keys, clientFirstBare: started.clientFirstBare, serverFirst: started.serverFirst)
        let finished = try await ManagerLaneWire.parseFinish(send(ManagerLaneWire.finishRequest(port: port, exchange: started.exchange, clientFinal: clientFinal.message)))
        try ManagerLaneSCRAM.verifyServerFinal(finished.serverFinal, expected: clientFinal.serverSignature)
        return finished.token
    }

    func ping(port: UInt16, token: String) async throws(ManagerLaneError) {
        try await ManagerLaneWire.checkPing(send(ManagerLaneWire.pingRequest(port: port, token: token)))
    }

    func send(_ request: ManagerLaneHTTPRequest) async throws(ManagerLaneError) -> ManagerLaneHTTPResponse {
        do {
            return try await transport.send(request)
        } catch is ManagerLaneReplyCap.TooLarge {
            throw .badResponse
        } catch {
            throw .unreachable
        }
    }

    /// The lane's Normalize(password): the NFC form (§5.6), not SASLprep.
    static func normalize(_ password: String) -> String {
        password.precomposedStringWithCanonicalMapping
    }
}
