// ManagerLaneClient+Call.swift
//
// One JSON-RPC method on the manager lane, sent with the session token from a
// verified exchange (MOOT_MGR_SPEC §17.1). It runs whole under the lane lock but
// is not a user verb: it never clears the stop latch, and while the latch is set
// it sends nothing. It logs nothing and holds no password.

import Foundation

extension ManagerLaneClient {
    /// Send `method` (with `params` when non-nil) and return the JSON text of the
    /// reply's `result`.
    ///
    /// With no credential it asks for the password; with the stop latch set it
    /// returns the latched failure; neither reads the port nor sends anything. A
    /// token held for the lane's current port is used first; a 401
    /// `token_invalid` on it runs one exchange and sends the method once more with
    /// the new token. With no token held, one exchange comes first. At most one
    /// exchange and two sends per call. Every answer other than a 200 JSON-RPC
    /// result or error clears the token it used (S-577). An exchange failure
    /// follows status's credential rule, and an unverified finish failure sets the
    /// stop latch.
    func call(method: String, params: (any Encodable & Sendable)? = nil) async -> Result<Data, ManagerLaneCallError> {
        _ = await enterLane()
        defer { leaveLane() }
        guard let held = credential else { return .failure(.needsPassword) }
        if let latch = stopLatch, case let .failed(error) = latch.check.outcome { return .failure(.lane(error)) }
        let port: UInt16
        let epoch: Int
        do throws(ManagerLaneError) {
            (port, epoch) = try lanePort()
        } catch {
            return .failure(.lane(error))
        }
        if let used = token, used.port == port {
            let answer = await rpc(port: port, epoch: epoch, token: used.value, method: method, params: params)
            guard answer == .failure(.lane(.refused(status: 401, code: "token_invalid"))) else { return answer }
        }
        do throws(ManagerLaneError) {
            let fresh = try await callExchange(port: port, epoch: epoch, held: held)
            return await rpc(port: port, epoch: epoch, token: fresh, method: method, params: params)
        } catch {
            return .failure(.lane(error))
        }
    }

    /// One exchange for a call. A failure that `dropsCredential` drops the
    /// credential and token only while `held` is still the credential and the
    /// epoch has not moved; a finish that failed before the server signature
    /// checked sets the stop latch, as a verb's would.
    private func callExchange(port: UInt16, epoch: Int, held: ManagerLaneCredential) async throws(ManagerLaneError) -> String {
        var last: ManagerLaneStep?
        do throws(ManagerLaneError) {
            return try await exchange(port: port, epoch: epoch, held: held) { last = $0 }
        } catch {
            if error.dropsCredential && credential == held && portEpoch == epoch {
                credential = nil
                token = nil
            }
            let check = ManagerLaneCheck(.failed(error), lastStep: last)
            if check.failedStep == .finish && !check.serverVerified { stopLatch = (nextLaneEvent(), check) }
            throw error
        }
    }

    /// Send the method once with `used` and map the reply. Anything but a 200
    /// JSON-RPC result or error clears `used`, if it is still the token held and
    /// the epoch is still `epoch`.
    private func rpc(
        port: UInt16, epoch: Int, token used: String, method: String, params: (any Encodable & Sendable)?
    ) async -> Result<Data, ManagerLaneCallError> {
        let answer: Result<Data, ManagerLaneCallError>
        do {
            answer = try await ManagerLaneWire.rpcReply(transport.send(
                ManagerLaneWire.rpcRequest(port: port, token: used, method: method, params: params)))
        } catch is ManagerLaneReplyCap.TooLarge {
            answer = .failure(.replyTooLarge)
        } catch {
            answer = .failure(.lane(.unreachable))
        }
        switch answer {
        case .success, .failure(.rpcError): break
        default:
            if portEpoch == epoch && token?.value == used && token?.port == port { token = nil }
        }
        return answer
    }
}
