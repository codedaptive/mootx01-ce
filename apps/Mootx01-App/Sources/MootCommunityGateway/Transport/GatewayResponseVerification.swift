import Foundation

/// Verifies an authenticated response BEFORE its body is parsed.
///
/// Handed the request AS SENT, the raw HTTP status, the exact `Content-Type` the
/// server sent (empty when it sent none), the response headers (lowercased names
/// — this is where the presented MAC lives), and the exact body bytes. Those are
/// precisely what a response MAC covers, plus the credential presenting it. It
/// throws to reject.
///
/// The sent request is passed so the verifier can bind the answer to THIS
/// question without consulting shared state. A verifier that instead asked a
/// sequencer for "the current sequence" would read whichever request most
/// recently started — so with two requests in flight, the response to the first
/// would be checked against the second's sequence and rejected despite being
/// authentic. Reading the sequence back off the request that carried it makes
/// the binding structural rather than a matter of timing.
///
/// Ordering is the whole point. `JSONValue.parse` on an unverified body means a
/// parser has already consumed attacker-controlled input before anything
/// established that the peer holds the session key. The verification therefore
/// runs on raw bytes, and the parse happens only after it returns.
public typealias GatewayResponseVerification = @Sendable (
    _ sentRequest: URLRequest, _ status: Int, _ contentType: String,
    _ headers: [String: String], _ body: Data
) async throws -> Void
