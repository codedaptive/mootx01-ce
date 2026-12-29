import Foundation
import Testing
@testable import MootManager

private actor StatusRaceTransport: ManagerLaneTransport {
    let suspended: AsyncStream<Void>
    private let signal: AsyncStream<Void>.Continuation
    private var gate: CheckedContinuation<Void, Never>?
    private var suspendNext = false
    private var expireNextPing = false
    private var salt = Data(repeating: 7, count: 16)
    private var signature = Data()
    private var paths: [String] = []
    private let keys = ManagerLaneSCRAM.keys(saltedPassword: Data(repeating: 42, count: 32))

    init() { (suspended, signal) = AsyncStream.makeStream() }
    func holdNextStart() { suspendNext = true; expireNextPing = true }
    func changeSalt() { salt = Data(repeating: 8, count: 16) }
    func release() { gate?.resume(); gate = nil }
    func count() -> Int { paths.count }

    func send(_ request: ManagerLaneHTTPRequest) async throws -> ManagerLaneHTTPResponse {
        paths.append(request.path)
        switch request.path {
        case "/manager/auth/start":
            if suspendNext {
                suspendNext = false
                await withCheckedContinuation { continuation in
                    gate = continuation
                    signal.yield(())
                }
            }
            let object = try #require(JSONSerialization.jsonObject(with: request.body) as? [String: String])
            let clientFirst = try #require(object["clientFirst"])
            let nonce = String(clientFirst.dropFirst("n,,n=,r=".count))
            let raw = "r=\(nonce)server,s=\(salt.base64EncodedString()),i=600000"
            let first = try ManagerLaneSCRAM.parseServerFirst(raw, clientNonce: nonce)
            signature = ManagerLaneSCRAM.clientFinal(keys: keys, clientFirstBare: String(clientFirst.dropFirst(3)), serverFirst: first).serverSignature
            return response(200, ["exchange": "exchange", "serverFirst": raw])
        case "/manager/auth/finish":
            return response(200, ["serverFinal": "v=\(signature.base64EncodedString())", "token": "session", "expiresIn": 1800])
        default:
            if expireNextPing {
                expireNextPing = false
                return response(401, ["error": "token_invalid"])
            }
            return response(200, ["jsonrpc": "2.0", "id": 1, "result": [:]])
        }
    }
    private func response(_ status: Int, _ body: [String: Any]) -> ManagerLaneHTTPResponse {
        ManagerLaneHTTPResponse(status: status, headers: [:], body: (try? JSONSerialization.data(withJSONObject: body)) ?? Data())
    }
}

@Suite struct ManagerLaneClientStatusDropTests {
    @Test func staleStatusDoesNotDropNewCredential() async {
        let lane = StatusRaceTransport()
        let client = ManagerLaneClient(portReader: { 12345 }, transport: lane,
            deriveSaltedPassword: { _, _, _ in Data(repeating: 42, count: 32) },
            randomBytes: { Array(repeating: 7, count: $0) })
        #expect(await client.connect(password: "old-password") == .connected)
        await lane.holdNextStart()
        var events = await lane.suspended.makeAsyncIterator()
        let oldStatus = Task { await client.status() }
        _ = await events.next()
        await lane.changeSalt()
        await lane.release()
        #expect(await oldStatus.value == .failed(.credentialStale))
        #expect(await client.connect(password: "new-password") == .connected)
        #expect(await lane.count() == 8)
        #expect(await client.status() == .connected)
        #expect(await lane.count() == 9)
    }
}
