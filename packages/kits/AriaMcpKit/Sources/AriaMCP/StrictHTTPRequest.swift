// StrictHTTPRequest.swift
import Foundation

/// A first-party request parsed WITHOUT loss.
///
/// `LoopbackHTTP.HTTPRequest` is the right shape for the third-party lane and
/// the wrong shape here, in two ways that both matter to a MAC:
///
/// 1. it collapses duplicate header lines last-wins, so a duplicated
///    authentication header is invisible rather than refusable; and
/// 2. it skips a header line without a colon, ignores `Transfer-Encoding`, and
///    truncates a body whose `Content-Length` is above the cap, where
///    `StrictHTTPParser` refuses all three — so the bytes that reach a consumer
///    are not necessarily the request that arrived.
///
/// A MAC-bearing header has to be judged as transmitted, so the first-party lane
/// parses its own; the third-party lane keeps `LoopbackHTTP`'s behaviour.
public struct StrictHTTPRequest: Sendable, Equatable {
    public let method: String
    /// The request target exactly as it appeared on the request line, including
    /// any query string. Compared whole: the lane has one legal target.
    public let requestTarget: String
    public let headers: [StrictHeaderField]
    public let body: Data

    public init(method: String, requestTarget: String, headers: [StrictHeaderField], body: Data) {
        self.method = method
        self.requestTarget = requestTarget
        self.headers = headers
        self.body = body
    }

    /// All values for `name`, in wire order. Returns every occurrence, which is
    /// the point of this type.
    public func values(for name: String) -> [String] {
        headers.filter { $0.name == name }.map(\.value)
    }

    /// The single value for `name`, or `nil` if it is absent OR duplicated.
    ///
    /// Duplication is an error rather than a last-wins choice: two spellings of
    /// one authentication input is a disagreement, and a lane that silently
    /// picks one has picked for the attacker.
    public func singleValue(for name: String) -> String? {
        let all = values(for: name)
        return all.count == 1 ? all[0] : nil
    }
}
