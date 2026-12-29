// SlotClaimTests+TransportFailures.swift
//
// SlotClaimTests (SlotRegistryTests.swift): a per-record save or fetch failure, or a
// missing result, surfaces transportFailure instead of a claimed slot.

import Testing
import Foundation
import CloudKit
@testable import ConvergenceKitCloudKit
import ConvergenceKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes

extension SlotClaimTests {

    /// A non-CAS per-record save failure must not be reported as a successful claim.
    @Test("per-record non-CAS failure surfaces transportFailure")
    func perRecordSaveFailureSurfacesTransportFailure() async {
        let db = FakeCloudKitDatabase()
        await db.failNextSaveResult(with: .networkFailure)
        let op = makeClaimOp(database: db, maxAttempts: 1)

        do {
            _ = try await op.claim(preferring: nil)
            Issue.record("expected transportFailure")
        } catch SyncError.transportFailure {
            // Correct: the server did not persist the slot.
        } catch {
            Issue.record("expected transportFailure, got \(error)")
        }
    }

    /// A missing per-record result is ambiguous and must fail closed.
    @Test("missing per-record save result surfaces transportFailure")
    func missingSaveResultSurfacesTransportFailure() async {
        let db = FakeCloudKitDatabase()
        await db.omitNextSaveResultOnce()
        let op = makeClaimOp(database: db, maxAttempts: 1)

        do {
            _ = try await op.claim(preferring: nil)
            Issue.record("expected transportFailure")
        } catch SyncError.transportFailure {
            // Correct: absence of an acknowledgement is not success.
        } catch {
            Issue.record("expected transportFailure, got \(error)")
        }
    }

    /// A per-record fetch failure is not evidence that the slot is free.
    @Test("per-record registry fetch failure surfaces transportFailure")
    func registryFetchFailureSurfacesTransportFailure() async {
        let db = FakeCloudKitDatabase()
        await db.failNextFetchResult(with: .networkFailure)
        let op = makeClaimOp(database: db, maxAttempts: 1)

        do {
            _ = try await op.claim(preferring: nil)
            Issue.record("expected transportFailure")
        } catch SyncError.transportFailure {
            // Correct.
        } catch {
            Issue.record("expected transportFailure, got \(error)")
        }
    }

    /// Missing requested fetch results are ambiguous and must fail closed.
    @Test("missing registry fetch result surfaces transportFailure")
    func missingRegistryFetchResultSurfacesTransportFailure() async {
        let db = FakeCloudKitDatabase()
        await db.omitNextFetchResultOnce()
        let op = makeClaimOp(database: db, maxAttempts: 1)

        do {
            _ = try await op.claim(preferring: nil)
            Issue.record("expected transportFailure")
        } catch SyncError.transportFailure {
            // Correct.
        } catch {
            Issue.record("expected transportFailure, got \(error)")
        }
    }
}
