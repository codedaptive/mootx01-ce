import Foundation
@testable import mootx01

struct GitHubAccessStandIn: GitHubAccess {
    struct Sent: Equatable {
        let url: String
        let accept: String
        let token: String
    }

    final class Log: @unchecked Sendable {
        private let lock = NSLock()
        private var sentItems: [Sent] = []
        private var fetchedItems: [String] = []
        var sent: [Sent] { lock.withLock { sentItems } }
        var fetched: [String] { lock.withLock { fetchedItems } }
        func send(_ item: Sent) { lock.withLock { sentItems.append(item) } }
        func fetch(_ url: URL) { lock.withLock { fetchedItems.append(url.absoluteString) } }
    }

    var ghToken: String?
    var environment: [String: String] = [:]
    var answers: [String: GitHubAPIResponse] = [:]
    let log = Log()

    func ghAuthToken() async -> String? { ghToken }

    func environmentValue(_ name: String) -> String? { environment[name] }

    func send(_ url: URL, accept: String, token: String) async throws -> GitHubAPIResponse {
        log.send(Sent(url: url.absoluteString, accept: accept, token: token))
        guard let answer = answers[url.absoluteString] else { throw ModelInstallError("no stand-in answer for \(url)") }
        return answer
    }

    func installer(models: URL, anonymousStatus: Int) -> RequiredModels {
        let log = self.log
        return RequiredModels(modelsDirectory: models, payloadDirectories: [], repo: "example/private", github: self) { url, _, _ in
            log.fetch(url)
            guard url.host == "github.com" else { return }
            throw ModelInstallError("the tarball could not be fetched: the server answered \(anonymousStatus)",
                                    httpStatus: anonymousStatus)
        }
    }
}
