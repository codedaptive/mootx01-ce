import Foundation

public func proxyRequestID(of frame: Data) -> String? {
    guard case .object(let members)? = try? JSONValue.parse(frame) else { return "null" }
    guard let id = members["id"] else { return nil }
    switch id {
    case .string(let s):
        return proxyJSONStringLiteral(s)
    case .integer, .double:
        return proxyRawIDLiteral(in: frame).map { proxyIDNumberToken(literal: $0) } ?? "null"
    case .null, .bool, .array, .object:
        return "null"
    }
}
