// HTTPReadAPI+HostCheck.swift
//
// The Host gate (MOOT_MGR_SPEC §13, Request gate): `isLoopbackHost`, the
// DNS-rebinding guard.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// True if the Host header is acceptable: absent, empty, or only SP/HTAB
    /// (curl / native connections that omit Host), or exactly `127.0.0.1`,
    /// `localhost` or `[::1]` followed by nothing, or by `:` and one or more ASCII
    /// digits (port).
    ///
    /// The value is trimmed of SP and HTAB only (S-672, `HTTPRequest.headerOWS`)
    /// and lowercased first; any other whitespace (LF, CR, U+00A0, U+3000) stays in
    /// the value and is refused. What follows the loopback name goes through the
    /// same suffix rule as Origin (`isValidOriginSuffix`), so `localhost.evil`,
    /// `127.0.0.1.evil` and `[::1]evil` are refused: the remainder is neither empty
    /// nor `:digits`. An IPv6 literal is written in brackets in a Host value, so an
    /// unbracketed `::1` is refused as well.
    ///
    /// Called from `serve(_:)` for every request, to block DNS rebinding.
    static func isLoopbackHost(_ host: String?) -> Bool {
        guard let host = host?.trimmingCharacters(in: HTTPRequest.headerOWS).lowercased(),
              !host.isEmpty else {
            // Absent, or empty after the SP/HTAB trim: allow (curl / direct native
            // connections).
            return true
        }
        // The three names are not prefixes of one another, so at most one matches.
        return ["127.0.0.1", "localhost", "[::1]"].contains { name in
            guard host.hasPrefix(name) else { return false }
            return Self.isValidOriginSuffix(String(host.dropFirst(name.count)))
        }
    }
}
