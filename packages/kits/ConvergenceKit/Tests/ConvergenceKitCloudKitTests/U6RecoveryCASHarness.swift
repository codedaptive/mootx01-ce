// U6RecoveryCASHarness: a policy store with the current head published and a recovery candidate staged.
import ConvergenceKit
import Foundation
import Testing
@testable import ConvergenceKitCloudKit

struct U6RecoveryCASHarness {
    let fixture: U6RecoveryPolicyFixture
    let database: U5ScriptedDatabase
    let store: SecretSyncCloudKitPolicyStore
    let attemptsBeforeRecovery: Int

    static func make(now: UInt64) async throws -> U6RecoveryCASHarness {
        let fixture = try U6RecoveryPolicyFixture.make()
        let database = U5ScriptedDatabase()
        let store = SecretSyncCloudKitPolicyStore(
            database: database,
            digester: U5PolicyFixture.digester,
            recoveryTimeSource: { now }
        )
        try await store.appendStagedPolicy(fixture.current.entry)
        _ = try await store.compareAndAdvance(
            U5PolicyFixture.precondition(fixture.current, expected: nil)
        )
        try await store.appendStagedPolicy(fixture.entry)
        return U6RecoveryCASHarness(
            fixture: fixture,
            database: database,
            store: store,
            attemptsBeforeRecovery: await database.headCASAttemptCount
        )
    }
}
