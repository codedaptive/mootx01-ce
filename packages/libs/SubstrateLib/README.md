# SubstrateLib

SubstrateLib is the **orchestration layer** of the four-package substrate
split: the control surface that composes the three sub-packages into a
*writable* substrate. It depends on `SubstrateTypes` (value types),
`SubstrateKernel` (hot-path kernels), `SubstrateML` (cold-path
algorithms) and `IntellectusLib` (the telemetry floor).

The Swift package does not re-export the sub-packages; consumers depend on
them directly.

## What SubstrateLib holds

- **`AuditGate` (spec §5.3).** The write gate. `AuditGate.admit` checks
  the write against the frozen vocabulary (declared field, legal value,
  width), read-modify-writes it into the prior bitmaps, then checks the
  resulting state: a non-capture write (a prior exists) is validated by
  `RowStateAutomaton.validate` (legal transition plus the forbidden
  combinations, I-22; `AuditGate+Admit.swift:100`), while a capture
  (`prior == nil`) has no transition to validate and runs
  `ForbiddenCombinations.check` only (`AuditGate+Admit.swift:87-94`). It
  then computes a deterministic content ID over the wire fields (via
  `SubstrateKernel`'s `SHA256`) and returns one `AuditEvent` or a
  `GateViolation`. `VocabularyValidator.freeze` validates the vocabulary
  once, before any data exists. AuditGate lives here, not in
  SubstrateKernel, because it depends on the orchestration FSM. Source:
  `AuditGate.swift`, `AuditGate+Admit.swift`, `AuditGate+ContentID.swift`,
  `FieldSlot.swift`, `FieldWrite.swift`, `Vocabulary.swift`,
  `VocabularyError.swift`, `GateViolation.swift`,
  `GateViolation+CustomStringConvertible.swift`; Rust `rust/src/audit_gate.rs`
  and `rust/src/audit_gate/`.
- **`RowStateAutomaton` (spec §5.2).** The row-state transition tables,
  `validate(from:on:targetingFields:)`, `BitmapFields`, `TransitionKey`,
  and `ForbiddenCombinations.check` (I-22, S-1, S-2, S-4). Source:
  `RowStateAutomaton.swift`, `RowStateAutomaton+Transitions.swift`,
  `RowStateAutomaton+Validate.swift`, `TransitionKey.swift`,
  `BitmapFields.swift`; Rust `rust/src/row_state.rs` and `rust/src/row_state/`.
- **`Substrate` (spec §5.1).** The in-memory reference driver for the nine
  substrate verbs (capture, reanchor, mutate, withdraw, expunge, recall,
  propose, associate, learn), with `MutationKind` and `SubstrateError`.
  It is the scalar oracle for verb semantics. Source: `Verbs.swift`,
  `Substrate+Recall.swift`, `Substrate+Propose.swift`,
  `Substrate+Associate.swift`, `Substrate+Learn.swift`,
  `Substrate+MutationKind.swift`, `SubstrateError.swift`, `RowId.swift`; Rust
  `rust/src/verbs.rs` and `rust/src/verbs/`.
- **`MerkleHash` and `KeyedCommitment` (spec §5.4, §5.5).** The
  domain-separated SHA-256 Merkle content-integrity hash, the HMAC-SHA256
  keyed commitment for expunge provenance, and the `CommitmentAuditLog`
  G-Set. Source: `MerkleHash.swift`, `MerkleHash+Leaf.swift`,
  `MerkleVectorInput.swift`, `KeyedCommitment.swift`,
  `KeyedCommitmentAudit.swift`; Rust `rust/src/merkle_hash.rs` and
  `rust/src/merkle_hash/`, `rust/src/keyed_commitment.rs` and
  `rust/src/keyed_commitment/`.
- **Telemetry (spec §8).** The `substratelib.*` metric names and emit
  helpers. Source: `SubstrateLibTelemetry.swift` and the ten `emit*.swift`
  files; Rust `rust/src/substrate_lib_telemetry.rs` and
  `rust/src/substrate_lib_telemetry/`.

The Rust crate is `rust/src/lib.rs` plus the six modules named above
(each a `.rs` file and its directory), and nothing else.

## What the sub-packages hold

Depend on the owning sub-package for these types and operations:

| Types and operations | Package |
|---|---|
| `Fingerprint256`, `HLC` + `HLCGenerator`, `AuditEvent`, `LatticeAnchor`, `Row`, `NounType`, `RowState`, `RowVerb`, `RowStateError`, `ContentHash`, `MerkleRoot`, `MatrixF`/`MatrixC`/`MatrixO`/`MatrixT`, `SimHash`, `Hamming`, `ORReduce`, `BitwiseArithmetic`, `HyperplaneFamily`, `CountVector256`, `FNV`, `GSetAuditLog`, the recall value types (`RecallTypes.swift`), `ThreeDBitTensor` | `../SubstrateTypes/` |
| `PortableKernel` and its backends, `SHA256`, `HammingNN`, `BitField` | `../SubstrateKernel/` |
| `MatrixDecay`, `MomentSummary`, `BradleyTerryEstimator`, `NMFAlternatingLeastSquares` / `NMFDoubleFrobeniusSquared`, `FFT`, `EigenvalueCentrality`, `CommunityDetection`, `RandomWalks`, `AnomalyDetection`, `InformationTheory`, `LLMCalibrationCurve`, `TemporalCompression`, `AuditLogFold`, `PartialStateRecall`, `PairingHandshake`, `TierContributionFingerprint`, `TierAscendingQuery`, `ActionOutcomeMatrix`, `DPORReduction`, `FloatSimHash`, `LatticeDistance`, `CompositeDistance`, the feature extractors (`FeatureExtractors.swift`) | `../SubstrateML/` |

## Who depends on SubstrateLib

| Consumer | Swift | Rust | Uses |
|---|---|---|---|
| LocusKit | yes | yes | production: the gate (`AuditGate.admit`, `freeze`, the basis), the automaton (through `admit` and called directly), `MerkleHash` (the Estate Merkle rollup); production content-ID callers are Rust-only (`audit_gate::content_id`). Tests call content ID and `validate` in both ports; Swift's internal `AuditGate.contentID` is reachable via `@testable import SubstrateLib` |
| CorpusKit | yes | yes | `MerkleHash` |
| GeniusLocusKit | imported, resolved through LocusKit and CorpusKit | yes | Swift: the import names no SubstrateLib-owned symbol. Rust: only the re-exports `verbs::AuditEvent` in production (`coordinator.rs:10968`) and tests (including `tests/fact_identity_refresh_tests.rs:103`, `tests/rebuild_derived_accelerators_parity.rs:59`), and `row_state::RowVerb` in tests only (`tests/composed_recall_verbs.rs:43`) |
| CognitionKit | no | dev-dependency | `RowVerb` in one test |

No kit and no app constructs the `Substrate` reference driver or calls
`canTransition`, and nothing outside this package calls `KeyedCommitment`, in
either port.

If you only need a value type, a kernel, or an ML primitive, depend on
`SubstrateTypes`, `SubstrateKernel` or `SubstrateML` directly.

## Constitutional invariants enforced here

- **I-1 (verbatim rung is immutable):** no verb rewrites a row's content;
  it is set at capture and only set to nil at expunge (the bytes are not overwritten).
- **I-22 (forbidden combinations):** `ForbiddenCombinations.check` refuses
  a secret row that is exportable, and the S-1, S-2, S-4 safety
  invariants; the gate runs it on capture and on every mutation.
- **I-26 (gated genesis):** `AuditGate.admit` with `prior == nil` admits
  only a capture into `active` or `pending`.
- **I-27 (content-plus-HLC seal):** the gate's content ID binds the
  content to the full HLC, maker node id included.

`AGENTS.md` cites the enforcing line for each, in both ports.

## Building and testing

From the repository root, through `make`:

```
make test-one DIR=packages/libs/SubstrateLib          # Swift
make test-one DIR=packages/libs/SubstrateLib/rust     # Rust
make build-one DIR=packages/libs/SubstrateLib         # build only
```

`swift-tools-version:6.2`; platforms macOS 27 and iOS 27 (`Package.swift`).
The Rust crate targets edition 2021, `rust-version = "1.75"`.

## Cross-reference

- `AGENTS.md`: the lane guide (surface, internal map, invariants,
  Swift and Rust mapping, documentation drift).
- `docs/reference/SUBSTRATELIB_SPEC.md` and
  `docs/reference/SUBSTRATELIB_INTERFACE.md`: the contract and the API.
- `docs/engineering/HARNESS_REFERENCE.md` §6 and cookbook §20: the
  four-package split.
