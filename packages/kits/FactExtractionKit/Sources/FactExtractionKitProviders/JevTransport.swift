import Foundation
import FactExtractionKit

/// Sends one Jev request: `body` as the POST body to the fixed TypeSafe
/// endpoint with `bearer` as the bearer token, one request per connection.
/// The product's is `URLSessionJevTransport`; tests use a stub. Rust twin:
/// the `JevTransport` trait.
public protocol JevTransport: Sendable {
    /// The response to one POST.
    ///
    /// - Throws: `JevJudgeFailure` (or any error, which the judge treats as a
    ///   transport failure).
    func post(body: Data, bearer: String) async throws -> JevHTTPResponse
}
