// HTTPRequest+BearerToken.swift
//
// The `bearerToken` convenience accessor: the Bearer token read from the Authorization header.

import Foundation

extension HTTPRequest {
    /// The Bearer token from the Authorization header, or nil. Convenience only —
    /// the accept/reject decision is the consumer's, never this library's.
    /// The value must begin with the scalars "bearer ", folding ASCII A-Z only; the token is the
    /// remaining Unicode scalars with leading and trailing SP/HTAB removed.
    public var bearerToken: String? {
        guard let auth = headers["authorization"] else { return nil }
        let scalars = Array(auth.unicodeScalars)
        let prefix = Array("bearer ".unicodeScalars)
        guard scalars.count >= prefix.count,
              zip(scalars, prefix).allSatisfy({ Self.asciiLowercased($0.0) == $0.1 }) else { return nil }
        var token = scalars.dropFirst(prefix.count).drop { Self.headerOWS.contains($0) }
        while let end = token.last, Self.headerOWS.contains(end) { token.removeLast() }
        return String(String.UnicodeScalarView(token))
    }
}
