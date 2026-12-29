// ManagerLaneWire.swift
//
// The manager lane's HTTP framing: request builders and reply parsers
// (MOOTX01_CLI_INTERFACE §5.6).

import Foundation

/// The lane's request and response framing, kept here only: MOOTX01_CLI_INTERFACE
/// §5.6.
enum ManagerLaneWire {
    private struct SetupBody: Encodable {
        let code: String
        let salt: String
        let iterations: Int
        let storedKey: String
        let serverKey: String
    }
    private struct StartBody: Encodable { let clientFirst: String }
    private struct FinishBody: Encodable { let exchange: String; let clientFinal: String }
    private struct PingBody: Encodable { let jsonrpc = "2.0"; let id = 1; let method = "ping" }
    private struct StartReply: Decodable { let exchange: String; let serverFirst: String }
    private struct FinishReply: Decodable { let serverFinal: String; let token: String }
    private struct ErrorReply: Decodable { let error: String? }

    /// The setup call carries the derived verifier with the code, never the
    /// password, ClientKey or SaltedPassword (S-527 item 2).
    static func setupRequest(port: UInt16, code: String, credential: ManagerLaneCredential) -> ManagerLaneHTTPRequest {
        request(port: port, path: "/manager/setup", token: nil, body: SetupBody(
            code: code,
            salt: credential.salt.base64EncodedString(),
            iterations: credential.iterations,
            storedKey: credential.keys.storedKey.base64EncodedString(),
            serverKey: credential.keys.serverKey.base64EncodedString()))
    }

    static func startRequest(port: UInt16, clientFirst: String) -> ManagerLaneHTTPRequest {
        request(port: port, path: "/manager/auth/start", token: nil, body: StartBody(clientFirst: clientFirst))
    }

    static func finishRequest(port: UInt16, exchange: String, clientFinal: String) -> ManagerLaneHTTPRequest {
        request(port: port, path: "/manager/auth/finish", token: nil,
                body: FinishBody(exchange: exchange, clientFinal: clientFinal))
    }

    static func pingRequest(port: UInt16, token: String) -> ManagerLaneHTTPRequest {
        request(port: port, path: "/mcp", token: token, body: PingBody())
    }

    /// Setup answers 204.
    static func checkSetup(_ response: ManagerLaneHTTPResponse) throws(ManagerLaneError) {
        guard response.status == 204 else { throw refusal(response) }
    }

    /// The exchange id and the server-first message.
    static func parseStart(_ response: ManagerLaneHTTPResponse) throws(ManagerLaneError) -> (exchange: String, serverFirst: String) {
        let reply = try decodeOK(StartReply.self, response)
        return (reply.exchange, reply.serverFirst)
    }

    /// The server-final message and the session token. `expiresIn` is not read.
    static func parseFinish(_ response: ManagerLaneHTTPResponse) throws(ManagerLaneError) -> (serverFinal: String, token: String) {
        let reply = try decodeOK(FinishReply.self, response)
        return (reply.serverFinal, reply.token)
    }

    /// The ping answers 200 with a JSON-RPC object carrying `result`.
    static func checkPing(_ response: ManagerLaneHTTPResponse) throws(ManagerLaneError) {
        guard response.status == 200 else { throw refusal(response) }
        guard let object = try? JSONSerialization.jsonObject(with: response.body) as? [String: Any],
              object["result"] != nil else { throw .badResponse }
    }

    /// Map a non-success answer on its status and JSON `error` code (the §5.6
    /// refusal table). A body that is not a JSON object is `.badResponse`.
    static func refusal(_ response: ManagerLaneHTTPResponse) -> ManagerLaneError {
        guard let reply = try? JSONDecoder().decode(ErrorReply.self, from: response.body) else { return .badResponse }
        switch (response.status, reply.error) {
        case (401, "unauthorized"): return .passwordWrong
        case (401, "password_not_set"): return .passwordNotSet
        case (403, "setup_refused"): return .setupRefused
        case (429, "throttled"): return .throttled(retryAfterSeconds: retryAfter(response.headers))
        case (503, "busy"): return .busy(retryAfterSeconds: retryAfter(response.headers))
        case (503, "unavailable"): return .unavailable
        case let (status, code): return .refused(status: status, code: code)
        }
    }

    static func request(port: UInt16, path: String, token: String?, body: some Encodable) -> ManagerLaneHTTPRequest {
        var headers = ["Content-Type": "application/json", "Connection": "close"]
        if let token { headers["Authorization"] = "Bearer \(token)" }
        // The authentication bodies are fixed-shape structs of strings and integers;
        // they always encode. A call's params that fail to encode send an empty body,
        // which the daemon refuses as a bad request.
        let data = (try? JSONEncoder().encode(body)) ?? Data()
        return ManagerLaneHTTPRequest(port: port, path: path, headers: headers, body: data)
    }

    private static func decodeOK<T: Decodable>(_ type: T.Type, _ response: ManagerLaneHTTPResponse) throws(ManagerLaneError) -> T {
        guard response.status == 200 else { throw refusal(response) }
        guard let reply = try? JSONDecoder().decode(type, from: response.body) else { throw .badResponse }
        return reply
    }

    /// Retry-After as whole seconds; an HTTP-date or garbage reads as nil.
    private static func retryAfter(_ headers: [String: String]) -> Int? {
        headers.first { $0.key.lowercased() == "retry-after" }.flatMap { Int($0.value) }
    }
}
