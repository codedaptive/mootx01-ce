// macOS-only, as HTTPTransport is: iOS is embedded-only
// (EstatePlatformCapability.embeddedOnly) and has no daemon to reach.
#if os(macOS)
import Foundation

extension HTTPTransport {

    /// Perform one exact, bounded HTTP/1.1 exchange with the loopback daemon.
    ///
    /// This deliberately does not use URLSession. Foundation drains a paced 3xx
    /// body before either its redirect delegate or response-disposition callback
    /// can cancel. A raw socket is the only repository-native primitive that can
    /// prove a redirect, bad status, or wrong media type is rejected before one
    /// body byte is read.
    static func boundedAuthenticatedResponse(
        for request: URLRequest, timeout: TimeInterval
    ) async throws -> BoundedLoopbackResponse {
        guard timeout.isFinite, timeout > 0 else { throw BoundedResponseReadError.timeout }
        guard let url = request.url,
              url.scheme == "http", url.host == "127.0.0.1", let port = url.port,
              url.user == nil, url.password == nil, url.fragment == nil,
              request.httpMethod == "POST", request.httpBodyStream == nil,
              let requestBody = request.httpBody else {
            throw BoundedResponseReadError.connection
        }
        let target: String
        if let query = url.query {
            target = (url.path.isEmpty ? "/" : url.path) + "?" + query
        } else {
            target = url.path.isEmpty ? "/" : url.path
        }

        let budget = UInt64(min(timeout, 3_600) * 1_000_000_000)
        let now = DispatchTime.now().uptimeNanoseconds
        let (deadline, overflow) = now.addingReportingOverflow(budget)
        guard !overflow else { throw BoundedResponseReadError.timeout }

        let owner = LoopbackSocketOwner()
        return try await withTaskCancellationHandler {
            try await withCheckedThrowingContinuation {
                (continuation: CheckedContinuation<BoundedLoopbackResponse, Error>) in
                DispatchQueue.global(qos: .userInitiated).async {
                    do {
                        continuation.resume(returning: try performAuthenticatedExchange(
                            port: port, target: target, request: request,
                            body: requestBody, deadline: deadline, owner: owner
                        ))
                    } catch {
                        continuation.resume(throwing: error)
                    }
                }
            }
        } onCancel: {
            owner.shutdownNow()
        }
    }
}

#endif // os(macOS)
