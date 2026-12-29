import Foundation

/// A nonlocal source of the latest policy/head commitment.
///
/// Local database state cannot conform implicitly. The kit ships no conformer:
/// callers supply one, such as an enrolled peer or a recovery checkpoint.
public protocol ExternalBootstrapFreshnessAnchor: Sendable {
    func latestCommitment(
        for scopeID: SecretScopeID
    ) async throws -> SecretBootstrapFreshnessCommitment
}
