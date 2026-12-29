// SensitivityWriteGateTests+LedgerOrdering.swift: when a write fires the reward-trace dereference, against a tracking
// usage ledger.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

extension SensitivityWriteGateTests {

    // MARK: - Ledger ordering: refused write must not dereference

    /// A tracking ledger that counts `recordDereferenced` calls so the
    /// ledger-ordering test can assert the dereference did not fire.
    private actor TrackingMemoryUsageLedger: AriaV2MemoryUsageLedger {
        private(set) var dereferencedCallCount: Int = 0

        func recordSurfaced(_ memoryIDs: [UUID], estateID: UUID, callerID: String, at: Date) async {
            // Not under test — ignore.
        }

        func recordDereferenced(_ memoryIDs: [UUID], estateID: UUID, callerID: String, at: Date) async {
            dereferencedCallCount += 1
        }
    }

    /// Ledger-ordering proof: a refused write against a Restricted-sensitivity
    /// memory must NOT fire the reward-trace dereference write.
    ///
    /// This test drives `AriaV2MemoryMutations` directly (bypassing
    /// `ToolDispatcher`) so it can inject a tracking `AriaV2MemoryUsageLedger`
    /// and observe whether `recordDereferenced` was called.
    ///
    /// `dereferencedCallCount` remains 0 because `recordDereferenced` is only
    /// called inside the `do` block that follows the gate check.
    @Test func refusedWriteDoesNotDereferenceRestricted() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "swg-ledger-order")
        let handle = try await openEstate(in: kit, owner: owner)

        // Seed a restricted memory — above the default .elevated ceiling.
        let restricted = try await seed(
            "restricted — ledger-ordering probe",
            sensitivity: .restricted,
            in: handle,
            kit: kit
        )

        // Construct AriaV2MemoryMutations directly with a tracking ledger.
        // The context has the default maximumSensitivity = .elevated, so the
        // gate fires for the .restricted memory.
        let ledger = TrackingMemoryUsageLedger()
        let context = AriaV2MemoryOperationContext(
            estateID: handle.estateUUID,
            callerID: "test-caller",
            serverIdentity: "test-server",
            usageLedger: ledger
        )
        let mutations = AriaV2MemoryMutations(kit: kit, handle: handle, context: context)

        // Run a refused write.
        let result = try await mutations.update(arguments: JSONValue.object([
            "memory_id": JSONValue.string(restricted.id),
            "mutation": JSONValue.string("confirm"),
        ]))

        // Gate must have refused.
        #expect(isError(result),
            "refused write must set isError=true; got: \(result)")

        // Dereference must not have fired.
        let callCount = await ledger.dereferencedCallCount
        #expect(callCount == 0,
            "refused write against a Restricted memory must not dereference; dereferencedCallCount: \(callCount)")
    }

    // MARK: - Non-NotFound resolution failure still dereferences

    /// Resolution-failure dereference proof.
    ///
    /// A non-NotFound failure inside `gatedStoredMemoryID` — for example, the
    /// estate handle is not open in the supplied kit — must still fire the
    /// reward-trace dereference write.  The caller demonstrated entitlement by
    /// surfacing the row's id at recall time; a backend failure unrelated to
    /// sensitivity does not revoke it.
    ///
    /// Drive: create `AriaV2MemoryMutations` with a fresh `GeniusLocusKit` that
    /// has no estates open.  `gatedStoredMemoryID` calls
    /// `freshKit.getDrawers(in: handle, ids:hydrationLevel:)`, which throws
    /// `GeniusLocusKitError.estateNotOpen` — a non-
    /// MemoryNotFoundError.
    ///
    /// The inner `catch` clause fires the dereference before returning
    /// `unavailable`, so `dereferencedCallCount == 1` (the outer generic `catch`
    /// would return `refusal` without firing it).
    @Test func admittedResolutionFailureDereferences() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "swg-resolution-failure")
        let handle = try await openEstate(in: kit, owner: owner)

        // Seed a normal row to obtain a valid UUID.
        let normal = try await seed("resolution-failure dereference probe", in: handle, kit: kit)

        // A fresh kit with no estate open.  kit.getDrawers(in: handle,
        // ids:hydrationLevel:) throws GeniusLocusKitError.estateNotOpen — a
        // non-NotFound resolution failure.
        let freshKit = GeniusLocusKit()

        let ledger = TrackingMemoryUsageLedger()
        let context = AriaV2MemoryOperationContext(
            estateID: handle.estateUUID,
            callerID: "test-caller",
            serverIdentity: "test-server",
            usageLedger: ledger
        )
        // freshKit has no estate open for this handle.
        let mutations = AriaV2MemoryMutations(kit: freshKit, handle: handle, context: context)

        let result = try await mutations.update(arguments: JSONValue.object([
            "memory_id": JSONValue.string(normal.id),
            "mutation": JSONValue.string("confirm"),
        ]))

        // Non-NotFound resolution failure must return an error (unavailable).
        #expect(isError(result),
            "non-NotFound resolution failure must set isError=true; got: \(result)")

        // Dereference must have fired despite the resolution failure.
        let callCount = await ledger.dereferencedCallCount
        #expect(callCount == 1,
            "non-NotFound resolution failure must still dereference; dereferencedCallCount: \(callCount)")
    }

    // MARK: - Non-NotFound lower-kit failure still dereferences

    /// Lower-kit-failure dereference proof.
    ///
    /// An admitted write (gatedStoredMemoryID succeeds) that the lower kit then
    /// refuses for a reason unrelated to sensitivity must still fire the
    /// reward-trace dereference write.  The caller demonstrated entitlement at
    /// recall time; a state-transition failure at the lower layer does not
    /// revoke it.
    ///
    /// Drive: `update` with mutation `"reject"` on an active row.  LocusKit's
    /// state automaton admits only pending and contested rows for the reject
    /// transition; calling it on an active row throws `disciplineViolation`.
    /// `gatedStoredMemoryID` succeeds (normal row, within the default elevated
    /// ceiling), so the dereference fires before the lower-kit call, and then
    /// `kit.mutate` throws — the `update` function returns a refusal response.
    ///
    /// `recordDereferenced` is placed before `kit.mutate`, so
    /// `dereferencedCallCount == 1`; placing it after (success-only ordering) would
    /// leave it 0.
    @Test func admittedLowerFailureDereferences() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "swg-lower-failure")
        let handle = try await openEstate(in: kit, owner: owner)

        // Seed a normal active row — visible to the gate, but active → rejected
        // is not a valid state transition so kit.mutate throws disciplineViolation.
        let normal = try await seed("lower-failure dereference probe", in: handle, kit: kit)

        let ledger = TrackingMemoryUsageLedger()
        let context = AriaV2MemoryOperationContext(
            estateID: handle.estateUUID,
            callerID: "test-caller",
            serverIdentity: "test-server",
            usageLedger: ledger
        )
        let mutations = AriaV2MemoryMutations(kit: kit, handle: handle, context: context)

        // reject on an active row: gatedStoredMemoryID succeeds (normal, within
        // the default elevated ceiling), then kit.mutate throws disciplineViolation.
        let result = try await mutations.update(arguments: JSONValue.object([
            "memory_id": JSONValue.string(normal.id),
            "mutation": JSONValue.string("reject"),
        ]))

        // Lower-kit state-transition refusal must return an error.
        #expect(isError(result),
            "lower-kit disciplineViolation must set isError=true; got: \(result)")

        // Dereference must have fired before the lower-kit call returned.
        let callCount = await ledger.dereferencedCallCount
        #expect(callCount == 1,
            "admitted lower-kit failure must fire dereference; dereferencedCallCount: \(callCount)")
    }
}
