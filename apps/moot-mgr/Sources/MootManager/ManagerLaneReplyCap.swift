// ManagerLaneReplyCap.swift
//
// The size caps on manager-lane reply bodies. The lane's authentication replies
// are small JSON objects (an exchange id and server-first message, a server-final
// message and token, a ping result, a refusal code), so a body past `limit` is not
// the daemon's answer. A JSON-RPC call's reply carries a method's result and gets
// `callLimit`; a body past that is refused rather than read. Reading a reply whole
// with no cap would let whatever holds the port make moot-mgr buffer without bound.

import Foundation

enum ManagerLaneReplyCap {
    /// 16 KiB: far above any lane reply, small enough to hold in memory.
    static let limit = 16_384
    /// 1 MiB: the cap on a JSON-RPC call's reply (`ManagerLaneWire.rpcRequest`).
    static let callLimit = 1_048_576

    /// The body was over its cap, by its announced length or by what arrived.
    struct TooLarge: Error, Equatable {}

    /// Collect a reply body of at most `limit` bytes. `expectedLength` is the
    /// announced length, -1 when unknown; one over `limit` throws before any byte
    /// is read, and the stream throws as soon as byte `limit + 1` arrives.
    static func collect<S: AsyncSequence>(
        _ bytes: S, expectedLength: Int64, limit: Int = ManagerLaneReplyCap.limit
    ) async throws -> Data where S.Element == UInt8 {
        guard expectedLength <= Int64(limit) else { throw TooLarge() }
        var body = Data()
        for try await byte in bytes {
            guard body.count < limit else { throw TooLarge() }
            body.append(byte)
        }
        return body
    }
}
