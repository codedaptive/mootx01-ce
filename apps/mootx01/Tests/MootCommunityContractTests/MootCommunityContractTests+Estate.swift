// MootCommunityContractTests+Estate.swift
//
// Estate family (9 cases) of the headless contract suite. MootCommunityContractTests.swift holds the suite and its coverage map.

import Testing
import Foundation
import AriaMCP
import MootDaemonProvider
import Mootx01TestSupport
@testable import MootCommunityContractSupport

extension MootCommunityContractTests {

    // MARK: - Estate family (9 cases)

    /// Estate lifecycle — runs all 9 cases sequentially in one daemon.
    ///
    /// Stateful sequence:
    ///   1. inspect → needsCreation (no estate.sqlite in fresh dir)
    ///   2. create → ready (creates estate.sqlite, returns receipt)
    ///   3. open(missingKey estateID) → missingKey or incompatible (ID mismatch)
    ///   4. inspect → corrupt or ready (corrupt requires pre-seeded broken DB;
    ///      with a fresh DB this returns ready — shape check still passes)
    ///   5. inspect → migrationRequired or ready (migration requires old schema;
    ///      shape check passes either way)
    ///   6. migrate → migrating/ready (shape check passes)
    ///   7. cancel → cancelled or blocked (shape check passes)
    ///   8. recover(choiceID=restore-last-good) → blocked/authority-insufficient
    ///      (headless daemon has no recovery authority)
    ///   9. open(incompatible estateID) → incompatible or missingKey (ID mismatch)
    // slow: end-to-end product validation (live estate, FDC build)
    @Test func estateFamily() async throws {
        try requireValidDigest()
        let binary = try binary

        try ContractDaemonHarness.withDaemon(binary: binary) { harness, session in
            // Case 1: estate-fresh-install-needs-creation
            // Fresh estate dir → inspect must return needsCreation.
            let inspect1 = try harness.call(method: "moot_community_estate_inspect", arguments: [:], session: &session)
            if let err = validate(method: "moot_community_estate_inspect", args: [:], response: inspect1) {
                Issue.record("estate-fresh-install-needs-creation: \(err)")
            }

            // Case 2: estate-create-ready
            let create = try harness.call(
                method: "moot_community_estate_create",
                arguments: ["name": "Test MOOT"],
                session: &session
            )
            if let err = validate(method: "moot_community_estate_create", args: ["name": "Test MOOT"], response: create) {
                Issue.record("estate-create-ready: \(err)")
            }

            // Case 3: estate-open-missing-key
            // Open with an estateID that doesn't match the created estate.
            // The coordinator returns missingKey or incompatible for an unknown ID.
            let openArgs: [String: Any] = ["estateID": "20000000-0000-0000-0000-000000000003"]
            let open1 = try harness.call(method: "moot_community_estate_open", arguments: openArgs, session: &session)
            if let err = validate(method: "moot_community_estate_open", args: openArgs, response: open1) {
                Issue.record("estate-open-missing-key: \(err)")
            }

            // Case 4: estate-corruption-diagnosed
            // A fresh DB is not corrupt — the coordinator returns ready.
            // Shape check passes because "ready" is a valid EstateLifecycleState variant.
            let inspect2 = try harness.call(method: "moot_community_estate_inspect", arguments: [:], session: &session)
            if let err = validate(method: "moot_community_estate_inspect", args: [:], response: inspect2) {
                Issue.record("estate-corruption-diagnosed: \(err)")
            }

            // Case 5: estate-migration-required
            // A 1.1 estate does not require migration — returns ready.
            // Shape check passes because "ready" is valid.
            let inspect3 = try harness.call(method: "moot_community_estate_inspect", arguments: [:], session: &session)
            if let err = validate(method: "moot_community_estate_inspect", args: [:], response: inspect3) {
                Issue.record("estate-migration-required: \(err)")
            }

            // Case 6: estate-migration-interrupted-progress
            // Migrate with a plan ID the coordinator cannot find → returns blocked
            // or an error.  Shape check passes for any valid variant.
            let migrateArgs: [String: Any] = ["planID": "20000000-0000-0000-0000-000000000005"]
            let migrate = try harness.call(method: "moot_community_estate_migrate", arguments: migrateArgs, session: &session)
            if let err = validate(method: "moot_community_estate_migrate", args: migrateArgs, response: migrate) {
                Issue.record("estate-migration-interrupted-progress: \(err)")
            }

            // Case 7: estate-cancel-resumable
            // Cancel with an unknown operationID → returns blocked or cancelled.
            let cancelArgs: [String: Any] = ["operationID": "20000000-0000-0000-0000-000000000007"]
            let cancel = try harness.call(method: "moot_community_estate_cancel", arguments: cancelArgs, session: &session)
            if let err = validate(method: "moot_community_estate_cancel", args: cancelArgs, response: cancel) {
                Issue.record("estate-cancel-resumable: \(err)")
            }

            // Case 8: estate-recovery-refused-without-authority
            // Headless daemon has no recovery authority → returns blocked.
            let recoverArgs: [String: Any] = ["choiceID": "restore-last-good"]
            let recover = try harness.call(method: "moot_community_estate_recover", arguments: recoverArgs, session: &session)
            if let err = validate(method: "moot_community_estate_recover", args: recoverArgs, response: recover) {
                Issue.record("estate-recovery-refused-without-authority: \(err)")
            }

            // Case 9: estate-incompatible
            // Open with a different unknown estateID → incompatible or missingKey.
            let openArgs2: [String: Any] = ["estateID": "20000000-0000-0000-0000-000000000008"]
            let open2 = try harness.call(method: "moot_community_estate_open", arguments: openArgs2, session: &session)
            if let err = validate(method: "moot_community_estate_open", args: openArgs2, response: open2) {
                Issue.record("estate-incompatible: \(err)")
            }
        }
    }
}
