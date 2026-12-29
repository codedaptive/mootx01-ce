// ManagerLaneClient+Connect.swift
//
// Connect with the password: `connect` and its body.

import Foundation

extension ManagerLaneClient {
    /// Connect with the password: the keys are derived with the daemon's salt and
    /// count. The keys and the exchange's token (bound to this port) are held only
    /// once the daemon's signature checks and the ping with that token answers; the
    /// token only if no other action has read another port or found none since this
    /// one read its port. Any failure holds nothing new, and a credential and token
    /// held from before follow `failed(_:)`.
    ///
    /// - Parameter reached: Told each step (start, finish, ping) before its request
    ///   is sent. `.ping` comes only with a verified token in hand.
    func connect(password: String, reached: (ManagerLaneStep) -> Void = { _ in }) async -> ManagerLaneOutcome {
        await userVerb(.connect(password: password), reached: reached)
    }

    func connectBody(password: String, reached: (ManagerLaneStep) -> Void) async -> ManagerLaneOutcome {
        do throws(ManagerLaneError) {
            let (port, epoch) = try lanePort()
            reached(.start)
            let started = try await start(port: port)
            let serverFirst = started.serverFirst
            guard let salted = deriveSaltedPassword(Self.normalize(password), serverFirst.salt, serverFirst.iterations) else {
                throw .unavailable
            }
            let keys = ManagerLaneSCRAM.keys(saltedPassword: salted)
            reached(.finish)
            let fresh = try await finish(port: port, started: started, keys: keys)
            reached(.ping)
            try await ping(port: port, token: fresh)
            credential = ManagerLaneCredential(salt: serverFirst.salt, iterations: serverFirst.iterations, keys: keys)
            if portEpoch == epoch { token = (fresh, port) }
            return .connected
        } catch {
            return failed(error)
        }
    }
}
