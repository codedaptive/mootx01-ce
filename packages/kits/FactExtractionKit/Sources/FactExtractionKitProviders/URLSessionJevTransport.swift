import Foundation
import FactExtractionKit

/// The product's Jev transport: `URLSession` with an ephemeral configuration
/// (no cookies, no cache, no credential store), the one fixed endpoint, one
/// connection per host and `Connection: close`, the read timeout and a
/// resource limit of three times it, every redirect refused (the 3xx answer
/// is returned and read as `redirect`), the body read up to the cap and no
/// further. Certificate and host checks are the system's defaults.
public final class URLSessionJevTransport: NSObject, JevTransport, URLSessionTaskDelegate, @unchecked Sendable {
    private let session: URLSession

    public override init() {
        let configuration = URLSessionConfiguration.ephemeral
        configuration.timeoutIntervalForRequest = JevRequest.timeoutSeconds
        configuration.timeoutIntervalForResource = JevRequest.timeoutSeconds * 3
        configuration.httpMaximumConnectionsPerHost = 1
        configuration.httpShouldSetCookies = false
        configuration.httpCookieStorage = nil
        configuration.urlCache = nil
        configuration.urlCredentialStorage = nil
        configuration.requestCachePolicy = .reloadIgnoringLocalAndRemoteCacheData
        session = URLSession(configuration: configuration)
        super.init()
    }

    public func post(body: Data, bearer: String) async throws -> JevHTTPResponse {
        var request = URLRequest(url: JevRequest.endpoint, cachePolicy: .reloadIgnoringLocalAndRemoteCacheData,
                                 timeoutInterval: JevRequest.timeoutSeconds)
        request.httpMethod = "POST"
        request.setValue("application/json", forHTTPHeaderField: "Content-Type")
        request.setValue("close", forHTTPHeaderField: "Connection")
        request.setValue("Bearer " + bearer, forHTTPHeaderField: "Authorization")
        request.httpBody = body
        do {
            let (bytes, response) = try await session.bytes(for: request, delegate: self)
            guard let http = response as? HTTPURLResponse else { throw JevJudgeFailure.malformed }
            if (300...399).contains(http.statusCode) { throw JevJudgeFailure.redirect }
            if http.expectedContentLength > Int64(JevRequest.maximumResponseBytes) { throw JevJudgeFailure.oversized }
            var data = Data()
            for try await byte in bytes {
                data.append(byte)
                if data.count > JevRequest.maximumResponseBytes { throw JevJudgeFailure.oversized }
            }
            return JevHTTPResponse(status: http.statusCode, body: data)
        } catch let failure as JevJudgeFailure {
            throw failure
        } catch let error as URLError {
            switch error.code {
            case .timedOut: throw JevJudgeFailure.timeout
            case .notConnectedToInternet, .networkConnectionLost, .cannotFindHost, .cannotConnectToHost,
                 .dnsLookupFailed, .dataNotAllowed, .internationalRoamingOff:
                throw JevJudgeFailure.offline
            case .cancelled: throw CancellationError()
            default: throw JevJudgeFailure.transport("URLError \(error.code.rawValue)")
            }
        }
    }

    /// Every redirect is refused: the 3xx answer comes back as it is.
    public func urlSession(_ session: URLSession, task: URLSessionTask, willPerformHTTPRedirection response: HTTPURLResponse,
                           newRequest request: URLRequest) async -> URLRequest? {
        nil
    }
}
