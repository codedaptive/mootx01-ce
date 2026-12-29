// InMemoryManagerLaneVerifierStore.swift
//
// A manager lane verifier store held in memory only.

/// A verifier store held in memory only.
public actor InMemoryManagerLaneVerifierStore: ManagerLaneVerifierStore {
    private var verifier: ManagerLaneVerifier?

    public init(_ initial: ManagerLaneVerifier? = nil) {
        verifier = initial
    }

    public func load() async throws -> ManagerLaneVerifier? { verifier }

    public func save(_ verifier: ManagerLaneVerifier) async throws {
        self.verifier = verifier
    }
}
