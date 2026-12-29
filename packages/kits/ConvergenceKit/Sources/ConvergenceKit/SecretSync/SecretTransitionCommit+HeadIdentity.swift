import Foundation

extension SecretTransitionCommit {
    func headIdentityMatches(_ digest: SecretRecordDigest) -> Bool {
        recordDigest == digest
    }
}
