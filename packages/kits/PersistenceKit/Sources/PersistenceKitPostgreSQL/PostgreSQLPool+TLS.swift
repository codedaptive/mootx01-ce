// PostgreSQLPool+TLS.swift
//
// PostgreSQLPool TLS mode: the stronger of the DSN sslmode and the environment.

import Foundation
import PersistenceKit
@preconcurrency import PostgresNIO
import NIOPosix
import NIOSSL
import Logging

extension PostgreSQLPool {
    /// Resolve the TLS mode for a PostgreSQL connection from BOTH the DSN's
    /// `sslmode=` query parameter AND the `ARIA_MCP_POSTGRES_TLS` environment
    /// variable.
    ///
    /// The effective mode is the STRONGER (`max`) of the two sources. The env
    /// var may RAISE security above the DSN but never lowers what the operator's DSN
    /// requested: a DSN `sslmode` of `require`, `verify-ca` or `verify-full` is
    /// always honoured, so the DSN cannot be downgraded to a plaintext connection.
    /// Mapping to PostgresNIO's three TLS cases
    /// (`.disable` / `.prefer` / `.require`; certificate/hostname verification
    /// lives in the NIOSSLContext, so verify-ca/verify-full both map to
    /// `.require`):
    ///
    /// | effective sslmode        | PostgresNIO TLS        |
    /// |---|---|
    /// | `disable`                | `.disable` (plaintext) |
    /// | `allow` / `prefer`       | `.prefer`              |
    /// | `require` / `verify-ca` / `verify-full` / unknown | `.require` (fail closed) |
    ///
    /// An UNKNOWN DSN sslmode is treated as require-TLS (fail closed), never as
    /// disable — a typo must not silently drop to plaintext. An absent DSN
    /// sslmode + absent env var defaults to `.prefer` (the libpq default).
    static func parseTLSMode(host: String, dsnSSLMode: String?) throws
        -> PostgresConnection.Configuration.TLS
    {
        _ = host // reserved for future hostname-specific TLS policy
        let envValue = ProcessInfo.processInfo.environment["ARIA_MCP_POSTGRES_TLS"]?
            .trimmingCharacters(in: .whitespaces)
        switch Self.effectiveTLSDecision(dsnSSLMode: dsnSSLMode, envValue: envValue) {
        case .disable:
            return .disable
        case .prefer:
            return .prefer(try makeTLSContext())
        case .require:
            return .require(try makeTLSContext())
        }
    }

    /// The three PostgresNIO TLS outcomes. Extracted so the security decision
    /// (max-of-DSN-and-env, fail-closed on unknown) is unit-testable without a
    /// live server or a NIOSSLContext.
    enum TLSDecision: Equatable { case disable, prefer, require }

    /// Pure security decision: the stronger of the DSN `sslmode` and the
    /// `ARIA_MCP_POSTGRES_TLS` env value, mapped to a PostgresNIO outcome.
    /// The env may RAISE but never LOWER the DSN's requirement; an unknown DSN
    /// value fails closed to `.require`.
    static func effectiveTLSDecision(dsnSSLMode: String?, envValue: String?) -> TLSDecision {
        let envMode = TLSModeRank(envValue) ?? .prefer
        let effective: TLSModeRank
        if let dsnSSLMode {
            effective = max(TLSModeRank(dsnSSLMode) ?? .unknownRequireTLS, envMode)
        } else {
            effective = envMode
        }
        switch effective {
        case .disable: return .disable
        case .allow, .prefer: return .prefer
        case .require, .verifyCA, .verifyFull, .unknownRequireTLS: return .require
        }
    }

    /// Security ranking for libpq `sslmode` values (weakest → strongest).
    /// `unknownRequireTLS` is the conservative
    /// bucket for an unrecognised DSN value — ranked above the real modes so a
    /// typo fails closed to require-TLS.
    private enum TLSModeRank: Int, Comparable {
        case disable = 0
        case allow = 1
        case prefer = 2
        case require = 3
        case verifyCA = 4
        case verifyFull = 5
        case unknownRequireTLS = 6

        init?(_ raw: String?) {
            guard let raw = raw?.lowercased(), !raw.isEmpty else { return nil }
            switch raw {
            case "disable": self = .disable
            case "allow": self = .allow
            case "prefer": self = .prefer
            case "require": self = .require
            case "verify-ca": self = .verifyCA
            case "verify-full": self = .verifyFull
            default: return nil
            }
        }

        static func < (lhs: TLSModeRank, rhs: TLSModeRank) -> Bool {
            lhs.rawValue < rhs.rawValue
        }
    }

    /// Build a default TLS context for outgoing PostgreSQL connections.
    ///
    /// Uses `TLSConfiguration.makeClientConfiguration()` — verifies the
    /// server certificate against the platform trust store (Security.framework
    /// on macOS/iOS, OpenSSL on Linux). For environments with custom CAs, the
    /// caller can extend this by adding trust roots to the `TLSConfiguration`
    /// before constructing the context.
    private static func makeTLSContext() throws -> NIOSSLContext {
        let tlsConfig = TLSConfiguration.makeClientConfiguration()
        return try NIOSSLContext(configuration: tlsConfig)
    }
}
