// SecretSyncFreshnessAuthority.swift
//
// The normal-path freshness authorities SecretSyncFreshnessTransport accepts.

import ConvergenceKit

/// Provenance-bearing normal-path freshness authorities.
public enum SecretSyncFreshnessAuthority: Sendable {
    case protectedLocal(any SecretSyncProtectedHeadProviding)
    case authenticatedTrustedPeer(any ExternalBootstrapFreshnessAnchor)
}
