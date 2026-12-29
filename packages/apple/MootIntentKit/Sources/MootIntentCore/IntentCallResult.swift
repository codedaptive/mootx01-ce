import ServingLib

/// The call record a caller receives after one tool invocation.
public struct IntentCallResult: Sendable {
    /// Concatenated text from every content[].text block in the tool response.
    /// A transport failure carries the reason the connection gave instead.
    public let text: String
    /// The tools/call result's `structuredContent` block, verbatim, when the
    /// tool emitted one. The recall family does: an ARIA v2 envelope whose
    /// `data.results` array (search) or `data.memories` array (memory get and
    /// list) holds the rows. A search row carries `memory_id`, `subject`, and
    /// `excerpt`; `content` and `placement.room` appear only at memory-get
    /// depth `full`. `StructuredRecallResults.drawers(from:)`
    /// decodes that shape. Most tools do not emit one, and a transport failure
    /// carries none; both leave this nil. Entity construction reads
    /// THIS field, never `text`.
    public let structured: JSONValue?
    /// True when the call failed: a refusal, a transport failure, or a call
    /// that was never sent. Read `failureOrigin` to tell the three apart.
    public let isError: Bool
    /// Where the failure came from. Read it only when `isError` is true: the
    /// predicates below check `isError` first, so a success carrying any origin
    /// is neither a refusal, a transport failure, nor a not-sent failure.
    public let failureOrigin: IntentCallFailureOrigin

    /// `structured` defaults to nil because most tools answer in text only;
    /// conformances thread the block through whenever the response carries one.
    /// `failureOrigin` defaults to `.substrate`, so an error result that a
    /// conformance does not mark as a transport or not-sent failure reads as a
    /// refusal.
    public init(
        text: String,
        structured: JSONValue? = nil,
        isError: Bool,
        failureOrigin: IntentCallFailureOrigin = .substrate
    ) {
        self.text = text
        self.structured = structured
        self.isError = isError
        self.failureOrigin = failureOrigin
    }

    /// An error result for a call that got no answer. A conformance returns this
    /// when the connection drops, the call times out, or the outcome is unknown.
    public static func transportFailure(_ text: String) -> IntentCallResult {
        IntentCallResult(text: text, structured: nil, isError: true, failureOrigin: .transport)
    }

    /// An error result for a call that provably never left the app. A
    /// conformance returns this when it had no connection to send on, so the
    /// substrate never saw the call.
    public static func notSent(_ text: String) -> IntentCallResult {
        IntentCallResult(text: text, structured: nil, isError: true, failureOrigin: .notSent)
    }

    /// True when the call failed without an answer: the outcome is unknown
    /// (`.transport`) or the call never left the app (`.notSent`). Both count
    /// here (R-133) because the readers of this predicate
    /// (the throwing recall, the batch loops, the test-estate reset) react the
    /// same way to either: stop, and throw `IntentToolError.transportFailed`,
    /// never read the failure as a refusal. Only `throwIfFailed()` tells them apart.
    public var isTransportFailure: Bool {
        isError && (failureOrigin == .transport || failureOrigin == .notSent)
    }

    /// True when the call failed because it never left the app.
    public var isNotSent: Bool { isError && failureOrigin == .notSent }

    /// True when the substrate or the ARIA surface answered and declined.
    public var isRefusal: Bool { isError && failureOrigin == .substrate }

    /// Returns when the call succeeded. Otherwise throws the error that matches
    /// the origin: `IntentToolError.substrateRefused` for a refusal,
    /// `IntentToolError.transportFailed` for a transport failure, and
    /// `IntentToolError.notSent` for a call that never left the app. Throwing
    /// call sites use this one mapping, so the origins cannot be swapped at
    /// one site and kept right at another.
    public func throwIfFailed() throws {
        guard isError else { return }
        switch failureOrigin {
        case .substrate:
            throw IntentToolError.substrateRefused(text)
        case .transport:
            throw IntentToolError.transportFailed(text)
        case .notSent:
            throw IntentToolError.notSent(text)
        }
    }
}
