// Kept over 150 lines: performAuthenticatedExchange is one blocking socket exchange whose
// body cannot be split without changing its logic.
//
// macOS-only, as HTTPTransport is: iOS is embedded-only
// (EstatePlatformCapability.embeddedOnly) and has no daemon to reach.
#if os(macOS)
import AriaMCPWire
import ServingLib
import Foundation

extension HTTPTransport {

    /// Blocking half of `boundedAuthenticatedResponse`.
    static func performAuthenticatedExchange(
        port: Int,
        target: String,
        request: URLRequest,
        body: Data,
        deadline: UInt64,
        owner: LoopbackSocketOwner
    ) throws -> BoundedLoopbackResponse {
        let fd = socket(AF_INET, SOCK_STREAM, 0)
        guard fd >= 0 else { throw BoundedResponseReadError.connection }
        guard owner.register(fd) else {
            close(fd)
            throw BoundedResponseReadError.connection
        }
        defer {
            owner.unregister()
            close(fd)
        }

        func armTimeouts() throws {
            let current = DispatchTime.now().uptimeNanoseconds
            guard current < deadline else { throw BoundedResponseReadError.timeout }
            let remaining = deadline - current
            guard remaining >= 1_000 else { throw BoundedResponseReadError.timeout }
            let seconds = Int(remaining / 1_000_000_000)
            let microseconds = max(
                Int32((remaining % 1_000_000_000) / 1_000), seconds == 0 ? 1 : 0
            )
            var tv = timeval(tv_sec: seconds, tv_usec: microseconds)
            let receiveArmed = setsockopt(
                fd, SOL_SOCKET, SO_RCVTIMEO, &tv, socklen_t(MemoryLayout<timeval>.size)
            )
            let sendArmed = setsockopt(
                fd, SOL_SOCKET, SO_SNDTIMEO, &tv, socklen_t(MemoryLayout<timeval>.size)
            )
            guard receiveArmed == 0, sendArmed == 0 else {
                throw BoundedResponseReadError.connection
            }
        }

        try armTimeouts()
        var noSigPipe: Int32 = 1
        guard setsockopt(
            fd, SOL_SOCKET, SO_NOSIGPIPE, &noSigPipe,
            socklen_t(MemoryLayout<Int32>.size)
        ) == 0 else { throw BoundedResponseReadError.connection }

        var address = sockaddr_in()
        address.sin_family = sa_family_t(AF_INET)
        address.sin_port = UInt16(port).bigEndian
        address.sin_addr.s_addr = inet_addr("127.0.0.1")
        let connected = withUnsafePointer(to: &address) { pointer in
            pointer.withMemoryRebound(to: sockaddr.self, capacity: 1) {
                connect(fd, $0, socklen_t(MemoryLayout<sockaddr_in>.size))
            }
        }
        guard connected == 0, owner.connectionEstablished(fd) else {
            throw BoundedResponseReadError.connection
        }

        let controlled = Set(["host", "content-length", "connection"])
        var headerLines = [String]()
        for (name, value) in request.allHTTPHeaderFields ?? [:] {
            let lower = name.lowercased()
            if controlled.contains(lower) { continue }
            guard lower != "transfer-encoding",
                  !name.isEmpty,
                  name.allSatisfy({ $0.isASCII && ($0.isLetter || $0.isNumber || "!#$%&'*+-.^_`|~".contains($0)) }),
                  value.allSatisfy({ $0.isASCII && $0 != "\r" && $0 != "\n" }) else {
                throw BoundedResponseReadError.malformed
            }
            headerLines.append("\(name): \(value)\r\n")
        }
        // Sorting is not a protocol requirement, but deterministic emission
        // makes the exact bytes inspectable without changing any MAC input.
        headerLines.sort()
        var requestHead = "POST \(target) HTTP/1.1\r\n"
        requestHead += "Host: 127.0.0.1:\(port)\r\n"
        requestHead += headerLines.joined()
        requestHead += "Content-Length: \(body.count)\r\nConnection: close\r\n\r\n"
        try writeAllBeforeDeadline(fd: fd, data: Data(requestHead.utf8), deadline: deadline, arm: armTimeouts)
        try writeAllBeforeDeadline(fd: fd, data: body, deadline: deadline, arm: armTimeouts)

        // One-byte reads make the head/body boundary exact. A wide recv can
        // consume body bytes from the same TCP segment before the head gate.
        let terminator: [UInt8] = [0x0D, 0x0A, 0x0D, 0x0A]
        var head = [UInt8]()
        while true {
            guard head.count < 64 * 1024 else { throw BoundedResponseReadError.malformed }
            try armTimeouts()
            var byte: UInt8 = 0
            guard read(fd, &byte, 1) == 1 else { throw BoundedResponseReadError.connection }
            guard DispatchTime.now().uptimeNanoseconds <= deadline else {
                throw BoundedResponseReadError.timeout
            }
            head.append(byte)
            if head.count >= 4, Array(head.suffix(4)) == terminator { break }
        }
        guard let text = String(bytes: head.dropLast(4), encoding: .utf8),
              text.allSatisfy(\.isASCII) else { throw BoundedResponseReadError.malformed }
        let lines = text.components(separatedBy: "\r\n")
        guard let statusLine = lines.first else { throw BoundedResponseReadError.malformed }
        let statusTokens = statusLine.split(separator: " ", omittingEmptySubsequences: false)
        guard statusTokens.count >= 2, statusTokens[0] == "HTTP/1.1",
              statusTokens[1].count == 3,
              statusTokens[1].allSatisfy({ $0.isASCII && $0.isNumber }),
              let status = Int(statusTokens[1]) else { throw BoundedResponseReadError.malformed }

        var fields: [(String, String)] = []
        for line in lines.dropFirst() where !line.isEmpty {
            guard let first = line.first, first != " ", first != "\t",
                  let colon = line.firstIndex(of: ":") else {
                throw BoundedResponseReadError.malformed
            }
            let rawName = String(line[..<colon])
            guard !rawName.isEmpty,
                  rawName.allSatisfy({ $0.isASCII && ($0.isLetter || $0.isNumber || "!#$%&'*+-.^_`|~".contains($0)) }) else {
                throw BoundedResponseReadError.malformed
            }
            let value = String(line[line.index(after: colon)...])
                .trimmingCharacters(in: CharacterSet(charactersIn: " \t"))
            fields.append((rawName.lowercased(), value))
        }
        var headers: [String: String] = [:]
        for (name, value) in fields {
            guard headers.updateValue(value, forKey: name) == nil else {
                throw BoundedResponseReadError.malformed
            }
        }
        guard headers["transfer-encoding"] == nil else {
            throw BoundedResponseReadError.malformed
        }

        // HEAD GATE: none of the response body has been read at this point.
        if (300..<400).contains(status) { throw BoundedResponseReadError.redirect(status) }
        guard status == 200 || status == 204 else {
            throw BoundedResponseReadError.unexpectedStatus(status)
        }
        let contentType = headers["content-type"] ?? ""
        if status == 200, !FirstPartyAuthProtocol.isExactContentType(contentType) {
            throw BoundedResponseReadError.wrongMediaType
        }
        if status == 204, !contentType.isEmpty {
            throw BoundedResponseReadError.wrongMediaType
        }
        guard let rawLength = headers["content-length"],
              !rawLength.isEmpty,
              rawLength.allSatisfy({ $0.isASCII && $0.isNumber }),
              rawLength.count == 1 || rawLength.first != "0",
              let declared = Int(rawLength) else { throw BoundedResponseReadError.malformed }
        guard declared <= authenticatedResponseMaxBodyBytes else {
            throw BoundedResponseReadError.tooLarge
        }
        guard status != 204 || declared == 0 else { throw BoundedResponseReadError.malformed }

        var responseBody = Data()
        responseBody.reserveCapacity(declared)
        while responseBody.count < declared {
            try armTimeouts()
            var chunk = [UInt8](repeating: 0, count: min(16 * 1024, declared - responseBody.count))
            let count = read(fd, &chunk, chunk.count)
            guard count > 0 else { throw BoundedResponseReadError.connection }
            guard DispatchTime.now().uptimeNanoseconds <= deadline else {
                throw BoundedResponseReadError.timeout
            }
            responseBody.append(contentsOf: chunk[0..<count])
        }
        return BoundedLoopbackResponse(
            status: status, contentType: contentType, headers: headers, body: responseBody
        )
    }

    /// Write all bytes while continually reducing the socket timeout against
    /// the exchange's one absolute deadline.
    private static func writeAllBeforeDeadline(
        fd: Int32,
        data: Data,
        deadline: UInt64,
        arm: () throws -> Void
    ) throws {
        var sent = 0
        try data.withUnsafeBytes { raw in
            while sent < raw.count {
                try arm()
                let count = write(fd, raw.baseAddress!.advanced(by: sent), raw.count - sent)
                guard count > 0 else { throw BoundedResponseReadError.connection }
                guard DispatchTime.now().uptimeNanoseconds <= deadline else {
                    throw BoundedResponseReadError.timeout
                }
                sent += count
            }
        }
    }
}

#endif // os(macOS)
