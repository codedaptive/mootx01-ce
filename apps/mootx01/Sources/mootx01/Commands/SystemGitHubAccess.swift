import Foundation
#if canImport(FoundationNetworking)
import FoundationNetworking
#endif

struct SystemGitHubAccess: GitHubAccess {
    static let maximumBodyBytes = 1 << 20

    func ghAuthToken() async -> String? {
        let process = Process()
        process.executableURL = URL(fileURLWithPath: "/usr/bin/env")
        process.arguments = ["gh", "auth", "token"]
        let output = Pipe()
        process.standardOutput = output
        process.standardError = FileHandle.nullDevice
        process.standardInput = FileHandle.nullDevice
        do { try process.run() } catch { return nil }
        let data = output.fileHandleForReading.readDataToEndOfFile()
        process.waitUntilExit()
        guard process.terminationStatus == 0 else { return nil }
        let token = String(decoding: data, as: UTF8.self).trimmingCharacters(in: .whitespacesAndNewlines)
        return token.isEmpty ? nil : token
    }

    func environmentValue(_ name: String) -> String? { ProcessInfo.processInfo.environment[name] }

    static func isGitHubURL(_ url: String) -> Bool {
        let scheme = "https://".unicodeScalars
        guard url.unicodeScalars.starts(with: scheme) else { return false }
        let authority = url.unicodeScalars.dropFirst(scheme.count).prefix { !"/?#".unicodeScalars.contains($0) }
        guard !authority.contains("@") else { return false }
        let host = "api.github.com".unicodeScalars
        guard let colon = authority.firstIndex(of: ":") else { return authority.elementsEqual(host) }
        return authority[..<colon].elementsEqual(host)
            && authority[authority.index(after: colon)...].elementsEqual("443".unicodeScalars)
    }

    func send(_ url: URL, accept: String, token: String) async throws -> GitHubAPIResponse {
        guard Self.isGitHubURL(url.absoluteString) else {
            throw ModelInstallError("\(url.absoluteString) is not a GitHub https URL")
        }
        var request = URLRequest(url: url)
        request.setValue("token \(token)", forHTTPHeaderField: "Authorization")
        request.setValue(accept, forHTTPHeaderField: "Accept")
        let exchange = GitHubExchange(cap: Self.maximumBodyBytes)
        let configuration = URLSessionConfiguration.ephemeral
        configuration.timeoutIntervalForRequest = CappedDownload.fetchIdleTimeoutSeconds
        let session = URLSession(configuration: configuration, delegate: exchange, delegateQueue: nil)
        defer { session.finishTasksAndInvalidate() }
        return try await withCheckedThrowingContinuation { continuation in
            exchange.start(session.dataTask(with: request), continuation: continuation)
        }
    }
}

private final class GitHubExchange: NSObject, URLSessionDataDelegate, @unchecked Sendable {
    private let cap: Int
    private let lock = NSLock()
    private var body = Data()
    private var failure: ModelInstallError?
    private var continuation: CheckedContinuation<GitHubAPIResponse, Error>?

    init(cap: Int) { self.cap = cap }

    func start(_ task: URLSessionDataTask, continuation: CheckedContinuation<GitHubAPIResponse, Error>) {
        lock.withLock { self.continuation = continuation }
        task.resume()
    }

    func urlSession(_ session: URLSession, task: URLSessionTask, willPerformHTTPRedirection response: HTTPURLResponse,
                    newRequest request: URLRequest, completionHandler: @escaping (URLRequest?) -> Void) {
        completionHandler(nil)
    }

    func urlSession(_ session: URLSession, dataTask: URLSessionDataTask, didReceive data: Data) {
        let over = lock.withLock { () -> Bool in
            body.append(data)
            guard body.count > cap else { return false }
            if failure == nil { failure = ModelInstallError("the GitHub API's answer passed its cap of \(cap) bytes") }
            return true
        }
        if over { dataTask.cancel() }
    }

    func urlSession(_ session: URLSession, task: URLSessionTask, didCompleteWithError error: Error?) {
        let (continuation, failure, body) = lock.withLock {
            () -> (CheckedContinuation<GitHubAPIResponse, Error>?, ModelInstallError?, Data) in
            defer { self.continuation = nil }
            return (self.continuation, self.failure, self.body)
        }
        if let failure { continuation?.resume(throwing: failure); return }
        if let error { continuation?.resume(throwing: ModelInstallError(error.localizedDescription)); return }
        guard let response = task.response as? HTTPURLResponse else {
            continuation?.resume(throwing: ModelInstallError("the GitHub API answered nothing"))
            return
        }
        continuation?.resume(returning: GitHubAPIResponse(
            status: response.statusCode, location: response.value(forHTTPHeaderField: "Location"), body: body))
    }
}
