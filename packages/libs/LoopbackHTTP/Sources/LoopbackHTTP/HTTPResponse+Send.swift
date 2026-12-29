// HTTPResponse+Send.swift
//
// Serializing a response and writing it to a socket.

import Foundation

extension HTTPResponse {

    /// Serialize this response and write it to socket `fd`. `Content-Length` is
    /// computed from the body and overrides a caller value in any letter case
    /// (field names are case-insensitive, RFC 9110 §5.1). The first header slot is
    /// for a caller key spelled exactly `Content-Type`, followed by `Content-Length`.
    /// Other keys, including other spellings of Content-Type, go in the sorted
    /// section, sorted by Swift String ordering. `Connection: close` is always appended last.
    /// A caller-supplied `Connection` header is emitted in the sorted section and
    /// does not suppress the trailing `Connection: close`.
    public func send(fd: Int32) {
        var hdrs = headers.filter { $0.key.lowercased() != "content-length" }
        hdrs["Content-Length"] = String(body.count)

        var head = "HTTP/1.1 \(status) \(Self.reason(status))\r\n"
        let priority = ["Content-Type", "Content-Length"]
        for key in priority {
            if let value = hdrs[key] { head += "\(key): \(value)\r\n" }
        }
        for key in hdrs.keys.sorted() where !priority.contains(key) {
            head += "\(key): \(hdrs[key]!)\r\n"
        }
        head += "Connection: close\r\n\r\n"

        var data = Data(head.utf8)
        data.append(body)
        POSIXSocket.sendAll(fd, data)
    }
}
