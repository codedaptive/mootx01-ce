// ManagerLaneGate+Setup.swift
//
// The gate's setup window: opening it and storing a verifier through it. The code is
// held in memory only; nothing here logs or writes it.

import Foundation

extension ManagerLaneGate {
    /// Opens a setup window, replacing any open one, and returns its code:
    /// `codeLength` characters, each `codeAlphabet[byte % 32]` of one random byte.
    /// The code is held in memory only.
    public func openSetupWindow() throws -> String {
        let bytes = randomBytes(ManagerLaneSetupPolicy.codeLength)
        guard bytes.count >= ManagerLaneSetupPolicy.codeLength else { throw ManagerLaneRefusal.unavailable }
        let alphabet = Array(ManagerLaneSetupPolicy.codeAlphabet)
        let code = String(bytes.prefix(ManagerLaneSetupPolicy.codeLength).map { alphabet[Int($0) % alphabet.count] })
        window = SetupWindow(code: code, openedAt: clock())
        return code
    }

    /// Stores a verifier through the open setup window (first set and reset).
    ///
    /// Checks in order: a lockout refuses `.throttled`, uncounted; unavailable SCRAM
    /// primitives refuse `.unavailable`, uncounted; no open, unexpired window refuses
    /// `.noSetupWindow`, counted; a nil or wrong code refuses `.setupCodeWrong`, counted,
    /// and the window's `maxWrongCodes`th wrong code closes it; an iteration count other
    /// than the gate's, a salt that is not 16 bytes or a key that is not 32 bytes refuses
    /// `.verifierMalformed`, uncounted, leaving the window open. Then the window closes
    /// and the verifier is saved; a store error is rethrown and the code is used up, so
    /// the owner opens a new window. After the save every token and open exchange is
    /// dropped, the generation advances, and the throttle resets.
    public func setVerifier(code: String?, salt: Data, iterations: Int, storedKey: Data, serverKey: Data) async throws {
        let now = clock()
        try refuseIfThrottled(now: now)
        try Self.requirePrimitives()
        try checkSetupCode(code, now: now)
        guard iterations == self.iterations,
              salt.count == ManagerLaneKDF.saltByteCount,
              storedKey.count == ManagerLaneKDF.keyByteCount,
              serverKey.count == ManagerLaneKDF.keyByteCount
        else { throw ManagerLaneRefusal.verifierMalformed }
        // Closed before the save: the actor re-enters at the await, and an open window
        // would let two concurrent sets both use one code.
        window = nil
        try await store.save(ManagerLaneVerifier(
            algorithm: ManagerLaneKDF.algorithm, iterations: iterations, salt: salt,
            storedKey: storedKey, serverKey: serverKey))
        tokens.removeAll()
        exchanges.removeAll()
        generation += 1
        throttle.recordSuccess()
    }

    /// No open, unexpired window refuses `.noSetupWindow`; a nil or wrong code refuses
    /// `.setupCodeWrong`. Both are counted.
    private func checkSetupCode(_ code: String?, now: Date) throws {
        guard var open = window, now < open.openedAt.addingTimeInterval(ManagerLaneSetupPolicy.windowSeconds) else {
            window = nil
            throttle.recordFailure(now: now)
            throw ManagerLaneRefusal.noSetupWindow
        }
        guard let code, ManagerLaneConstantTime.equal(Array(code.utf8), Array(open.code.utf8)) else {
            open.wrongCodes += 1
            window = open.wrongCodes >= ManagerLaneSetupPolicy.maxWrongCodes ? nil : open
            throttle.recordFailure(now: now)
            throw ManagerLaneRefusal.setupCodeWrong
        }
    }
}
