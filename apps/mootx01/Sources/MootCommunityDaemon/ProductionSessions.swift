// ProductionSessions.swift
// The production session revocation authority, a no-op (macOS with Security only).

import MootDaemonProvider

#if canImport(Security)
/// Production session revocation: a no-op, because no persistent session store
/// exists yet. Full revocation (e.g. of MCP sessions) is not implemented.
struct ProductionSessions: SessionRevocationAuthority {
    func revokeAllSessions() async { }
}
#endif
