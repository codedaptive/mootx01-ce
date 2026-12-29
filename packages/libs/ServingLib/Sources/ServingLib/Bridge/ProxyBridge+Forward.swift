import Foundation

extension ProxyBridge {
    public func forward(_ frame: Data) async {
        let id = proxyRequestID(of: frame)
        do {
            let reply = try await transport.post(frame, to: endpoint)
            switch proxyDisposition(statusCode: reply.status, body: reply.body, isRequest: id != nil) {
            case .silent:
                return
            case .relay:
                await writer.write(reply.body)
            case .error(let message):
                await respondError(id, message)
            }
        } catch {
            await respondError(id, "proxy: \(error.localizedDescription)")
        }
    }

    private func respondError(_ id: String?, _ message: String) async {
        guard let id else { return }
        let literal = proxyJSONStringLiteral(message.replacingOccurrences(of: "\"", with: "'"))
        let errorJSON = "{\"jsonrpc\":\"2.0\",\"id\":\(id),\"error\":{\"code\":-32603,\"message\":\(literal)}}\n"
        await writer.write(Data(errorJSON.utf8))
    }
}
