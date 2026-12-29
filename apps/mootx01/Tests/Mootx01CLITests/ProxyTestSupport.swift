#if os(macOS)
import Foundation
import ServingLib

struct ProxyPost: Equatable, Sendable {
    let frame: Data
    let endpoint: URL
}

final class RecordingFrameTransport: ServingFrameTransport, @unchecked Sendable {
    private let lock = NSLock()
    private var recorded: [ProxyPost] = []
    private let reply: ServingHTTPReply?

    init(reply: ServingHTTPReply?) {
        self.reply = reply
    }

    var posts: [ProxyPost] { lock.withLock { recorded } }

    func post(_ frame: Data, to endpoint: URL) async throws -> ServingHTTPReply {
        lock.withLock { recorded.append(ProxyPost(frame: frame, endpoint: endpoint)) }
        guard let reply else { throw URLError(.cannotConnectToHost) }
        return reply
    }
}

actor ScriptedFrameSource: StdinFrameSource {
    private var chunks: [Data]

    init(_ chunks: [Data]) {
        self.chunks = chunks
    }

    func nextChunk() async -> Data {
        chunks.isEmpty ? Data() : chunks.removeFirst()
    }
}

actor RecordingFrameSink: StdoutFrameSink {
    private(set) var written: [Data] = []

    func write(_ bytes: Data) async {
        written.append(bytes)
    }
}

final class RecordingLineSink: StderrLineSink, @unchecked Sendable {
    private let lock = NSLock()
    private var recorded: [String] = []

    var lines: [String] { lock.withLock { recorded } }

    func writeLine(_ line: String) {
        lock.withLock { recorded.append(line) }
    }
}

struct ImmediateSleeper: ServingSleeper {
    func sleep(for duration: Duration) async throws {}
}

struct CancellingSleeper: ServingSleeper {
    func sleep(for duration: Duration) async throws {
        withUnsafeCurrentTask { $0?.cancel() }
        throw CancellationError()
    }
}

final class EchoURLProtocol: URLProtocol, @unchecked Sendable {
    override class func canInit(with request: URLRequest) -> Bool { true }

    override class func canonicalRequest(for request: URLRequest) -> URLRequest { request }

    override func startLoading() {
        guard let url = request.url else { return }
        var echo = Data("\(request.httpMethod ?? "")\n\(request.value(forHTTPHeaderField: "Content-Type") ?? "")\n".utf8)
        echo.append(Self.body(of: request))
        let status = url.path.hasPrefix("/status/") ? Int(url.lastPathComponent) : nil
        let response = status.flatMap {
            HTTPURLResponse(url: url, statusCode: $0, httpVersion: "HTTP/1.1", headerFields: nil)
        } ?? URLResponse(url: url, mimeType: nil, expectedContentLength: echo.count, textEncodingName: nil)
        client?.urlProtocol(self, didReceive: response, cacheStoragePolicy: .notAllowed)
        client?.urlProtocol(self, didLoad: echo)
        client?.urlProtocolDidFinishLoading(self)
    }

    override func stopLoading() {}

    private static func body(of request: URLRequest) -> Data {
        if let body = request.httpBody { return body }
        guard let stream = request.httpBodyStream else { return Data() }
        stream.open()
        defer { stream.close() }
        var data = Data()
        var buffer = [UInt8](repeating: 0, count: 4096)
        while true {
            let count = stream.read(&buffer, maxLength: buffer.count)
            if count <= 0 { break }
            data.append(contentsOf: buffer[0..<count])
        }
        return data
    }

    static func session() -> URLSession {
        let configuration = URLSessionConfiguration.ephemeral
        configuration.protocolClasses = [EchoURLProtocol.self]
        return URLSession(configuration: configuration)
    }
}

#endif
