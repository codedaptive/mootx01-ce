// HTTPReadAPI+OriginCheck.swift
//
// The Origin gate (MOOT_MGR_SPEC §13, Request gate): `isOriginAllowed` and the
// loopback-origin match it uses.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// True if the Origin header is acceptable for a request: absent, empty, or
    /// only SP/HTAB (curl / native fetch with no Origin), or a loopback origin. Any
    /// other origin is cross-origin and rejected (CSRF guard). `serve(_:)` applies
    /// this to every request, whatever its method or route.
    ///
    /// The value is trimmed of SP and HTAB only (S-672, `HTTPRequest.headerOWS`)
    /// and then lowercased. Any other whitespace (LF, CR, U+00A0, U+3000) stays in
    /// the value and is refused, including a value made only of it.
    ///
    /// The scheme+host prefix is matched exactly and the suffix validated to be
    /// empty or a port — this is equivalent to extracting the host and comparing
    /// it. Prefix-only comparison would accept attacker-owned names like
    /// `localhost.evil` or `127.0.0.1.evil` (the DNS-rebinding spoofing vector).
    static func isOriginAllowed(_ origin: String?) -> Bool {
        guard let origin else { return true }
        let lowered = origin.trimmingCharacters(in: HTTPRequest.headerOWS).lowercased()
        guard !lowered.isEmpty else { return true }
        return Self.isLoopbackOrigin(lowered)
    }

    /// True if `origin` (already lowercased) is an exact loopback origin.
    /// The check matches one of six canonical loopback scheme+host prefixes
    /// and then validates the suffix is empty (bare host) or a port (`:<digits>`).
    /// Prefix-only comparison would accept attacker-owned names like
    /// `localhost.evil` or `127.0.0.1.evil`; the suffix validation closes that gap.
    private static func isLoopbackOrigin(_ origin: String) -> Bool {
        [
            "http://127.0.0.1",
            "http://localhost",
            "https://127.0.0.1",
            "https://localhost",
            "http://[::1]",
            "https://[::1]",
        ].contains { prefix in
            guard origin.hasPrefix(prefix) else { return false }
            return Self.isValidOriginSuffix(String(origin.dropFirst(prefix.count)))
        }
    }
}
