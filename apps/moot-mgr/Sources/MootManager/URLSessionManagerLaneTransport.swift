// URLSessionManagerLaneTransport.swift
//
// The production manager-lane transport: the lane client's only network code.

import Foundation

/// The production transport: an ephemeral session with no cookies, cache or
/// proxy, a 3 s budget, redirects refused, and the reply body capped at the
/// request's `replyLimit` by `ManagerLaneReplyCap`. It adds no `Origin` header.
struct URLSessionManagerLaneTransport: ManagerLaneTransport {
    private static let session: URLSession = {
        let configuration = URLSessionConfiguration.ephemeral
        configuration.timeoutIntervalForRequest = 3
        configuration.timeoutIntervalForResource = 3
        configuration.httpCookieStorage = nil
        configuration.httpShouldSetCookies = false
        configuration.urlCache = nil
        configuration.connectionProxyDictionary = [:]
        return URLSession(configuration: configuration)
    }()

    func send(_ request: ManagerLaneHTTPRequest) async throws -> ManagerLaneHTTPResponse {
        var components = URLComponents()
        components.scheme = "http"
        components.host = "127.0.0.1"
        components.port = Int(request.port)
        components.path = request.path
        guard let url = components.url else { throw URLError(.badURL) }
        var urlRequest = URLRequest(url: url)
        urlRequest.httpMethod = "POST"
        urlRequest.httpBody = request.body
        for (name, value) in request.headers { urlRequest.setValue(value, forHTTPHeaderField: name) }
        let (bytes, response) = try await Self.session.bytes(for: urlRequest, delegate: RedirectRefusal())
        guard let http = response as? HTTPURLResponse else { throw URLError(.badServerResponse) }
        let body = try await ManagerLaneReplyCap.collect(bytes, expectedLength: response.expectedContentLength, limit: request.replyLimit)
        var headers: [String: String] = [:]
        for (name, value) in http.allHeaderFields {
            if let name = name as? String, let value = value as? String { headers[name] = value }
        }
        return ManagerLaneHTTPResponse(status: http.statusCode, headers: headers, body: body)
    }
}

/// Refuses every redirect: the 3xx answer itself comes back to the client.
private final class RedirectRefusal: NSObject, URLSessionTaskDelegate, Sendable {
    func urlSession(_ session: URLSession, task: URLSessionTask, willPerformHTTPRedirection response: HTTPURLResponse, newRequest request: URLRequest) async -> URLRequest? {
        nil
    }
}
