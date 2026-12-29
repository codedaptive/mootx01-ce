// fed_sig01_grant_signature_tests.rs
//
// FED-SIG-01 — Grant signature verification at the federated_recall boundary.
//
// federated_recall verifies each candidate grant's Ed25519 signature against
// the GRANTER's registered identity public key before any recall is performed.
// Trust derives from the estate registry (the manifest-persisted public key),
// not from any field in the grant blob — the same registered-key trust anchor
// as the F-3 pull() hardening in ConvergenceKit FederationSyncEngine.
//
// Four coverage points (mirrors Swift FED_SIG01_GrantSignatureTests):
//
//   (a) fed_sig01a — a grant carrying a forged (non-empty, invalid) signature
//       is rejected with CrossEstateReadRefused { reason: InvalidGrantSignature }.
//
//   (b) fed_sig01b — a grant signed with the granter's actual identity key
//       (the key pre-seeded in the estate manifest) recalls successfully.
//
//   (c) fed_sig01c — a grant carrying an empty signature (legacy pre-signing
//       behaviour) is allowed on the local in-process path (I-13 invariant)
//       with a logged warning. D9 migration posture.
//
//   (d) fed_sig01d — (regression) a correctly-signed grant remains verifiable
//       after the budget has been debited by one or more prior recalls.
//       Regression guard for the availability-denial bug: step 4.5 must verify
//       against the canonical initial budget (1.0) regardless of the current
//       persisted budget value.

mod budget_debit;
mod empty_signature;
mod forged_signature;
mod signed_grant;
mod support;
