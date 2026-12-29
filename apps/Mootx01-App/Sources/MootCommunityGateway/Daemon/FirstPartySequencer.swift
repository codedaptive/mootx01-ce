// macOS-only, as FirstPartyDaemonAuthenticator is: iOS is embedded-only
// (EstatePlatformCapability.embeddedOnly) and has no resident provider.
#if os(macOS)

/// Owns one session's sequence stream.
///
/// An actor because `HTTPTransport` is `Sendable` and its seams are called from
/// arbitrary tasks. Each session owns exactly one UInt64 stream, and requests
/// start at 1 because 0 is not a legal sequence.
///
/// Overflow revokes rather than wraps: wrapping would restart the sequence
/// inside the server's replay window and make every subsequent request look
/// like a duplicate — a session that silently stops working rather than one
/// that fails cleanly.
actor FirstPartySequencer {
    private var sequence: UInt64 = 0

    /// True once the sequence space is exhausted and the session must be
    /// discarded.
    private(set) var isExhausted = false

    /// The next sequence, or `nil` when the stream is exhausted.
    ///
    /// This actor deliberately keeps NO notion of "the request in flight".
    /// Several requests can be in flight at once, so a single such field would
    /// describe whichever started most recently and would mis-bind every other
    /// response. Each request carries its own sequence in its own header, and
    /// that is the only place the response check reads it from.
    func next() -> UInt64? {
        guard sequence < UInt64.max else {
            isExhausted = true
            return nil
        }
        sequence += 1
        return sequence
    }
}

#endif // os(macOS)
