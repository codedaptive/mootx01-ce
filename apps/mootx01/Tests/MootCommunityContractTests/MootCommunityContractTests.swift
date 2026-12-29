// MootCommunityContractTests.swift
//
// Remaining headless contract families; review validation and static fixture checks
// live in their respective Validation and Integration test targets.
//
// Each family test sends hand-written calls to a REAL mootx01-daemon-contract-host
// subprocess in headless mode.  No fixture playback: every response comes from the live
// dispatcher, and is validated against the contract type definitions (ShapeValidator) and
// cross-field invariants (semanticChecks).  Not every fixture case has a live call (the
// review family, in the validation target, exercises 10 of its 14); every case in
// apps/mootx01/Contracts/community-1.1/fixtures/ is checked statically by
// fixturesCoverRequiredScenariosAndEveryEndpoint (integration target) and verify_contract.py.
//
// COVERAGE MAP (50 cases; the 14 review cases are in the validation target):
//   identity:  2 cases  — identity-exact-match, identity-digest-mismatch (client-side)
//   estate:    9 cases  — needsCreation, create-ready, open-missingKey, corrupt,
//                         migrationRequired, migrating, cancel, recovery-refused,
//                         incompatible
//   capture:   5 cases  — choices, applied, retry, stale-destination-refused,
//                         lan-privacy-escalation-refused
//   obsidian: 10 cases  — authorization-missing, vault-selected, enabled,
//                         synchronizing, revoked-interrupted, retry-restarted,
//                         retry-refused-terminal, policy-exclusion-blocked,
//                         disable-preserves, authorization-needs-renewal
//   transfer: 15 cases  — import-source, import-plan, unsupported-refused,
//                         import-submitted, stale-plan-denied, export-destination,
//                         export-scopes, export-plan, export-submitted,
//                         running-job, interrupted-waiting, exact-retry-completion,
//                         cancel-before-commit, cancel-during-commit,
//                         permission-loss-at-execute
//   lan:       9 cases  — default-off, policy, start-confirmed, start-refused,
//                         network-interrupted, expired-credential, eligibility-refresh,
//                         eligibility-refresh-refused, stop
//
// NEGATIVES (additional):
//   N-01: unknown method → methodNotFound (-32601)
//   N-02: unknown argument field → invalidParams (-32602)
//
// BINARY LOCATION:
//   The daemon binary is located by contractHostBinary() (MOOT_CONTRACT_TEST_DAEMON
//   env var, or the executable found by walking up from the test products). If absent, daemon-dependent
//   tests fail: the test target depends on the contract-host executable.
//
// FIXTURE DIGEST:
//   Fixture-family tests verify the bundle digest before running. A mismatch
//   fails those tests because the fixtures diverged from the frozen contract.
//
// FILE LAYOUT:
//   This file holds the suite; each family's test lives in a
//   MootCommunityContractTests+<Family>.swift extension file beside it.

import Testing
import Foundation
import AriaMCP
import MootDaemonProvider
import Mootx01TestSupport
@testable import MootCommunityContractSupport

// MARK: - Suite

/// Headless contract conformance harness.
@Suite(.sharedContractDaemon)
struct MootCommunityContractTests: ContractTestContext {
}
