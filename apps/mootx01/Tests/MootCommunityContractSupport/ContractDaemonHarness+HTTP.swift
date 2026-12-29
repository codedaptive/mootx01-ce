// ContractDaemonHarness+HTTP.swift
//
// Synchronous HTTP helpers the auth ceremony, call() and listTools() send their requests through.

import Foundation
import AriaMCP
import MootDaemonProvider
import ServingLib

extension ContractDaemonHarness {

    // MARK: - HTTP helpers (synchronous, for simple sequential test flow)

    struct HTTPResult {
        let status: Int
        let headers: [String: String]
        let body: Data
    }

    func syncHTTPPost(url: URL, body: Data) throws -> HTTPResult {
        var request = URLRequest(url: url)
        request.httpMethod = "POST"
        request.httpBody = body
        request.setValue(FirstPartyAuthProtocol.contentType, forHTTPHeaderField: "content-type")
        return try syncHTTPRequest(request)
    }

    func syncHTTPRequest(_ request: URLRequest) throws -> HTTPResult {
        // Capture box: @unchecked Sendable because the DispatchSemaphore below
        // guarantees that the closure writes complete before the caller reads.
        // Swift 6 strict concurrency cannot see the semaphore ordering, so a
        // class wrapper is the correct replacement for mutable captured vars here.
        final class HTTPCapture: @unchecked Sendable {
            var result: HTTPResult?
            var httpError: Error?
        }
        let capture = HTTPCapture()
        let sema = DispatchSemaphore(value: 0)
        let task = URLSession.shared.dataTask(with: request) { data, response, error in
            defer { sema.signal() }
            if let error = error { capture.httpError = error; return }
            guard let http = response as? HTTPURLResponse,
                  let data = data else { return }
            var headers = [String: String]()
            for (k, v) in http.allHeaderFields {
                if let ks = k as? String, let vs = v as? String {
                    headers[ks.lowercased()] = vs
                }
            }
            capture.result = HTTPResult(status: http.statusCode, headers: headers, body: data)
        }
        task.resume()
        sema.wait()
        if let err = capture.httpError { throw err }
        guard let r = capture.result else { throw HarnessError.authFailed("no HTTP response") }
        return r
    }
}
