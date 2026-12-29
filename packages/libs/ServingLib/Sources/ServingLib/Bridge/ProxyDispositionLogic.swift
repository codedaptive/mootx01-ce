import Foundation

public func proxyDisposition(statusCode: Int?, body: Data, isRequest: Bool) -> ProxyDisposition {
    guard let status = statusCode else {
        return .error("proxy: non-HTTP response")
    }
    if status == 202, !isRequest { return .silent }
    if body.isEmpty { return .error("proxy: empty response (HTTP \(status))") }
    if (200..<300).contains(status) { return .relay }
    if isRequest, status != 0, proxyIsJSONRPCResponse(body) { return .relay }
    return .error("proxy: HTTP \(status)")
}
