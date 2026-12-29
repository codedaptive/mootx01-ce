/// Every field of `GlobalRecoveryTransitionIntent` an attacker could swap
/// between the moment the user confirms and the moment the recovery key signs.
///
/// The first nine were already covered by the pre-signing current-state guard.
/// The rest describe the replacement and candidate halves, which no guard
/// touched — they are the substitution surface the intent digest closes.
///
/// Two fields of the intent are absent, both because they cannot vary:
/// - `warning` — all three of its components are pinned by
///   `FullLossRecoveryWarningAcknowledgement.init`
///   (FullLossRecoveryWarningAcknowledgement.swift:19-26); any other value
///   throws rather than producing a substituted intent. Covered instead by
///   `warningAcknowledgementIsNotSubstitutable`.
/// - `candidatePolicyEpoch` — pinned to `currentPolicyEpoch + 1`
///   (GlobalRecoveryTransitionIntent.swift:69-70), so it cannot move on its
///   own. `epoch` moves the pair.
enum U6BIntentMutation: CaseIterable {
  case request
  case challenge
  case session
  case scope
  case generation
  case descriptor
  case epoch
  case commit
  case policy
  case appNamespace
  case estateID
  case replacementDeviceID
  case replacementCredentialID
  case replacementSigningPublicKey
  case replacementAgreementPublicKey
  case signingPossessionProof
  case agreementPossessionProof
  case candidateGenerationID
  case candidateSignedPolicyDigest
  case replacementRecoveryRecipient
  case recoveryEnvelopeDigest
  case candidateSemantics
}
