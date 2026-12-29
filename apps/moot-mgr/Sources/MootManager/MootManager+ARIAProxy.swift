// MootManager+ARIAProxy.swift
//
// The shared ARIA_MCP fetch behind the estates and lattice proxies, and its limits.

import Foundation
import MootProductIdentity
import OSLog
import ObserverSink
import PersistenceKit
import AriaLexiconLib
import CognitionKit
import LatticeLib

extension MootManager {
    /// Both ports default to this 10 MiB body-byte cap; fetchARIAData's cap parameter
    /// may override it for tests. Bodies reaching cap are refused; headers do not count.
    static let MAX_PROXY_RESPONSE_BYTES = 10 * 1024 * 1024

    /// Delivers redirects as final responses so the shared fetch rejects their status.
    final class ARIAProxyRedirectDelegate: NSObject, URLSessionTaskDelegate, Sendable {
        func urlSession(
            _ session: URLSession, task: URLSessionTask,
            willPerformHTTPRedirection response: HTTPURLResponse,
            newRequest request: URLRequest,
            completionHandler: @escaping (URLRequest?) -> Void
        ) {
            completionHandler(nil)
        }
    }

    enum ARIAProxyError: Error, Equatable {
        case unexpectedStatus(Int?)
        case responseTooLarge
    }

    /// Shared, long-lived ephemeral session used when production callers omit `session`.
    /// Redirects are not followed; 3-second request/resource timeouts bound daemon outages.
    /// Tests inject an ephemeral session with the same delegate and generous timeouts (S-370).
    private static let ariaSession: URLSession = {
        let config = URLSessionConfiguration.ephemeral
        config.timeoutIntervalForRequest = 3.0
        config.timeoutIntervalForResource = 3.0
        return URLSession(configuration: config, delegate: ARIAProxyRedirectDelegate(), delegateQueue: nil)
    }()

    /// Shared fetch for estatesPayload() and latticePayload(); internal for raw-byte tests.
    /// Refuse non-200 (including 3xx) and body bytes reaching cap (default: 10 MiB),
    /// including streamed bodies without Content-Length. Production callers omit `session`
    /// for the shared 3-second session; tests pass an ephemeral session with the same
    /// redirect-refusing delegate and generous timeouts to test the body cap (S-370).
    static func fetchARIAData(
        from url: URL, cap: Int = MAX_PROXY_RESPONSE_BYTES, session: URLSession = ariaSession
    ) async throws -> Data {
        let (bytes, response) = try await session.bytes(from: url)
        defer { bytes.task.cancel() }
        guard let http = response as? HTTPURLResponse, http.statusCode == 200 else {
            throw ARIAProxyError.unexpectedStatus((response as? HTTPURLResponse)?.statusCode)
        }
        guard response.expectedContentLength < Int64(cap) else {
            throw ARIAProxyError.responseTooLarge
        }
        var data = Data()
        for try await byte in bytes {
            data.append(byte)
            guard data.count < cap else {
                throw ARIAProxyError.responseTooLarge
            }
        }
        return data
    }
}
