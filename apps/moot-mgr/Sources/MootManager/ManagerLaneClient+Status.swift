// ManagerLaneClient+Status.swift
//
// The status verb, the automatic check, and the status body.

import Foundation

extension ManagerLaneClient {
    /// It takes the lane lock before anything else, so a status with no
    /// credential still counts as a user verb for the stop latch. With no
    /// credential it asks for the password, reading no port and sending
    /// nothing. Reading a port other than the last one read, or none, clears the
    /// token. With a token held for the lane's current port it pings with it there
    /// (S-573), and keeps it only when the ping succeeds. Any ping failure clears
    /// that token, if it is still the one held and no action has read another
    /// port or found none since this one read its port (S-577). A 401
    /// `token_invalid` then runs exactly one exchange; every other ping failure is
    /// returned, and the next status runs the exchange. With no token: the exchange with the held keys on the current port, then a
    /// ping with its token; nothing carries a token to a port before the daemon
    /// there has proved itself with its signature (M-1, §5.23). A failure that
    /// `dropsCredential` drops the credential and token only while the credential
    /// is still the one this status used and the port epoch has not moved. Every
    /// other failure keeps the keys.
    ///
    /// - Parameter reached: Told each step (start, finish, ping) before its request
    ///   is sent. `.ping` comes only with a verified token in hand.
    func status(reached: (ManagerLaneStep) -> Void = { _ in }) async -> ManagerLaneOutcome {
        await userVerb(.status, reached: reached)
    }

    /// The automatic check (S-555): one status under the lane lock. While the
    /// stop latch is set and a credential is held, it reads no port, sends
    /// nothing and returns the latched failure, which the keep-alive policy
    /// stops on; with no credential the status sends nothing anyway. It never
    /// clears the latch.
    func check() async -> ManagerLaneCheck {
        _ = await enterLane()
        defer { leaveLane() }
        if let latch = stopLatch, credential != nil { return latch.check }
        return await runVerb(.status, reached: { _ in })
    }

    func statusBody(reached: (ManagerLaneStep) -> Void) async -> ManagerLaneOutcome {
        guard let held = credential else { return .needsPassword }
        var epoch = portEpoch
        do throws(ManagerLaneError) {
            let port: UInt16
            (port, epoch) = try lanePort()
            if let used = token, used.port == port {
                reached(.ping)
                do throws(ManagerLaneError) {
                    try await ping(port: port, token: used.value)
                    return .connected
                } catch {
                    if portEpoch == epoch && token?.value == used.value && token?.port == used.port { token = nil }
                    guard error == .refused(status: 401, code: "token_invalid") else { throw error }
                }
            }
            try await exchangeAndPing(port: port, epoch: epoch, held: held, reached: reached)
            return .connected
        } catch {
            if error.dropsCredential && credential == held && portEpoch == epoch {
                credential = nil
                token = nil
            }
            return .failed(error)
        }
    }
}
