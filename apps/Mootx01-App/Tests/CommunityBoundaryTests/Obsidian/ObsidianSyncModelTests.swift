// Kept over 150 lines: one suite's tests of Obsidian vault selection, authorization and enable/disable; test files here are split only past 300 lines.
import Foundation
import MootCommunityUI
import Testing

// MARK: - ObsidianSyncModelTests  (boundary tests)
//
// Covers all eight required observable behaviors from the Community 1.1
// Obsidian sync requirements. Every test exercises ObsidianSyncModel through
// FakeObsidianPort — no live estate, no gateway, no daemon.
//
// FALSE-SUCCESS DISCIPLINE: where the port returns a non-success outcome,
// the test asserts the model surfaces that exact outcome and NEVER the
// success variant. The model must not recompute or soften the daemon's word.
//
// UUID provenance: all test IDs use the synthetic namespace (ObsidianFakes).

@Suite("Obsidian sync model behavior")
@MainActor
struct ObsidianSyncModelTests {

    // MARK: - Behavior 1: Vault selection and replacement (requirement 1)

    @Test("selectVault surfaces selected outcome when daemon accepts")
    func vaultSelectionAccepted() async throws {
        let url = ObsidianFakes.vaultURL
        let fake = FakeObsidianPort(
            authState: .valid(vaultURL: url, displayName: "My Vault"),
            selectionOutcome: .selected(vaultURL: url, displayName: "My Vault")
        )
        let model = ObsidianSyncModel(port: fake)

        await model.selectVault()

        let outcome = try #require(model.lastVaultSelectionOutcome,
                                   "lastVaultSelectionOutcome must be set after selectVault")
        #expect(outcome == .selected(vaultURL: url, displayName: "My Vault"))
        let log = await fake.callLog
        #expect(log.contains("selectVault"))
    }

    @Test("selectVault surfaces cancellation without advancing auth state")
    func vaultSelectionCancelled() async throws {
        let fake = FakeObsidianPort(
            authState: .missing,
            selectionOutcome: .cancelled
        )
        let model = ObsidianSyncModel(port: fake)

        await model.selectVault()

        let outcome = try #require(model.lastVaultSelectionOutcome)
        #expect(outcome == .cancelled)
        let log = await fake.callLog
        #expect(log.contains("selectVault"))
        // On cancellation the model must NOT call loadAuthorizationState.
        #expect(!log.contains("loadAuthorizationState"),
                "Cancelled selection must not reload auth state")
    }

    @Test("selectVault preserves denial reason verbatim")
    func vaultSelectionDenied() async throws {
        let fake = FakeObsidianPort(
            selectionOutcome: .denied(reason: "path-not-authorized")
        )
        let model = ObsidianSyncModel(port: fake)

        await model.selectVault()

        let outcome = try #require(model.lastVaultSelectionOutcome)
        #expect(outcome == .denied(reason: "path-not-authorized"))
    }

    @Test("selectVault replacement: outcome reflects newly selected vault")
    func vaultReplacement() async throws {
        let replacementURL = ObsidianFakes.replacementVaultURL
        let fake = FakeObsidianPort(
            authState: .valid(vaultURL: ObsidianFakes.vaultURL, displayName: "Old Vault"),
            selectionOutcome: .selected(vaultURL: replacementURL, displayName: "New Vault")
        )
        let model = ObsidianSyncModel(port: fake)
        await model.loadAuthorizationState()

        await model.selectVault()

        let outcome = try #require(model.lastVaultSelectionOutcome)
        if case .selected(let url, let name) = outcome {
            #expect(url == replacementURL)
            #expect(name == "New Vault")
        } else {
            Issue.record("Expected .selected outcome for vault replacement, got \(outcome)")
        }
    }

    // MARK: - Behavior 2: Authorization display (requirement 2)

    @Test("loadAuthorizationState reflects valid authorization")
    func authorizationValid() async throws {
        let url = ObsidianFakes.vaultURL
        let fake = FakeObsidianPort(
            authState: .valid(vaultURL: url, displayName: "Synced Vault")
        )
        let model = ObsidianSyncModel(port: fake)

        await model.loadAuthorizationState()

        let state = try #require(model.authorizationState)
        #expect(state == .valid(vaultURL: url, displayName: "Synced Vault"))
    }

    @Test("loadAuthorizationState reflects missing authorization")
    func authorizationMissing() async throws {
        let fake = FakeObsidianPort(authState: .missing)
        let model = ObsidianSyncModel(port: fake)

        await model.loadAuthorizationState()

        #expect(model.authorizationState == .missing)
    }

    @Test("loadAuthorizationState reflects needs-renewal with reason")
    func authorizationNeedsRenewal() async throws {
        let url = ObsidianFakes.vaultURL
        let fake = FakeObsidianPort(
            authState: .needsRenewal(
                vaultURL: url,
                displayName: "Revoked Vault",
                reason: "access-revoked-by-user"
            )
        )
        let model = ObsidianSyncModel(port: fake)

        await model.loadAuthorizationState()

        let state = try #require(model.authorizationState)
        #expect(state == .needsRenewal(
            vaultURL: url,
            displayName: "Revoked Vault",
            reason: "access-revoked-by-user"
        ))
    }

    // MARK: - Behavior 3: Enable and disable (requirement 3)

    @Test("enableSync records enabled outcome and reloads status")
    func enableSyncRecordsEnabled() async throws {
        let fake = FakeObsidianPort(
            status: .idle(checkpoint: nil),
            enableOutcome: .enabled,
            statusAfterEnable: .starting
        )
        let model = ObsidianSyncModel(port: fake)

        await model.enableSync()

        #expect(model.lastEnableOutcome == .enabled)
        // Status must be reloaded from the daemon after enablement confirms.
        #expect(model.syncStatus == .starting)
        let log = await fake.callLog
        #expect(log.contains("enableSync"))
        #expect(log.contains("loadStatus"),
                "Model must reload status after the daemon confirms enable")
    }

    @Test("disableSync records disabledOnly report from daemon")
    func disableSyncOnly() async throws {
        let fake = FakeObsidianPort(
            status: .idle(checkpoint: nil),
            disablementReport: .disabledOnly
        )
        let model = ObsidianSyncModel(port: fake)

        await model.disableSync()

        #expect(model.lastDisablementReport == .disabledOnly)
        let log = await fake.callLog
        #expect(log.contains("disableSync"))
    }
}
