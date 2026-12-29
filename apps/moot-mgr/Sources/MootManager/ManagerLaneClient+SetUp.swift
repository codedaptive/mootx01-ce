// ManagerLaneClient+SetUp.swift
//
// First connect or reset: `setUp` and its body.

import Foundation

extension ManagerLaneClient {
    /// First connect or reset: refuse a short password, send the verifier derived
    /// from it with the setup code, hold the keys once setup answers 204 (and drop
    /// any token held for the old ones), then prove the daemon with one exchange
    /// and ping. That exchange's verified token is held from its verified finish,
    /// cleared if its ping fails, and held only while no other action has read
    /// another port or found none since this one read its port.
    ///
    /// - Parameter reached: Told each step of the exchange and ping (start,
    ///   finish, ping) before its request is sent; the setup request is not a lane
    ///   step and is not reported. `.ping` comes only with a verified token in hand.
    func setUp(code: String, password: String, reached: (ManagerLaneStep) -> Void = { _ in }) async -> ManagerLaneOutcome {
        await userVerb(.setUp(code: code, password: password), reached: reached)
    }

    func setUpBody(code: String, password: String, reached: (ManagerLaneStep) -> Void) async -> ManagerLaneOutcome {
        let normalized = Self.normalize(password)
        guard normalized.count >= Self.minimumPasswordLength else { return failed(.passwordTooShort) }
        do throws(ManagerLaneError) {
            let (port, epoch) = try lanePort()
            let salt = Data(randomBytes(ManagerLaneSCRAM.saltByteCount))
            guard let salted = deriveSaltedPassword(normalized, salt, ManagerLaneSCRAM.iterations) else { throw .unavailable }
            let derived = ManagerLaneCredential(salt: salt, iterations: ManagerLaneSCRAM.iterations, keys: ManagerLaneSCRAM.keys(saltedPassword: salted))
            try await ManagerLaneWire.checkSetup(send(ManagerLaneWire.setupRequest(port: port, code: code, credential: derived)))
            credential = derived
            token = nil
            try await exchangeAndPing(port: port, epoch: epoch, held: derived, reached: reached)
            return .connected
        } catch {
            return failed(error)
        }
    }
}
