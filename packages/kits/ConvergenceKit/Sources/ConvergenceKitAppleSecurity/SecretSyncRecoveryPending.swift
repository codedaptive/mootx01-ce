import Foundation

struct SecretSyncRecoveryPending: Sendable {
  let handle: SecretSyncRecoveryConfirmationHandle
  /// Mutable for exactly one transition: `confirmBreakGlass` rebinds the
  /// break-glass branch to the confirmed intent digest. Enrollment and
  /// rotation branches are written once at `begin` and never change.
  var branch: SecretSyncRecoveryBranch
  /// The commitment `consume` admits against. `begin` writes the transcript
  /// hash for the branch as recorded there; `confirmBreakGlass` replaces it
  /// with the hash of the intent-bearing transcript, so from confirmation
  /// onward the only admissible transcript is the bound one.
  var transcriptCommitment: Data
  var phraseForReveal: String?
  var material: SecretSyncRecoveryDerivedMaterial?
  var state: SecretSyncRecoveryPendingState
}
