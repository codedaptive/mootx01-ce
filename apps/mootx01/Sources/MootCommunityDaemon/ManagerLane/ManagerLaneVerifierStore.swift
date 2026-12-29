// ManagerLaneVerifierStore.swift
//
// The store protocol the gate loads and saves the manager lane verifier through.

/// Where the manager lane verifier is kept.
public protocol ManagerLaneVerifierStore: Sendable {
    /// The stored verifier, or nil when none has been saved.
    func load() async throws -> ManagerLaneVerifier?
    /// Replaces any stored verifier.
    func save(_ verifier: ManagerLaneVerifier) async throws
}
