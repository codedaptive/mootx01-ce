// HTTPReadAPI+Auth.swift
//
// The Bearer-token check of the HTTP control surface.

import Foundation
import MootProductIdentity
import OSLog
import LoopbackHTTP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

extension HTTPReadAPI {
    // MARK: - Auth helpers

    /// Bearer-token check.
    ///
    /// Rejects a nil token, and every token while the control token is shorter
    /// than 16 characters (a short token is not a credential — treat the control
    /// surface as closed rather than guessable). The presented token goes to
    /// `constantTimeEqual` with no length check first.
    func isAuthorized(_ presented: String?) -> Bool {
        guard controlToken.count >= 16, let presented else { return false }
        return Self.constantTimeEqual(presented, controlToken)
    }

    /// String equality over UTF-8 bytes whose time depends only on the length of
    /// `presented`. It loops once over `presented`, comparing each byte with
    /// `secret`'s byte at the same index modulo `secret`'s length, and folds the
    /// byte differences and the length difference into one accumulator, with no
    /// early return. An empty `secret` equals only an empty `presented`.
    static func constantTimeEqual(_ presented: String, _ secret: String) -> Bool {
        let pb = Array(presented.utf8), sb = Array(secret.utf8)
        guard !sb.isEmpty else { return pb.isEmpty }
        var diff = pb.count ^ sb.count
        for i in 0..<pb.count { diff |= Int(pb[i] ^ sb[i % sb.count]) }
        return diff == 0
    }
}
