// ManagerLaneRouter.swift
//
// Routes one manager lane HTTP request: the origin, Host and size checks, the setup and
// SCRAM exchange routes, the token check, then the GET routes and the scoped JSON-RPC
// route. Its answers are built in ManagerLaneRouter+Responses.swift. Nothing here logs a
// setup code, nonce, proof, key, token or request body.

import AriaMCP
import Foundation
import LoopbackHTTP
import ServingLib

public struct ManagerLaneRouter: Sendable {
    public static let setupPath = "/manager/setup"
    public static let authStartPath = "/manager/auth/start"
    public static let authFinishPath = "/manager/auth/finish"
    public static let rpcPath = "/mcp"

    private let gate: ManagerLaneGate
    private let backend: any ManagerLaneBackend

    public init(gate: ManagerLaneGate, backend: any ManagerLaneBackend) {
        self.gate = gate
        self.backend = backend
    }

    public func route(_ request: HTTPRequest) async -> HTTPResponse {
        guard request.origin == nil else { return Self.error(403, "forbidden_origin") }
        guard isLoopbackHost(request.headers["host"]) else { return Self.error(421, "misdirected_request") }
        guard !request.isBodyTruncated else { return Self.error(413, "payload_too_large") }
        if let open = await openRoute(request) { return open }
        do {
            try await gate.authenticate(token: request.bearerToken)
        } catch {
            return Self.response(for: error)
        }
        switch request.method {
        case "GET": return await get(request.path)
        case "POST": return request.path == Self.rpcPath ? await rpc(request.body) : Self.error(404, "not_found")
        default: return Self.error(405, "method_not_allowed")
        }
    }

    /// The answer for a route that takes no token, or nil for any other request.
    private func openRoute(_ request: HTTPRequest) async -> HTTPResponse? {
        guard request.method == "POST" else { return nil }
        switch request.path {
        case Self.setupPath: return await setup(request.body)
        case Self.authStartPath: return await startExchange(request.body)
        case Self.authFinishPath: return await finishExchange(request.body)
        default: return nil
        }
    }

    /// `POST /manager/setup` with a body of exactly `code` (string), `salt`, `storedKey`
    /// and `serverKey` (base64 strings) and `iterations` (an integer). The sizes and the
    /// count are the gate's to check.
    private func setup(_ body: Data) async -> HTTPResponse {
        guard let fields = Self.fields(body, exactly: ["code", "salt", "iterations", "storedKey", "serverKey"]),
              let code = fields["code"]?.stringValue,
              let salt = Self.base64(fields["salt"]),
              let iterations = fields["iterations"]?.integerValue.flatMap({ Int(exactly: $0) }),
              let storedKey = Self.base64(fields["storedKey"]),
              let serverKey = Self.base64(fields["serverKey"])
        else { return Self.error(400, "bad_request") }
        return await Self.answer {
            try await gate.setVerifier(
                code: code, salt: salt, iterations: iterations, storedKey: storedKey, serverKey: serverKey)
            return HTTPResponse(status: 204)
        }
    }

    /// `POST /manager/auth/start` with a body of exactly `clientFirst`, a string.
    private func startExchange(_ body: Data) async -> HTTPResponse {
        guard let fields = Self.fields(body, exactly: ["clientFirst"]),
              let clientFirst = fields["clientFirst"]?.stringValue
        else { return Self.error(400, "bad_request") }
        return await Self.answer {
            let first = try await gate.startExchange(clientFirst: clientFirst)
            return Self.ok(["exchange": .string(first.exchange), "serverFirst": .string(first.serverFirst)])
        }
    }

    /// `POST /manager/auth/finish` with a body of exactly `exchange` and `clientFinal`,
    /// both strings.
    private func finishExchange(_ body: Data) async -> HTTPResponse {
        guard let fields = Self.fields(body, exactly: ["exchange", "clientFinal"]),
              let exchange = fields["exchange"]?.stringValue,
              let clientFinal = fields["clientFinal"]?.stringValue
        else { return Self.error(400, "bad_request") }
        return await Self.answer {
            let final = try await gate.finishExchange(exchange: exchange, clientFinal: clientFinal)
            return Self.ok([
                "serverFinal": .string(final.serverFinal),
                "token": .string(final.token),
                "expiresIn": .integer(Int64(final.expiresIn)),
            ])
        }
    }

    /// A path in `ManagerLaneScope.getPaths` goes to its backend answer; any other is 404.
    private func get(_ path: String) async -> HTTPResponse {
        guard ManagerLaneScope.getPaths.contains(path) else { return Self.error(404, "not_found") }
        return path == "/api/lattice" ? await backend.latticeResponse() : await backend.adminEstatesResponse()
    }

    /// One JSON-RPC request, forwarded only when `ManagerLaneScope` admits it.
    private func rpc(_ body: Data) async -> HTTPResponse {
        guard let value = try? JSONValue.parse(body), let request = JSONRPCRequest.decode(value) else {
            return Self.error(400, "bad_request")
        }
        guard ManagerLaneScope.admits(request, isCommunityTool: backend.isCommunityTool) else {
            return Self.error(403, "not_in_scope")
        }
        guard let response = await backend.handle(request) else { return HTTPResponse(status: 202) }
        do {
            return HTTPResponse.json(status: 200, body: try response.encoded())
        } catch {
            return Self.error(503, "unavailable")
        }
    }

    /// The body's fields when it is a JSON object whose keys are exactly `names`.
    private static func fields(_ body: Data, exactly names: Set<String>) -> [String: JSONValue]? {
        guard let fields = (try? JSONValue.parse(body))?.objectValue, Set(fields.keys) == names else { return nil }
        return fields
    }

    /// The bytes of a standard base64 string field, or nil.
    private static func base64(_ value: JSONValue?) -> Data? {
        value?.stringValue.flatMap { Data(base64Encoded: $0) }
    }
}
