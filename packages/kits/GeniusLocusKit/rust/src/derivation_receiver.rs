//! Domain acceptance for transported P03/P11/P09/P10 results. ConvergenceKit
//! moves declared rows; this receiver alone decides local visibility.

mod accept_received;
mod accept_transferred_derivation;
mod decided;
mod derivation_receiver_policies;
mod derivation_receiver_report;
mod derivation_transfer_tables;
mod fields;
mod lattice_receiver_profile;
mod policies_install;
mod qualification_proof;
mod receive_error;
mod received_canonical_facts;
mod received_fact_rows;
mod received_kg_facts;
mod receiver_local_operational_bits;
mod reconcile;
mod restore;
mod snapshot;
mod validate_artifact;
mod validate_qualification_exclusions;

pub use derivation_receiver_policies::DerivationReceiverPolicies;
pub use derivation_receiver_report::DerivationReceiverReport;
pub use derivation_transfer_tables::DerivationTransferTables;
pub use lattice_receiver_profile::LatticeReceiverProfile;
pub(crate) use qualification_proof::QualificationProof;
pub(crate) use receive_error::ReceiveError;
#[cfg(test)]
pub(crate) use received_canonical_facts::received_canonical_facts_fields;
pub(crate) use received_fact_rows::received_fact_rows;
pub(crate) use receiver_local_operational_bits::RECEIVER_LOCAL_OPERATIONAL_BITS;
pub(crate) use validate_qualification_exclusions::validate_qualification_exclusions;

#[cfg(test)]
mod template_payload_receiver_tests;

#[cfg(test)]
mod source_attribution_receiver_tests;

/// A transferred fact's refresh-written fields are checked against the source
/// and the result's package.
#[cfg(test)]
mod transferred_fact_field_tests;

/// The fact-result wire form from the shared fixture, read at both of its
/// filing instants (sub-second and whole-second): the receiver's row check
/// accepts it against a row filed at that instant's milliseconds. A different
/// `filedAt` is refused, and a missing or non-numeric one is invalid at preparation.
#[cfg(test)]
mod fact_artifact_filed_at_tests;

/// The receive entry point's rules, read from the shared fixture
/// `Tests/Fixtures/adr032033/P14-duplicate-key-artifacts.json`: a key named
/// twice in any object, a non-ASCII key at a declared
/// dictionary position, and text the rules refuse (a leading byte-order mark,
/// a comma before `}` or `]`). Every refused case fails the entry point and the receiver's read of
/// its document (`received_kg_facts`, or the envelope decode) and, for
/// `facts-v1`, the artifact check; every accepted case passes them. An envelope
/// with a duplicated key is invalid at `DerivationStore::result`.
#[cfg(test)]
mod duplicate_key_tests;

/// A received fact missing a required key (`id`,
/// `subject`, `predicate`, `object`, `sourceDrawerID`, `filedAt`), read from
/// the shared fixture `Tests/Fixtures/adr032033/P14-missing-key-artifacts.json`
/// Every case is refused by the fact read
/// and, for `facts-v1`, by the artifact check; both bases pass them. Next to
/// each refusal, the bare `Value` read is shown taking the key as absent,
/// which a loose read would store as "" or 0.
#[cfg(test)]
mod missing_key_tests;

/// The receiver verbs' refusals, in their order. A quiesced estate given to
/// `reconcile_derived_artifacts`, `rewind_derivation_acceptance` or
/// `accept_transferred_derivation` is `EstateQuiesced`, whatever the limit;
/// then reconcile checks its limit (1..=256), even on a stale handle; then a
/// stale estate handle (closed, or never opened) is the error `estate not open`.
#[cfg(test)]
mod stale_handle_tests;

/// The exclusion-reason proof across ports. The shared fixture
/// `Tests/Fixtures/adr032033/P14-exclusion-cross-port.json` holds two envelope
/// lists, as each port writes them. `rustProduced` is a chunk qualification, a
/// template selection and a fact result whose reason (`qualified-routing-v3:`
/// around a scoped v2 clause) cites both. `swiftProduced` is a chunk
/// qualification and a fact result whose reason (a scoped v2 clause) cites it.
/// This port checks that `rustProduced` is what it writes, accepts the Swift
/// receipts through the receiver policy derived from one base classifier policy,
/// then accepts the Swift fact result proof and counts its exclusions current
/// against the same base key.
///
/// The Swift fact result files under this port's typed work key revision, so a
/// receiver configured from the fixture's `receiverConfiguration` accepts it
/// through its policy step. Its exclusions count as current against the
/// whole-source key this port computes from the fixture's identity inputs
/// (`a_configured_receiver_accepts_the_swift_fact_result`).
#[cfg(test)]
mod exclusion_cross_port_tests;
