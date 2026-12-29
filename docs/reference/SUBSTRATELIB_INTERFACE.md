---
title: SubstrateLib Interface
version: 5.0.1
status: active
date: 2026-12-09
description: Public API surface for SubstrateLib in both the Swift and Rust ports.
spec_type: kit
authors: MOOTx01 maintainers
relates_to:
  - docs/reference/SUBSTRATELIB_SPEC.md
  - docs/reference/SUBSTRATETYPES_INTERFACE.md
  - docs/reference/SUBSTRATEKERNEL_INTERFACE.md
  - docs/reference/SUBSTRATEML_INTERFACE.md
---

# SubstrateLib Interface

## § 1: Package layout

**Swift:** `packages/libs/SubstrateLib/`

- `Sources/SubstrateLib/`: 40 files, grouped by concern (the `X+Y.swift`
  extensions and one-type files sit beside the main file):
  - `Verbs.swift`: the stateful `Substrate` verb driver (`SubstrateError`,
    nested `MutationKind` and the `RowId` typealias are in
    `SubstrateError.swift`, `Substrate+MutationKind.swift` and `RowId.swift`).
    All nine verb methods take `ts: Double = 0.0`, caller-supplied
    epoch seconds for telemetry; the eight mutating verbs also
    default `actor`.
  - `RowStateAutomaton.swift`: `RowStateAutomaton` (`canTransition`) and
    `ForbiddenCombinations`; `RowStateAutomaton+Transitions.swift`: the
    transition table and `transition`; `RowStateAutomaton+Validate.swift`:
    `validate`; `BitmapFields.swift`; `TransitionKey.swift`.
  - `AuditGate.swift`: the `AuditGate` enum; `AuditGate+Admit.swift`:
    `AuditGate.admit`; `AuditGate+ContentID.swift`: `contentID`;
    `FieldSlot.swift` (+ nested `Column`), `FieldWrite.swift`,
    `Vocabulary.swift` (`Vocabulary`, `VocabularyValidator`),
    `VocabularyError.swift`, `GateViolation.swift`.
  - `SubstrateLibTelemetry.swift`: `SubstrateLibMetric` constants
    (public per § 2; `internal` in the code, SPEC § 9 BUG-8); the
    `@inline(__always)` internal emit helpers are one per `emit*.swift` file.
  - `MerkleHash.swift`: `MerkleHash` enum (`interior(childHashes:)`,
    `interior(childRoots:)`, `tombstone`; `canonicalLeafBytes` is
    `internal`); `MerkleHash+Leaf.swift`: `leaf`; `MerkleVectorInput.swift`:
    `MerkleVectorInput` struct.
    the node-integrity contract §16.
  - `KeyedCommitment.swift`: `KeyedCommitment` enum (HMAC-SHA256
    commitment), `KeyedCommitmentValue` struct. the node-integrity contract §17.
  - `KeyedCommitmentAudit.swift`: `KeyedCommitmentAuditEntry`
    struct, `CommitmentAuditLog` G-Set CRDT. the node-integrity contract §17.
  - `SubstrateErrorText.swift`: `SubstrateError` `description`
    (`CustomStringConvertible`) and `errorDescription` (`LocalizedError`):
    the developer-facing text table (§ 2).
- `Tests/SubstrateLibTests/`: unit and telemetry tests (§ 5).
- `Package.swift`: depends on `SubstrateTypes`, `SubstrateKernel`,
  `SubstrateML`, `IntellectusLib` (telemetry floor; see
  `docs/engineering/STANDARD_CODE_AUTHORING_PRACTICE.md#dependency-manifest-rule`).

**Rust:** `packages/libs/SubstrateLib/rust/`

- `src/lib.rs`: crate root; re-exports `substrate_lib_telemetry::metric`
  as `substrate_lib::metric`.
- `src/verbs.rs`: verbs module (stateful `Substrate` driver,
  `SubstrateError`, `MutationKind`, `can_transition`). All nine verb
  methods take `ts: f64` with no default; callers pass `0.0` for
  non-telemetry.
- `src/row_state.rs`: automaton logic (`transition`/`validate`,
  `TransitionKey`, `BitmapFields`, `check_forbidden_combinations`;
  the value-type enums live in `substrate-types/rust/src/row_state.rs`).
- `src/audit_gate.rs`: `admit`, `FieldSlot`, `FieldWrite`,
  `Vocabulary`, `VocabularyError`, `Column`, `GateViolation`,
  `basis`, `freeze`, `recorded_event_names`, `content_id`.
- `src/substrate_lib_telemetry.rs`: `metric` module (10 `&str`
  metric name constants) and `#[inline(always)]` `pub fn` emit
  helpers.
- `src/merkle_hash.rs`: `MerkleVectorInput` struct and the public
  functions `leaf()`, `interior()`, `interior_roots()`,
  `tombstone()`; `canonical_leaf_bytes()` is `pub(crate)`.
  the node-integrity contract §16.
- `src/keyed_commitment.rs`: `KeyedCommitmentValue` struct,
  `commit()` function, `KeyedCommitmentAuditEntry` struct,
  `CommitmentAuditLog` struct. the node-integrity contract §17.
- `tests/`: conformance vectors + telemetry integration tests
  (`substrate_lib_telemetry_tests.rs`).
- `Cargo.toml`: depends on `substrate-types`, `substrate-kernel`,
  `substrate-ml`, `intellectus-lib` (see
  `docs/engineering/STANDARD_CODE_AUTHORING_PRACTICE.md#dependency-manifest-rule`).

Rust re-exports substrate-types types at module paths inside this
crate, and consumers import them from there: `row_state::{RowState,
RowStateError, RowVerb}` (`row_state.rs:26`), `verbs::RowState`
(`verbs.rs:7`), `verbs::{LatticeAnchor, NounType}` (`verbs.rs:11`),
`verbs::{Row, RowId}` (`verbs.rs:19`) and `verbs::AuditEvent`
(`verbs.rs:34`). The types themselves are documented in
`SUBSTRATETYPES_INTERFACE.md`. Swift has no equivalent: Swift
consumers import SubstrateTypes. Removal of these Rust re-exports is
pending a ruling.

Naming differs by port convention; behavior is bit-identical
(SPEC § 7), except where SPEC § 9 lists a known defect.

## § 2: Public types

### `Substrate`, `SubstrateError`

The in-memory reference verb-driver struct + its error surface. SPEC § 5.1.

**Swift:**

`Substrate` is a STATEFUL reference verb-driver struct (an in-memory
estate: rows, audit events, the F/O/T matrices, and the HLC). Verb
methods are `mutating` and return `Result<_, SubstrateError>`; they
take raw `Int64` bitmaps, not `BitmapFields`. Each mutating verb takes the
next HLC stamp (`HLC.advanced()`, SubstrateTypes; R-295) after its
precondition checks and before any write; when the clock has no successor
it returns `counterExhausted` and leaves the `Substrate` wholly unchanged
(SPEC § 5.1).

```swift
public enum SubstrateError: Error, Equatable {
    case invalidStateTransition(from: RowState, to: RowState, verb: String)
    case missingLatticeAnchor
    case invalidNounType
    case rowNotFound(UUID)
    case forbiddenStateCombination(String)
    case alreadyTombstoned(UUID)
    case counterExhausted(HLCError)  // the HLC has no next stamp; the verb wrote nothing
    case proposalRequired  // Swift only: declared with text; no verb produces it
    case nonProposalCannotUseProposalVerb  // Swift only: declared with text; no verb produces it
}

public struct Substrate {
    public let estateUuid: UUID
    public var rows: [UUID: Row]
    public var auditEvents: [AuditEvent]   // appended; treat as G-Set
    public var matrixF: MatrixF
    public var matrixO: MatrixO
    public var matrixT: MatrixT
    public var hlc: HLC
    public var rowCountActive: Int64
    public init(estateUuid: UUID, hlc: HLC)

    // Every mutating verb is @discardableResult.
    public mutating func capture(
        nounType: NounType,
        adjectiveBitmap: Int64, operationalBitmap: Int64, provenanceBitmap: Int64,
        latticeAnchor: LatticeAnchor,
        fingerprint: Fingerprint256,
        lineageId: UUID? = nil, content: Data? = nil,
        actor: String = "capture", ts: Double = 0.0
    ) -> Result<UUID, SubstrateError>

    public mutating func reanchor(
        rowId: UUID, newLatticeAnchor: LatticeAnchor,
        actor: String = "reanchor", ts: Double = 0.0
    ) -> Result<(), SubstrateError>

    /// Refuses a new state raw that no `RowState` declares, with
    /// `forbiddenStateCombination("unknown state raw N")`, before the
    /// transition check; the row is left untouched. Rust `mutate` refuses
    /// the same input.
    public mutating func mutate(
        rowId: UUID, mutationKind: MutationKind,
        newAdjectiveBitmap: Int64,
        newOperationalBitmap: Int64? = nil, newProvenanceBitmap: Int64? = nil,
        actor: String = "mutate", ts: Double = 0.0
    ) -> Result<(), SubstrateError>

    public mutating func withdraw(rowId: UUID, actor: String = "withdraw",
                                  ts: Double = 0.0) -> Result<(), SubstrateError>

    public mutating func expunge(rowId: UUID, reason: String,
                                 actor: String = "expunge",
                                 ts: Double = 0.0) -> Result<(), SubstrateError>

    public func recall(matching predicate: (Row) -> Bool,
                       asOf hlc: HLC? = nil, ts: Double = 0.0) -> [Row]

    public mutating func propose(
        adjectiveBitmap: Int64, operationalBitmap: Int64, provenanceBitmap: Int64,
        latticeAnchor: LatticeAnchor, fingerprint: Fingerprint256,
        actor: String = "mcp_agent", ts: Double = 0.0
    ) -> Result<UUID, SubstrateError>

    public mutating func associate(
        rowA: UUID, rowB: UUID, signalSourcesBitset: UInt16, weight: Float,
        adjectiveBitmap: Int64, operationalBitmap: Int64, provenanceBitmap: Int64,
        latticeAnchor: LatticeAnchor, fingerprint: Fingerprint256,
        actor: String = "dreaming_daemon", ts: Double = 0.0
    ) -> Result<UUID, SubstrateError>

    public mutating func learn(
        adjectiveBitmap: Int64, operationalBitmap: Int64, provenanceBitmap: Int64,
        latticeAnchor: LatticeAnchor, fingerprint: Fingerprint256,
        actor: String = "learn", ts: Double = 0.0
    ) -> Result<UUID, SubstrateError>

    /// The named mutation operations the `mutate` verb dispatches on
    /// (nested enum). Raw values are the wire tokens.
    public enum MutationKind: String {
        case confirm, reject, contest, supersede
        case automatedConfirm = "automated_confirm"
        case decay, expire
        case lineageAdvance = "lineage_advance"
        case actuatorConfirm = "actuator_confirm"
    }
}
```

**Rust:** `Substrate` is likewise a stateful `struct` with `&mut self`
verb methods (capture/reanchor/mutate/withdraw/expunge/recall/propose/
associate/learn) and a flat `MutationKind` enum (`token()` for the wire
string). `SubstrateError` carries the seven shared cases. Swift also declares
`proposalRequired` and `nonProposalCannotUseProposalVerb`, which Rust has no
counterpart for. Both carry Swift-only text (the table in this section), and
no verb produces either one.

```rust
pub enum SubstrateError {
    InvalidStateTransition { from: RowState, to: RowState, verb: String },
    MissingLatticeAnchor,
    InvalidNounType,
    RowNotFound(RowId),
    ForbiddenStateCombination(String),
    AlreadyTombstoned(RowId),
    CounterExhausted(HLCError),  // the HLC has no next stamp; the verb wrote nothing
}
pub struct Substrate {
    pub estate_uuid: u128,
    pub rows: HashMap<RowId, Row>,
    pub audit_events: Vec<AuditEvent>,
    pub hlc: HLC,
    pub row_count_active: i64,
    pub matrix_f: MatrixF,
    pub matrix_o: MatrixO,
    pub matrix_t: MatrixT,
    /* private: next_row_seq (the deterministic RowId counter; Swift `nextRowSeq`). Only a successful capture advances it, in both ports. */
}
impl Substrate {
    pub fn new(estate_uuid: u128, hlc: HLC) -> Self;
    pub fn capture(&mut self, noun_type: NounType, adjective_bitmap: i64,
                   operational_bitmap: i64, provenance_bitmap: i64,
                   lattice_anchor: LatticeAnchor, fingerprint: Fingerprint256,
                   lineage_id: Option<RowId>, content: Option<Vec<u8>>,
                   actor: &str, ts: f64) -> Result<RowId, SubstrateError>;
    pub fn reanchor(&mut self, row_id: RowId, new_lattice_anchor: LatticeAnchor,
                    actor: &str, ts: f64) -> Result<(), SubstrateError>;
    /// Refuses a new state raw that no `RowState` declares, with
    /// `ForbiddenStateCombination("unknown state raw N")`, before the
    /// transition check; the row is left untouched. Swift `mutate` refuses
    /// the same input.
    pub fn mutate(&mut self, row_id: RowId, mutation_kind: MutationKind,
                  new_adjective_bitmap: i64, new_operational_bitmap: Option<i64>,
                  new_provenance_bitmap: Option<i64>, actor: &str, ts: f64)
                  -> Result<(), SubstrateError>;
    pub fn withdraw(&mut self, row_id: RowId, actor: &str, ts: f64)
                    -> Result<(), SubstrateError>;
    pub fn expunge(&mut self, row_id: RowId, reason: &str, actor: &str, ts: f64)
                   -> Result<(), SubstrateError>;
    pub fn recall<F: Fn(&Row) -> bool>(&self, predicate: F, as_of: Option<HLC>,
                                        ts: f64) -> Vec<&Row>;
    // propose, associate and learn take the same arguments as Swift
    // (no defaults; actor: &str, ts: f64) and return Result<RowId, SubstrateError>.
}
pub enum MutationKind { Confirm, Reject, Contest, Supersede, AutomatedConfirm, Decay, Expire, LineageAdvance, ActuatorConfirm }
impl MutationKind { pub fn token(&self) -> &'static str; }

/// § 10 verb-edge predicate (Swift `RowStateAutomaton.canTransition`), read only by `Substrate.mutate` and `withdraw`. It admits eight edges the § 9 table has no key for (SPEC § 5.2). Out of `rejected` it admits only `expunge` (→ `tombstoned`); `confirm` is refused (S-16).
pub fn can_transition(from: RowState, to: RowState, verb: &str) -> bool;
```

Both drivers mint row ids the same way (the estate UUID's high 64 bits, then a
big-endian counter advanced only by a successful `capture`) and apply the same
forbidden-combination rules (I-22, S-1, S-2, S-4; S-1 admits only trust
raws 3, 4 or 5: canonical, derived or proposed). Raws 0-2, ambient (6)
and undeclared raws 7-63 are refused with `RowStateError.violatesInvariant`
(`RowStateError::ViolatesInvariant` in Rust) carrying
`S-1: accepted row must have trust canonical, derived or proposed`; the vectors in
`rust/tests/verbs_parity_vectors.rs`, `VerbsTests.swift` and `VerbsParityVectorTests.swift` pin both. Neither driver calls `AuditGate.admit` (SPEC § 9, BUG-1).
Both drivers keep rows and audit events in memory on the value and
write through no `StorageRow` interface (SPEC § 9, BUG-6).

**One `Substrate` per estate (both ports, SPEC § 5.1).** Swift
`Substrate.init(estateUuid:hlc:)` and Rust `Substrate::new(estate_uuid, hlc)`
each start a fresh row-id counter at 0 on the new instance. Row ids come
from that per-instance counter, so two `Substrate` instances on the same
estate mint colliding row ids. Neither port detects or refuses a second
instance, and the counter has no per-instance namespace: the owner of the
estate holds exactly one instance and routes every verb on the estate
through it.

**Error text.** Each `SubstrateError` case renders to the text below: Swift
through `description`, Rust through `Display`. The text is developer-facing
ASCII, not UI text, and is not localized. Swift's `errorDescription`,
`localizedDescription`, `"\(error)"` and `String(describing:)` return the same
text. A row state renders as its PascalCase variant name (Rust's derived
`Debug`), and a row id as `RowId(<decimal u128>)`. SPEC § 6 states the table
and the rendering rule. `counterExhausted` wraps SubstrateTypes' `HLCError`
and renders as `audit stamp refused: ` followed by the `HLCError`'s text (Rust
`Display`, mirrored in Swift): `HLC counter exhausted: no representable
successor stamp` or `HLC wire length must be 16, got <length>`. The twin tests are
Swift `SubstrateErrorTextTests` and `rust/tests/substrate_error_text.rs`.

| Case (Swift / Rust) | Text |
|---|---|
| `invalidStateTransition(from:to:verb:)` / `InvalidStateTransition{from,to,verb}` | `invalid transition <From> --<verb>--> <To>` |
| `missingLatticeAnchor` / `MissingLatticeAnchor` | `missing lattice anchor (I-16)` |
| `invalidNounType` / `InvalidNounType` | `invalid noun type` |
| `rowNotFound(id)` / `RowNotFound(id)` | `row not found: RowId(<n>)` |
| `forbiddenStateCombination(s)` / `ForbiddenStateCombination(s)` | `forbidden combination: <s>` |
| `alreadyTombstoned(id)` / `AlreadyTombstoned(id)` | `row already tombstoned: RowId(<n>)` |
| `counterExhausted(e)` / `CounterExhausted(e)` | `audit stamp refused: <e>` |
| `proposalRequired` (Swift only) | `proposal required` |
| `nonProposalCannotUseProposalVerb` (Swift only) | `non-proposal row cannot use a proposal verb` |

### `RowStateAutomaton`, `BitmapFields`, `TransitionKey`, `ForbiddenCombinations`

Row-state automaton. SPEC § 5.2.

**Swift:**

```swift
public enum RowStateAutomaton {
    public static let transitions: [TransitionKey: RowState]
    /// § 10 verb-edge predicate, keyed on the verb's string name. Read only by `Substrate.mutate` and `withdraw`; it admits eight edges the § 9 table has no key for (SPEC § 5.2).
    public static func canTransition(from: RowState, to: RowState,
                                     viaVerb verb: String) -> Bool
    public static func transition(from state: RowState, on verb: RowVerb) -> RowState?
    public static func validate(
        from state: RowState,
        on verb: RowVerb,
        targetingFields fields: BitmapFields
    ) throws -> RowState
}

public struct TransitionKey: Hashable, Sendable {
    public let from: RowState
    public let verb: RowVerb
    public init(_ from: RowState, _ verb: RowVerb)
}

public struct BitmapFields: Sendable {
    public let adjective: UInt64
    public let operational: UInt64
    public let provenance: UInt64
    public init(adjective: UInt64, operational: UInt64, provenance: UInt64)
}

public enum ForbiddenCombinations {
    public static func check(state: RowState, fields: BitmapFields) throws
}
```

**Rust:**

```rust
pub mod row_state {
    /// The §9 transition table, the counterpart of Swift
    /// `RowStateAutomaton.transitions`.
    pub static TRANSITIONS: LazyLock<HashMap<TransitionKey, RowState>>;
    pub fn transition(from: RowState, verb: RowVerb) -> Option<RowState>;
    pub fn validate(
        state: RowState,
        verb: RowVerb,
        fields: BitmapFields,
    ) -> Result<RowState, RowStateError>;

    pub struct TransitionKey { pub from: RowState, pub verb: RowVerb }
    impl TransitionKey { pub const fn new(from: RowState, verb: RowVerb) -> Self; }
    pub struct BitmapFields { pub adjective: u64, pub operational: u64, pub provenance: u64 }

    pub fn check_forbidden_combinations(state: RowState, fields: BitmapFields) -> Result<(), RowStateError>;
}
```

The code does not expose `TRANSITIONS`: the table is a private
`fn transitions()` over a `OnceLock` (`rust/src/row_state/transitions.rs:8-9`),
readable only through `transition` (SPEC § 9, BUG-7).

### `AuditGate`, `FieldSlot`, `FieldWrite`, `Vocabulary`, `VocabularyValidator`, `Column`, `GateViolation`

Write gate. SPEC § 5.3.

**Swift:**

There is no `AuditGateError` type. `AuditGate.admit` returns
`Result<AuditEvent, GateViolation>` on both ports. `Column` is nested
inside `FieldSlot`. A frozen `Vocabulary` is produced only by
`VocabularyValidator.freeze(union:)`.

```swift
public struct FieldSlot: Hashable, Sendable {
    public enum Column: UInt8, Sendable, Hashable {
        case adjective, operational, provenance
    }
    public let column: Column
    public let shift: Int
    public let width: Int
    public let label: String
    public let legalValues: Set<Int64>          // empty = any value within width
    public init(column: Column, shift: Int, width: Int, label: String,
                legalValues: Set<Int64> = [])
    public var capacity: Int64 { get }          // 1 << width
    public var bitMask: UInt64 { get }
    public func admits(value: Int64) -> Bool
}

public struct FieldWrite: Sendable {
    public let slot: FieldSlot
    public let value: Int64
    public init(slot: FieldSlot, value: Int64)
}

public struct Vocabulary: Sendable {
    public static let basis: Set<FieldSlot>     // substrate-owned slots
    public let union: Set<FieldSlot>            // frozen consumer slots
    // No public init — construct only via VocabularyValidator.freeze.
    public func slot(for target: FieldSlot) -> FieldSlot?
}

public enum VocabularyError: Error, Sendable, Equatable {
    case overlap(String, String)
    case basisCollision(String)
    case malformedWidth(String)
    case valueExceedsWidth(String, Int64)
}

/// Validates a proposed consumer union and freezes it into a
/// `Vocabulary`, or rejects it. Run once at instantiation.
public enum VocabularyValidator {
    public static func freeze(union proposed: Set<FieldSlot>) -> Result<Vocabulary, VocabularyError>
}

/// The gate's violation surface (the `admit` error return on both ports).
public enum GateViolation: Error, Sendable {
    case undeclaredField(label: String)
    case illegalValue(label: String, value: Int64)
    case basisViolation(Error)                  // wraps RowStateAutomaton error
    case stateInconsistentWithVerb(verb: String)
    case unregisteredEventName(verb: String, event: String)   // name not in recordedEventNames[verb]
}

public enum AuditGate {
    /// Names a verb may record besides its own token (closed; SPEC § 5.3).
    public static let recordedEventNames: [RowVerb: Set<String>]   // [.contest: ["contestFromSourceRegrade"], .mutate: ["regradeFromSource"]]

    /// Single legal substrate write. Validates vocabulary + value,
    /// merges into `prior`, validates the basis, assigns a deterministic
    /// content-ID, emits one canonical AuditEvent. `verb` drives the state
    /// check; `event` is the verb name recorded (nil: `verb.rawValue`; any
    /// other name must be in `recordedEventNames[verb]`), and the content ID
    /// is over it; `reason` is recorded as given, outside the ID. No defaults.
    public static func admit(
        estateUuid: UUID,
        rowId: UUID,
        nounType: NounType,
        verb: RowVerb,
        prior: BitmapFields?,                   // nil for capture
        priorLatticeAnchor: LatticeAnchor?,
        writes: [FieldWrite],
        afterLatticeAnchor: LatticeAnchor,      // non-optional
        vocabulary: Vocabulary,
        hlc: HLC,
        actor: String,
        event: String?,
        reason: String?
    ) -> Result<AuditEvent, GateViolation>
}
```

**Rust** (`audit_gate` module; `Column` flat, `freeze`/`admit` free fns):

```rust
pub mod audit_gate {
    pub enum Column { Adjective, Operational, Provenance }

    pub struct FieldSlot { pub column: Column, pub shift: u32, pub width: u32,
                           pub label: String, pub legal_values: HashSet<i64> }
    impl FieldSlot {
        pub fn new(column: Column, shift: u32, width: u32, label: &str) -> Self;
        pub fn with_values(column: Column, shift: u32, width: u32, label: &str,
                           values: &[i64]) -> Self;
        pub fn capacity(&self) -> i64;
        pub fn bit_mask(&self) -> u64;
        pub fn admits_value(&self, value: i64) -> bool;
    }

    pub struct FieldWrite { pub slot: FieldSlot, pub value: i64 }

    /// Substrate-owned slots (state, sensitivity, exportability, trust, flags).
    pub fn basis() -> Vec<FieldSlot>;

    pub struct Vocabulary { /* private: frozen union */ }
    impl Vocabulary { pub fn slot_for(&self, target: &FieldSlot) -> Option<FieldSlot>; }

    pub enum VocabularyError { Overlap(String, String), BasisCollision(String),
                               MalformedWidth(String), ValueExceedsWidth(String, i64) }
    pub fn freeze(proposed: Vec<FieldSlot>) -> Result<Vocabulary, VocabularyError>;

    pub enum GateViolation { UndeclaredField(String /* label */),
                             IllegalValue(String /* label */, i64),
                             BasisViolation(RowStateError),
                             StateInconsistentWithVerb(String /* verb */),
                             UnregisteredEventName(String /* verb */, String /* event */) }

    /// Names a verb may record besides its own token (closed; SPEC § 5.3).
    pub fn recorded_event_names(verb: RowVerb) -> &'static [&'static str];

    pub fn admit(
        estate_uuid: u128,
        row_id: RowId,
        _noun_type: NounType,                  // accepted, not read
        verb: RowVerb,
        prior: Option<BitmapFields>,
        prior_lattice_anchor: Option<LatticeAnchor>,
        writes: &[FieldWrite],
        after_lattice_anchor: LatticeAnchor,
        vocabulary: &Vocabulary,
        hlc: HLC,
        actor: &str,
        event: Option<&str>,       // recorded verb name; None: verb.token(); else registered for verb
        reason: Option<String>,    // recorded as given; not in the content id
    ) -> Result<AuditEvent, GateViolation>;

    /// Deterministic event-identity hash: SHA-256 over a stable wire
    /// encoding, first 16 bytes folded to `u128`. Byte order matches the
    /// Swift `AuditGate.contentID` (internal). Used directly in cross-port
    /// conformance testing (`content_id_shared_vector` test, `rust/src/audit_gate/audit_gate_tests.rs:317`).
    ///
    /// The Swift counterpart `AuditGate.contentID` is `internal`; the Rust
    /// port exposes it as `pub fn` for downstream conformance harness use.
    pub fn content_id(
        estate_uuid: u128,
        row_id: RowId,
        hlc: &HLC,
        verb: &str,
        after: (i64, i64, i64),
        after_anchor: LatticeAnchor,
    ) -> u128;
}
```

### `SubstrateLibMetric` / `metric`: telemetry name constants + emit helpers

Self-report telemetry. SPEC § 8.

**Swift:** `Sources/SubstrateLib/SubstrateLibTelemetry.swift`

```swift
/// Metric name constants for the `substratelib.*` namespace.
public enum SubstrateLibMetric {
    public static let auditGateAdmitCount    = "substratelib.audit_gate.admit_count"
    public static let auditGateRejectCount   = "substratelib.audit_gate.reject_count"
    public static let verbCaptureCount       = "substratelib.verb.capture_count"
    public static let verbMutateCount        = "substratelib.verb.mutate_count"
    public static let verbWithdrawCount      = "substratelib.verb.withdraw_count"
    public static let verbExpungeCount       = "substratelib.verb.expunge_count"
    public static let verbRecallCount        = "substratelib.verb.recall_count"
    public static let verbReanchorCount      = "substratelib.verb.reanchor_count"
    public static let writeGateAdmittedCount = "substratelib.write_gate.admitted_count"
    public static let writeGateRejectedCount = "substratelib.write_gate.rejected_count"
}
// @inline(__always) internal emit helpers (one per metric above).
// All take a `ts: Double` caller-supplied epoch-seconds parameter.
// SubstrateLib never reads a clock internally.
```

**Rust:** `rust/src/substrate_lib_telemetry.rs`

```rust
/// Metric name constants for the `substratelib.*` namespace.
pub mod metric {
    pub const AUDIT_GATE_ADMIT_COUNT: &str    = "substratelib.audit_gate.admit_count";
    pub const AUDIT_GATE_REJECT_COUNT: &str   = "substratelib.audit_gate.reject_count";
    pub const VERB_CAPTURE_COUNT: &str        = "substratelib.verb.capture_count";
    pub const VERB_MUTATE_COUNT: &str         = "substratelib.verb.mutate_count";
    pub const VERB_WITHDRAW_COUNT: &str       = "substratelib.verb.withdraw_count";
    pub const VERB_EXPUNGE_COUNT: &str        = "substratelib.verb.expunge_count";
    pub const VERB_RECALL_COUNT: &str         = "substratelib.verb.recall_count";
    pub const VERB_REANCHOR_COUNT: &str       = "substratelib.verb.reanchor_count";
    pub const WRITE_GATE_ADMITTED_COUNT: &str = "substratelib.write_gate.admitted_count";
    pub const WRITE_GATE_REJECTED_COUNT: &str = "substratelib.write_gate.rejected_count";
}
// #[inline(always)] pub emit helpers (one per metric above).
// All take ts: f64 caller-supplied epoch seconds.
```

In the code `SubstrateLibMetric` is `internal`
(`Sources/SubstrateLib/SubstrateLibTelemetry.swift:77`), while Rust
re-exports `metric` publicly (`rust/src/lib.rs:36`) (SPEC § 9, BUG-8).

The four gate helpers in each port (`emitAuditGateAdmit`,
`emitAuditGateReject`, `emitWriteGateAdmitted`,
`emitWriteGateRejected`; Rust `emit_audit_gate_*`,
`emit_write_gate_*`) are not called by `admit` (SPEC § 9, BUG-4).

Off-path cost when monitoring disabled: one `Atomic<Bool>.load(.acquiring)` /
`AtomicBool::load(Acquire)` + branch. No `StatSample` constructed, no lock,
no allocation.

### `MerkleHash`, `MerkleVectorInput`: Merkle content-integrity hash pipeline

Domain-separated SHA-256 hash pipeline per the node-integrity contract §16.

**Swift:**

```swift
public struct MerkleVectorInput: Sendable {
    public let modelID: String
    public let vectorIndex: UInt32
    public let floats: [Float]
    public init(modelID: String, vectorIndex: UInt32, floats: [Float])
}

public enum MerkleHash {
    public static func leaf(drawerId: UUID, content: [UInt8],
                            vectors: [MerkleVectorInput]) -> ContentHash
    public static func interior(childHashes: [(UUID, ContentHash)]) -> MerkleRoot
    public static func interior(childRoots: [(UUID, MerkleRoot)]) -> MerkleRoot
    public static func tombstone(drawerId: UUID) -> ContentHash
}
```

**Rust** (`src/merkle_hash.rs`, module free functions):

```rust
pub struct MerkleVectorInput {
    pub model_id: String,
    pub vector_index: u32,
    pub floats: Vec<f32>,
}

pub fn leaf(drawer_id: &[u8; 16], content: &[u8],
            vectors: &[MerkleVectorInput]) -> ContentHash;
pub fn interior(child_hashes: &[([u8; 16], ContentHash)]) -> MerkleRoot;
pub fn interior_roots(child_roots: &[([u8; 16], MerkleRoot)]) -> MerkleRoot;
pub fn tombstone(drawer_id: &[u8; 16]) -> ContentHash;
pub(crate) fn canonical_leaf_bytes(drawer_id: &[u8; 16], content: &[u8],
    vectors: &[MerkleVectorInput], domain: u8) -> Vec<u8>;
```

`MerkleVectorInput` is a lightweight carrier for embedding vectors
at SubstrateLib's layer (SubstrateLib cannot import SynapseKit: that
would invert the dependency graph). `canonical_leaf_bytes` is
`pub(crate)` / `internal` because `keyed_commitment` reuses it with
a different domain tag. The v2 canonical leaf encoding writes vector
identity (model_id + vector_index) into the preimage before the float
payload: see the node-integrity contract §16 v2 for the complete per-vector byte layout.
Vectors sort by modelID ascending by UTF-8 byte order in both ports, then
vectorIndex ascending. Model IDs are not NFC-normalised: canonically equivalent
spellings with different UTF-8 bytes are different IDs.

The second `interior` overload (`childRoots:` / `interior_roots`) is
used at wing and estate levels where children already carry
`MerkleRoot`s rather than `ContentHash`es. It uses the same INTERIOR
domain tag (0x01) and the same UUID sort order; the hash value is
over the 32 raw bytes of the `MerkleRoot` regardless of type wrapper.

### `KeyedCommitment`, `KeyedCommitmentValue`: keyed-commitment API

HMAC-SHA256 commitment over canonical leaf bytes per the node-integrity contract §17.

**Swift:**

```swift
public struct KeyedCommitmentValue: Hashable, Sendable, Codable {
    public let hmacBytes: [UInt8]   // 32-byte HMAC-SHA256 output
    public let keyVersion: Int
    public var hexString: String { get }
    public init(hmacBytes: [UInt8], keyVersion: Int)
}

public enum KeyedCommitment {
    public static func commit(key: [UInt8], keyVersion: Int,
                              drawerId: UUID, content: [UInt8],
                              vectors: [MerkleVectorInput]) -> KeyedCommitmentValue
}
```

**Rust** (`src/keyed_commitment.rs`):

```rust
pub struct KeyedCommitmentValue {
    pub hmac_bytes: [u8; 32],
    pub key_version: i64,
}

pub fn commit(key: &[u8], key_version: i64, drawer_id: &[u8; 16],
              content: &[u8], vectors: &[MerkleVectorInput]) -> KeyedCommitmentValue;
```

### `KeyedCommitmentAuditEntry`, `CommitmentAuditLog`: expunge provenance audit

G-Set CRDT for keyed-commitment audit entries per the node-integrity contract §17.

**Swift:**

```swift
public struct KeyedCommitmentAuditEntry: Hashable, Sendable {
    public let id: [UInt8]          // 32-byte deterministic content hash
    public let drawerId: UUID
    public let commitment: KeyedCommitmentValue
    public let tombstoneHLC: HLC
    public let reason: String
    public init(drawerId: UUID, commitment: KeyedCommitmentValue,
                tombstoneHLC: HLC, reason: String)
}

public struct CommitmentAuditLog: Sendable {
    public init()
    public mutating func add(_ entry: KeyedCommitmentAuditEntry)
    public mutating func merge(_ other: CommitmentAuditLog)
    public var count: Int { get }
    public var orderedEntries: [KeyedCommitmentAuditEntry] { get }
    public func entries(forDrawer drawerId: UUID) -> [KeyedCommitmentAuditEntry]
}
```

**Rust** (`src/keyed_commitment.rs`):

```rust
pub struct KeyedCommitmentAuditEntry {
    pub id: [u8; 32],
    pub drawer_id: [u8; 16],
    pub commitment: KeyedCommitmentValue,
    pub tombstone_hlc: HLC,
    pub reason: String,
}

pub struct CommitmentAuditLog { /* HashMap<[u8;32], Entry> */ }
impl CommitmentAuditLog {
    pub fn new() -> Self;
    pub fn add(&mut self, entry: KeyedCommitmentAuditEntry);
    pub fn merge(&mut self, other: &CommitmentAuditLog);
    pub fn count(&self) -> usize;
    pub fn ordered_entries(&self) -> Vec<&KeyedCommitmentAuditEntry>;
    pub fn entries_for_drawer(&self, drawer_id: &[u8; 16])
        -> Vec<&KeyedCommitmentAuditEntry>;
}
```

## § 3: Public functions

Swift: every public operation is a member of a public type: the
`Substrate` struct, the caseless-enum namespaces `RowStateAutomaton`,
`ForbiddenCombinations`, `AuditGate`, `VocabularyValidator`,
`MerkleHash` and `KeyedCommitment`, or the value types (`FieldSlot`,
`Vocabulary`, `CommitmentAuditLog`, …). There are no public free
functions. `SubstrateLibMetric` is public per § 2 (`internal` in the
code, SPEC § 9 BUG-8). The telemetry emit helpers are `internal`, as
are `AuditGate.contentID` and `MerkleHash.canonicalLeafBytes`.

Rust: the same operations are free functions in their modules
(`audit_gate::{admit, freeze, basis, recorded_event_names,
content_id}`, `row_state::{transition, validate,
check_forbidden_combinations}`, `verbs::can_transition`,
`merkle_hash::{leaf, interior, interior_roots, tombstone}`,
`keyed_commitment::commit`), plus the `pub fn` telemetry emit helpers
in `substrate_lib_telemetry`. `audit_gate::content_id` is `pub` for
downstream conformance harness use; `merkle_hash::canonical_leaf_bytes`
is `pub(crate)`.

## § 4: Errors

| Error | Raised by | Cause |
|---|---|---|
| `GateViolation.undeclaredField(label:)` | `AuditGate.admit` | FieldWrite's slot is not declared in basis ∪ union |
| `GateViolation.illegalValue(label:value:)` | `AuditGate.admit` | value out of the field's legal set or exceeds its width |
| `GateViolation.basisViolation(Error)` | `AuditGate.admit` | RowStateAutomaton refused the transition or the I-22 combination check failed (wraps the underlying `RowStateError`) |
| `GateViolation.stateInconsistentWithVerb(verb:)` | `AuditGate.admit` | verb arg and written state mismatch (or capture used a non-capture verb / illegal initial state) |
| `GateViolation.unregisteredEventName(verb:event:)` | `AuditGate.admit` | the recorded event name is neither the verb's token nor registered for it in `recordedEventNames` (Rust `UnregisteredEventName(verb, event)`, `recorded_event_names`) |
| `VocabularyError.*` (`overlap`/`basisCollision`/`malformedWidth`/`valueExceedsWidth`) | `VocabularyValidator.freeze` | proposed slot union is overlapping, basis-colliding, width-malformed, or has an out-of-width legal value |
| `RowStateError.illegalTransition(RowState, RowVerb)` | `RowStateAutomaton.validate` | (state, verb) not in transition table |
| `RowStateError.violatesInvariant(String)` | `ForbiddenCombinations.check` (via `RowStateAutomaton.validate`) | merged bitmap violates I-22 |
| `SubstrateError.*` | `Substrate.<verb>` | verb-driver surface (e.g. `missingLatticeAnchor`, `rowNotFound`, `alreadyTombstoned`, `invalidStateTransition`); `counterExhausted(HLCError)` (Rust `CounterExhausted(HLCError)`) from every mutating verb when the HLC has no next audit stamp, after the precondition checks, with the `Substrate` left unchanged (R-295) |

## § 5: Conformance test entry points

Swift has 168 tests in the `SubstrateLibTests` target; Rust has 165 tests
(108 lib and 57 in `tests/main.rs`).

- **Swift:** `Tests/SubstrateLibTests/`
  - `AuditGateTests.swift` (21) and `VocabularyTests.swift` (5): gate, freeze, content ID and I-27 HLC node and logical count.
  - `RowStateAutomatonTests.swift` (20), `RowStateAutomaton+TransitionsTests.swift` (8) and `RowStateAutomaton+ValidateTests.swift` (1): transitions, S-2 texts and § 10-only edges.
  - `VerbsTests.swift` (33): verbs, reanchor and errors, S-3 at the driver, expunge event.
  - `VerbsParityVectorTests.swift` (9): Set A and Set B vectors, mirrored in Rust.
  - `SubstrateErrorTextTests.swift` (13): error text and rendering; ten Rust twins.
  - `VerbsClockRefusalTests.swift` (12): each mutating verb refused at the last HLC
    stamp leaves the `Substrate` unchanged, precondition errors first, the stamp
    carry; twelve Rust twins.
  - `MerkleHashTests.swift` (18): hashes, domain separation and cross-port vectors.
  - `KeyedCommitmentTests.swift` (12): commitments, audit entries and merge convergence.
  - `SubstrateLibTelemetryTests.swift` (19): telemetry gates, metric literals and reanchor.
- **Rust:** in-module tests: `audit_gate/audit_gate_tests.rs` (26),
  `row_state/row_state_tests.rs` (26) and
  `row_state/check_forbidden_combinations/check_forbidden_combinations_tests.rs` (2),
  `verbs/substrate/substrate_impl/substrate_impl_tests.rs` (27) and
  `verbs/can_transition/can_transition_tests.rs` (1),
  `merkle_hash/merkle_hash_tests.rs` (17),
  `keyed_commitment/keyed_commitment_tests.rs` (12).
  These include the I-22, I-27, S-2, S-3, § 10-only, reanchor, expunge,
  Merkle, commitment and merge-convergence twins.
  - `tests/substrate_lib_telemetry_tests.rs` (18): telemetry gates,
    metric literals, reanchor and helper twins; `tests/serial/mod.rs` supplies
    the shared Intellectus lock.
  - `tests/substrate_error_text.rs` (10): error text and rendering twins.
  - `tests/verbs_clock_refusal.rs` (12): clock-refusal twins.
  - `tests/verbs_parity_vectors.rs` (17): Swift-mirrored verb and row-id vectors,
    including same-estate row and event ID determinism.
- **Required, missing (SPEC § 9, BUG-5):** the shared AuditGate,
  RowStateAutomaton, ForbiddenCombinations and verb vector files that SPEC § 7
  requires in the `tests/` directories of both legs. The verb vectors are
  mirrored inline in `Tests/SubstrateLibTests/VerbsParityVectorTests.swift`
  and `rust/tests/verbs_parity_vectors.rs`, not shared files.

## Swift/Rust Concordance

Read-anchored from source (Swift `Sources/SubstrateLib/**`, Rust
`rust/src/**`). One row per public concept. Every Swift and Rust
symbol below is a real declaration cited by file:line. Behavior
parity rests on the per-port unit tests (same scenarios both sides),
and the seven values pinned identically in both ports (SUBSTRATELIB_SPEC § 7).

Shape-difference convention used in this table: SubstrateLib is a
kernel-layer lib with no async and no Apple frameworks (its one
stateful type is the `Substrate` reference driver), so there are
**no platform-exempt types here**. The recurring
sanctioned shape difference is *namespacing*: Swift groups stateless
operations under a caseless `enum` namespace (`AuditGate`,
`RowStateAutomaton`, `ForbiddenCombinations`, `VocabularyValidator`),
whereas the Rust port expresses the same operations as free functions
in the corresponding module (`audit_gate::admit`,
`row_state::transition`/`validate`, `row_state::check_forbidden_combinations`,
`audit_gate::freeze`). The *concept* is present in both ports; only
the host construct differs. Likewise, types Swift nests inside a
parent (`FieldSlot.Column`, `Substrate.MutationKind`) are flat
top-level types in Rust (`Column`, `MutationKind`).

Shared value-type enums (`RowState`, `RowVerb`, `RowStateError`,
`NounType`, `LatticeAnchor`, `HLC`, `AuditEvent`, `Fingerprint256`)
live in the Layer-1 `SubstrateTypes` / `substrate-types` package and
are documented in `SUBSTRATETYPES_INTERFACE.md`; SubstrateLib
consumes them by import/`pub use`, so they are not re-rowed here.

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Test/vector binding | Status |
|---|---|---|---|---|---|---|
| Row identifier alias | `RowId` (typealias = UUID): `Sources/SubstrateLib/RowId.swift:8` | `RowId` (newtype `RowId(u128)`, re-exported from `substrate-types` at `rust/src/verbs.rs:19`; used at `rust/src/audit_gate/admit.rs:21`) | public both | Swift `typealias UUID` / Rust `RowId(u128)` newtype: wire-compatible (128-bit), idiom diff. Driver-minted ids match: both drivers mint the estate's high 64 bits then a big-endian counter (Swift `allocRowId`, `Verbs.swift:459`, called from `capture` at `:140`; Rust `alloc_row_id`, `verbs/substrate/substrate_impl.rs:49`, called from `capture` at `:93`) | `VerbsParityVectorTests.swift::testEstateARowIdSequenceIsDeterministic` ↔ `rust/tests/verbs_parity_vectors.rs::row_id_sequence_fixed_vector`; `VerbsParityVectorTests.swift::testTwoSubstratesOnSameEstateProduceIdenticalIdsAndEventIds` ↔ `rust/tests/verbs_parity_vectors.rs::two_substrates_on_same_estate_produce_identical_ids_and_event_ids` | Confirmed |
| Verb-driver error surface | `SubstrateError` (enum): `Sources/SubstrateLib/SubstrateError.swift:8` | `SubstrateError` (enum): `rust/src/verbs/substrate_error.rs:9` | public both | the seven shared cases match, text included (§ 2 table); the case set differs only by the Swift extras `proposalRequired`/`nonProposalCannotUseProposalVerb`, which Swift declares and no verb produces | `VerbsTests.swift::testMutateRejectsInvalidTransition` ↔ `rust/src/verbs/substrate/substrate_impl/substrate_impl_tests.rs::mutate_rejects_invalid_transition`; error text: `SubstrateErrorTextTests.swift` ↔ `rust/tests/substrate_error_text.rs` (ten shared-case twins; the Swift-only texts have no Rust twin); clock refusal: `VerbsClockRefusalTests.swift` ↔ `rust/tests/verbs_clock_refusal.rs` | Confirmed |
| In-memory verb driver | `Substrate` (struct): `Sources/SubstrateLib/Verbs.swift:60` | `Substrate` (struct): `rust/src/verbs/substrate.rs:12` | public both | stateful reference struct; Swift `mutating func` ↔ Rust `&mut self` methods (capture/reanchor/mutate/withdraw/expunge/recall/propose/associate/learn). Forbidden-combination checks match: Swift `isLegalRowState` (`Verbs.swift:512`) delegates to `ForbiddenCombinations.check` (`RowStateAutomaton.swift:145`), Rust `is_legal_row_state` (`verbs/is_legal_row_state.rs:11`) delegates to `row_state::check_forbidden_combinations` (`row_state/check_forbidden_combinations.rs:17`). Neither driver calls `admit` | `VerbsTests.swift::testCaptureCreatesActiveRow` ↔ `rust/src/verbs/substrate/substrate_impl/substrate_impl_tests.rs::capture_creates_active_row`; forbidden combinations: `VerbsTests.swift::testAccepted*` ↔ `rust/tests/verbs_parity_vectors.rs` (Set A) | Gap: SPEC § 9 BUG-1 |
| Named mutation operations | `Substrate.MutationKind` (nested enum, raw `String`): `Sources/SubstrateLib/Substrate+MutationKind.swift:6` | `MutationKind` (flat enum, `token()` wire string): `rust/src/verbs/mutation_kind.rs:4` | public both | Swift nested `Substrate.MutationKind` / Rust flat `MutationKind`; Swift `rawValue` ↔ Rust `token()` for the wire token | `VerbsTests.swift::testMutateConfirmPendingToAccepted` ↔ `rust/src/verbs/substrate/substrate_impl/substrate_impl_tests.rs::mutate_confirm_pending_to_accepted` | Confirmed |
| Row-state automaton namespace | `RowStateAutomaton` (caseless enum: `transitions`, `transition(from:on:)`, `validate`, `canTransition(from:to:viaVerb:)`), `Sources/SubstrateLib/RowStateAutomaton.swift:50` | `row_state` module free fns: `transition`, `validate`, `rust/src/row_state/transition.rs:6`, `rust/src/row_state/validate.rs:7`; the § 10 verb-table predicate is `verbs::can_transition(from, to, verb: &str) -> bool` (`rust/src/verbs/can_transition.rs:9`), the counterpart of Swift `canTransition(from:to:viaVerb:)` (`RowStateAutomaton.swift:72`); the contract is a public Rust `TRANSITIONS` (§ 2); the code's table is private (`row_state/transitions.rs:8`), Swift `transitions` is `public static let` (`RowStateAutomaton+Transitions.swift:11`) | public both per § 2; the Rust table is private in the code | Swift enum-namespace / Rust module free fns (sanctioned namespacing diff); the verb-table predicate lives in Rust `verbs`, not `row_state` | `RowStateAutomaton+TransitionsTests.swift::testPendingToActiveViaObserve` ↔ `rust/src/row_state/row_state_tests.rs::pending_to_active_via_observe` | Gap: SPEC § 9 BUG-7 |
| Transition-table key | `TransitionKey` (struct): `Sources/SubstrateLib/TransitionKey.swift:8` | `TransitionKey` (struct): `rust/src/row_state/transition_key.rs:7` | public both | identical `(from, verb)` composite key | `RowStateAutomatonTests.swift::testValidateRejectsIllegalTransitions` ↔ `rust/src/row_state/row_state_tests.rs::validate_rejects_illegal_transitions` | Confirmed |
| Three-column bitmap snapshot | `BitmapFields` (struct: adjective/operational/provenance `UInt64`), `Sources/SubstrateLib/BitmapFields.swift:8` | `BitmapFields` (struct: adjective/operational/provenance `u64`), `rust/src/row_state/bitmap_fields.rs:5` | public both | identical | `RowStateAutomatonTests.swift::testAcceptedRequiresCanonicalTrust` ↔ `rust/src/row_state/row_state_tests.rs::accepted_requires_canonical_trust` | Confirmed |
| Forbidden-combination check (I-22) | `ForbiddenCombinations` (caseless enum: `check(state:fields:)`), `Sources/SubstrateLib/RowStateAutomaton.swift:136` | `check_forbidden_combinations` (free fn): `rust/src/row_state/check_forbidden_combinations.rs:17` | public both | Swift enum-namespace / Rust free fn (sanctioned namespacing diff) | `RowStateAutomatonTests.swift::testI22SecretCannotBeExportable` ↔ `rust/src/row_state/check_forbidden_combinations/check_forbidden_combinations_tests.rs::i22_secret_cannot_be_exportable` | Confirmed |
| Bitmap column tag | `FieldSlot.Column` (nested enum, raw `UInt8`): `Sources/SubstrateLib/FieldSlot.swift:12` | `Column` (flat enum): `rust/src/audit_gate/column.rs:2` | public both | Swift nested `FieldSlot.Column` / Rust flat `Column` | `AuditGateTests.swift::testNoClobber` ↔ `rust/src/audit_gate/audit_gate_tests.rs::no_clobber` (read-modify-write preserves bits) | Confirmed |
| Declared field-slot | `FieldSlot` (struct): `Sources/SubstrateLib/FieldSlot.swift:11` | `FieldSlot` (struct): `rust/src/audit_gate/field_slot.rs:7` | public both | identical layout (column/shift/width/label/legalValues), `label` a `String` both sides; Swift `Int` shift/width ↔ Rust `u32`, idiom diff; Swift memberwise `init` + `capacity`/`bitMask`/`admits(value:)` ↔ Rust `new`/`with_values` + `capacity()`/`bit_mask()`/`admits_value()` | `AuditGateTests.swift::testOverWidthValueRejectedNotTruncated` ↔ `rust/src/audit_gate/audit_gate_tests.rs::over_width_value_rejected_not_truncated` | Confirmed |
| Admitted vocabulary | `Vocabulary` (struct, `static basis`, `slot(for:)`): `Sources/SubstrateLib/Vocabulary.swift:11` | `Vocabulary` (struct, `basis()` free fn, `slot_for`): `rust/src/audit_gate/vocabulary.rs:8` | public both | identical concept; Swift `static let basis` ↔ Rust `basis()` fn; union constructed only via freeze both sides | `VocabularyTests.swift::testFreezeRejectsBasisCollision` ↔ `rust/src/audit_gate/audit_gate_tests.rs::freeze_rejects_basis_collision` | Confirmed |
| Vocabulary-freeze errors | `VocabularyError` (enum): `Sources/SubstrateLib/VocabularyError.swift:5` | `VocabularyError` (enum): `rust/src/audit_gate/vocabulary_error.rs:2` | public both | identical case set (overlap / basisCollision / malformedWidth / valueExceedsWidth) | `VocabularyTests.swift::testFreezeRejectsOverlap` / `testFreezeRejectsMalformedWidth` / `testFreezeRejectsValueExceedingWidth` ↔ `rust/src/audit_gate/audit_gate_tests.rs` (`freeze_rejects_overlap`, `freeze_rejects_malformed_width`, `freeze_rejects_value_exceeding_width`) | Confirmed |
| Vocabulary freeze/validate | `VocabularyValidator` (caseless enum: `freeze(union:)`), `Sources/SubstrateLib/Vocabulary.swift:79` | `freeze` (free fn): `rust/src/audit_gate/vocabulary/freeze.rs:6` | public both | Swift enum-namespace / Rust free fn (sanctioned namespacing diff) | `VocabularyTests.swift::testFreezeRejectsOverlap` ↔ `rust/src/audit_gate/audit_gate_tests.rs::freeze_rejects_overlap` | Confirmed |
| Single field write request | `FieldWrite` (struct: slot + value), `Sources/SubstrateLib/FieldWrite.swift:7` | `FieldWrite` (struct: slot + value), `rust/src/audit_gate/field_write.rs:3` | public both | identical; Swift `Int64` value ↔ Rust `i64` | `AuditGateTests.swift::testUndeclaredFieldRejected` ↔ `rust/src/audit_gate/audit_gate_tests.rs::undeclared_field_rejected` | Confirmed |
| Gate violation surface | `GateViolation` (enum): `Sources/SubstrateLib/GateViolation.swift:5` | `GateViolation` (enum): `rust/src/audit_gate/gate_violation.rs:6` | public both | identical case set (undeclaredField / illegalValue / basisViolation / stateInconsistentWithVerb / unregisteredEventName); **this is the actual `admit` error return on both ports** | `AuditGateTests.swift::testIllegalValueRejected` ↔ `rust/src/audit_gate/audit_gate_tests.rs::illegal_value_rejected` | Confirmed |
| The write gate | `AuditGate` (caseless enum: `admit(...) -> Result<AuditEvent, GateViolation>`), `Sources/SubstrateLib/AuditGate+Admit.swift:24` | `audit_gate::admit(...) -> Result<AuditEvent, GateViolation>` (free fn): `rust/src/audit_gate/admit.rs:19` | public both | Swift enum-namespace / Rust free fn (sanctioned namespacing diff); deterministic content-ID + canonical snapshot event both sides; recorded event name (content-ID over it; closed per verb, `unregisteredEventName` otherwise) and reason, stated by every caller in both ports | `AuditGateTests.swift::testContentIDDeterministicAndStable` ↔ `rust/src/audit_gate/audit_gate_tests.rs::content_id_deterministic` | Confirmed |
| Event-identity hash fn | `AuditGate.contentID` (`static func`, **internal**): `Sources/SubstrateLib/AuditGate+ContentID.swift:13` | `audit_gate::content_id` (`pub fn`): `rust/src/audit_gate/content_id.rs:9` | Swift: internal; Rust: public | SHA-256 over wire encoding, first 16 bytes folded to UUID/u128; byte-identical both ports. Swift side is `internal`; Rust exposes it `pub` for downstream conformance harness use (`content_id_shared_vector` test, `rust/src/audit_gate/audit_gate_tests.rs:317`). | `AuditGateTests.swift::testContentIDSharedVector` (Swift internal call-site) ↔ `rust/src/audit_gate/audit_gate_tests.rs::content_id_shared_vector` (both pin `eba1f4509f84abe2a472d99fb621334b`) | Confirmed |
| Telemetry metric-name constants | `SubstrateLibMetric` (caseless enum, 10 `static let` strings): `Sources/SubstrateLib/SubstrateLibTelemetry.swift:77` | `metric` submodule (10 `pub const &str` values): `rust/src/substrate_lib_telemetry.rs:44` | public both per § 2; Swift `internal` in the code | Swift enum-namespace / Rust `pub mod metric` (sanctioned namespacing diff); string values bit-identical across ports | `SubstrateLibTelemetryTests.swift::metricNamesAreCorrect` ↔ `tests/substrate_lib_telemetry_tests.rs::metric_names_are_correct` | Gap: SPEC § 9 BUG-8 |
| Telemetry emit helpers | 10 `@inline(__always)` internal functions: `Sources/SubstrateLib/SubstrateLibTelemetry.swift` | 10 `#[inline(always)]` `pub fn`: `rust/src/substrate_lib_telemetry.rs` | Swift: internal; Rust: public | identical tag keys and semantics; off-path cost one atomic load + branch when monitoring disabled. The four gate helpers have no production caller in either port | `SubstrateLibTelemetryTests.swift §1–§6` ↔ `tests/substrate_lib_telemetry_tests.rs §1–§6` | Gap: SPEC § 9 BUG-4 |
| Merkle hash pipeline | `MerkleHash` (caseless enum: `leaf`/`interior(childHashes:)`/`interior(childRoots:)`/`tombstone`), `Sources/SubstrateLib/MerkleHash.swift:30` | `merkle_hash` module free fns: `leaf`/`interior`/`interior_roots`/`tombstone`, `rust/src/merkle_hash/leaf.rs:23`, `interior.rs:13`, `interior_roots.rs:13`, `tombstone.rs:9` | public both | Swift enum-namespace / Rust module free fns (sanctioned namespacing diff); domain-separated SHA-256 via MerkleDomain tags (0x00 leaf, 0x01 interior, 0x02 tombstone); canonical byte encoding bit-identical both ports | `MerkleHashTests.swift` (18 tests: determinism, domain separation, vector sort-order independence, v2 binding, pinned v2 and non-NFC model-ID byte-order vectors) ↔ `rust/src/merkle_hash/merkle_hash_tests.rs` (17 tests; `v2_cross_port_conformance_vector` / `non_nfc_model_id_byte_order_vector` pin the same hashes as `v2CrossPortConformanceVector` / `nonNFCModelIDByteOrderVector`) | Confirmed |
| Merkle vector input | `MerkleVectorInput` (struct: modelID/vectorIndex/floats), `Sources/SubstrateLib/MerkleVectorInput.swift:12` | `MerkleVectorInput` (struct: model_id/vector_index/floats), `rust/src/merkle_hash/merkle_vector_input.rs:9` | public both | identical layout; Swift `UInt32` ↔ Rust `u32`, Swift `[Float]` ↔ Rust `Vec<f32>` | `MerkleHashTests.swift::leafWithVectors` ↔ `rust/src/merkle_hash/merkle_hash_tests.rs::leaf_with_vectors` | Confirmed |
| Keyed commitment value | `KeyedCommitmentValue` (struct: hmacBytes/keyVersion), `Sources/SubstrateLib/KeyedCommitment.swift:24` | `KeyedCommitmentValue` (struct: hmac_bytes/key_version), `rust/src/keyed_commitment/keyed_commitment_value.rs:8` | public both | identical; Swift `Int` keyVersion ↔ Rust `i64`; Swift `hexString` property ↔ Rust `hex_string()` method; Swift adds `Codable` conformance (encode/decode with any `Encoder`/`Decoder`); Rust derives `Hash + Eq` but has no `Serialize`/`Deserialize` (no serde on this struct) | `KeyedCommitmentTests.swift::hexString` ↔ `rust/src/keyed_commitment/keyed_commitment_tests.rs::hex_string` | Confirmed |
| Keyed commitment API | `KeyedCommitment` (caseless enum: `commit`), `Sources/SubstrateLib/KeyedCommitment.swift:47` | `keyed_commitment::commit` (free fn): `rust/src/keyed_commitment/commit.rs:14` | public both | Swift enum-namespace / Rust free fn (sanctioned namespacing diff); HMAC-SHA256 over canonical leaf bytes with COMMITMENT domain tag 0x03 | `KeyedCommitmentTests.swift` (12 tests across commitment and audit log: determinism, domain separation, key variation, vectors, hex, audit entries) ↔ `rust/src/keyed_commitment/keyed_commitment_tests.rs` (12 tests, including hex and merge convergence) | Confirmed |
| Commitment audit entry | `KeyedCommitmentAuditEntry` (struct): `Sources/SubstrateLib/KeyedCommitmentAudit.swift:24` | `KeyedCommitmentAuditEntry` (struct): `rust/src/keyed_commitment/keyed_commitment_audit_entry.rs:12` | public both | identical fields; deterministic content-ID via SHA-256 over (drawerId + hmacBytes + keyVersion + tombstoneHLC.wireBytes + reason + NUL) | `KeyedCommitmentTests.swift::deterministicID` ↔ `rust/src/keyed_commitment/keyed_commitment_tests.rs::audit_entry_deterministic_id` | Confirmed |
| Commitment audit log | `CommitmentAuditLog` (struct, G-Set CRDT): `Sources/SubstrateLib/KeyedCommitmentAudit.swift:89` | `CommitmentAuditLog` (struct, HashMap-backed): `rust/src/keyed_commitment/commitment_audit_log.rs:12` | public both | identical semantics: add (idempotent), merge (set union), orderedEntries (tombstone-HLC sorted), entries(forDrawer:) | `KeyedCommitmentTests.swift` (round-trip, idempotent, merge, ordered) ↔ `rust/src/keyed_commitment/keyed_commitment_tests.rs` (same scenarios) | Confirmed |
| `ts` parameter on verb methods | `ts: Double = 0.0` on all nine verbs (`capture`, `reanchor`, `mutate`, `withdraw`, `expunge`, `recall`, `propose`, `associate`, `learn`): `Sources/SubstrateLib/Verbs.swift` | `ts: f64` (required, no default) on the same nine: `rust/src/verbs/substrate/substrate_impl.rs` | public both | Swift defaults `ts` (and `actor` on the eight mutating verbs); Rust has no defaults, every caller passes both. Both: caller-supplied epoch seconds, SubstrateLib never reads a clock | `SubstrateLibTelemetryTests.swift::§2 enabled gate` ↔ `tests/substrate_lib_telemetry_tests.rs::enabled_gate_capture_emits_one_sample` | Confirmed |

### Read-anchored notes

Two points, both reflected in § 2 above and in this table:

1. **`AuditGateError` does not exist.** `AuditGate.admit` returns
   `Result<AuditEvent, GateViolation>` on **both** ports
   (`Sources/SubstrateLib/AuditGate+Admit.swift:24`,
   `rust/src/audit_gate/admit.rs:19`). `GateViolation` is the authoritative
   gate-error surface; its `basisViolation` case wraps the underlying
   `RowStateError`.
2. **`Substrate` is stateful; gate/automaton ops are free functions in
   Rust.** `Substrate` is a real `struct` with `mutating`/`&mut self`
   verb methods, while the gate, automaton, and freeze operations are a
   Swift caseless-`enum` namespace vs Rust module free functions: the
   sanctioned namespacing difference, not drift.

Rows marked `Gap` are code parity gaps, each listed in
SUBSTRATELIB_SPEC § 9: neither `Substrate` driver calls `admit`
(BUG-1), the gate telemetry
helpers have no production caller (BUG-4), the Rust transition table
is not public (BUG-7) and the Swift metric names are not public
(BUG-8). Every other row is `Confirmed`.

## § 6: Examples

The consumer slot is the capture-channel field the AuditGate tests
freeze (`AuditGateTests.channel`, Rust `audit_gate::tests::ch`):
operational bits 0-3, legal values 0-5. It meets no basis slot (the
basis lives in the adjective column), so `freeze` accepts it. A
union slot that overlaps a basis slot in the same column, such as
adjective bits 24-26 (the basis `flags` slot), is refused with
`basisCollision`.

```swift
import Foundation
import SubstrateTypes
import SubstrateLib

let estateUUID = UUID()
let anchor = LatticeAnchor(udcCode: 1, qidPointer: 0)

// The consumer's union: one operational field. The basis (state,
// sensitivity, exportability, trust, flags) is built in.
let channelSlot = FieldSlot(
    column: .operational, shift: 0, width: 4, label: "captureChannel",
    legalValues: [0, 1, 2, 3, 4, 5]
)
let vocab = try VocabularyValidator.freeze(union: [channelSlot]).get()

// A write to a basis field addresses it by (column, shift, width).
let stateSlot = FieldSlot(column: .adjective, shift: 0, width: 6, label: "state")

// Capture a brand-new row: no prior, the capture verb, an initial
// state of active (raw 0).
let captureEvent = try AuditGate.admit(
    estateUuid: estateUUID,
    rowId: UUID(),
    nounType: .drawer,
    verb: .capture,
    prior: nil,
    priorLatticeAnchor: nil,
    writes: [FieldWrite(slot: stateSlot, value: Int64(RowState.active.rawValue)),
             FieldWrite(slot: channelSlot, value: 2)],
    afterLatticeAnchor: anchor,
    vocabulary: vocab,
    hlc: HLC(physicalTime: 1, logicalCount: 0, nodeID: 0),
    actor: "alice",
    event: nil,       // record the verb's own name, "capture"
    reason: nil
).get()
// captureEvent.verb == "capture"
// captureEvent.afterBitmaps.operational & 0xF == 2

// Mutate the channel. The state stays active, which is what
// (active, mutate) produces, so the gate admits it.
let after = captureEvent.afterBitmaps
let mutateEvent = try AuditGate.admit(
    estateUuid: estateUUID,
    rowId: captureEvent.rowId,
    nounType: .drawer,
    verb: .mutate,
    prior: BitmapFields(adjective: UInt64(bitPattern: after.adjective),
                        operational: UInt64(bitPattern: after.operational),
                        provenance: UInt64(bitPattern: after.provenance)),
    priorLatticeAnchor: captureEvent.afterLatticeAnchor,
    writes: [FieldWrite(slot: channelSlot, value: 5)],
    afterLatticeAnchor: captureEvent.afterLatticeAnchor,
    vocabulary: vocab,
    hlc: HLC(physicalTime: 2, logicalCount: 0, nodeID: 0),
    actor: "alice",
    event: nil,
    reason: "channel corrected"
).get()
// mutateEvent.afterBitmaps.operational & 0xF == 5
// mutateEvent.reason == "channel corrected"
```

```rust
use substrate_lib::audit_gate::{self, Column, FieldSlot, FieldWrite, GateViolation};
use substrate_lib::row_state::BitmapFields;
use substrate_types::{HLC, LatticeAnchor, NounType, RowId, RowVerb};

fn example() -> Result<(), GateViolation> {
    let estate_uuid: u128 = 1;
    let anchor = LatticeAnchor::new(1, 0);
    let channel = FieldSlot::with_values(Column::Operational, 0, 4, "captureChannel",
                                         &[0, 1, 2, 3, 4, 5]);
    let vocab = audit_gate::freeze(vec![channel.clone()]).expect("no basis collision");
    let state = FieldSlot::new(Column::Adjective, 0, 6, "state");

    let capture_event = audit_gate::admit(
        estate_uuid, RowId(2), NounType::Drawer, RowVerb::Capture,
        None, None,
        &[FieldWrite { slot: state, value: 0 },          // active
          FieldWrite { slot: channel.clone(), value: 2 }],
        anchor, &vocab, HLC::new(1, 0, 0), "alice",
        None,                                             // record "capture"
        None,
    )?;

    let (adj, op, prov) = capture_event.after_bitmaps;
    let mutate_event = audit_gate::admit(
        estate_uuid, capture_event.row_id, NounType::Drawer, RowVerb::Mutate,
        Some(BitmapFields { adjective: adj as u64, operational: op as u64, provenance: prov as u64 }),
        Some(anchor),
        &[FieldWrite { slot: channel, value: 5 }],
        anchor, &vocab, HLC::new(2, 0, 0), "alice",
        None,
        Some("channel corrected".to_string()),
    )?;
    assert_eq!(mutate_event.after_bitmaps.1 & 0xF, 5);
    Ok(())
}
```

## § 7: Known defects

The defects are defined in SUBSTRATELIB_SPEC § 9, which keeps the
requirement each one breaks. This list maps them to this document.
Document lines refer to this file; code paths are relative to
`packages/libs/SubstrateLib/`.

| Bug | Where this document records it | Code |
|---|---|---|
| BUG-1: the `Substrate` driver does not call `admit` | § 2; Concordance, in-memory verb driver | `Sources/SubstrateLib/Verbs.swift:471` (`appendAudit`); `rust/src/verbs/substrate/substrate_impl.rs` (`append_audit`) |
| BUG-4: `admit` emits none of its metrics | § 2; Concordance, telemetry emit helpers | `Sources/SubstrateLib/AuditGate+Admit.swift:24-133`; `rust/src/audit_gate/admit.rs:19-118`; helpers `Sources/SubstrateLib/emitAuditGateAdmit.swift:21`, `emitAuditGateReject.swift:18`, `emitWriteGateAdmitted.swift:14`, `emitWriteGateRejected.swift:15`; `rust/src/substrate_lib_telemetry/emit_audit_gate_admit.rs:15`, `emit_audit_gate_reject.rs:12`, `emit_write_gate_admitted.rs:12`, `emit_write_gate_rejected.rs:13` |
| BUG-5: no shared AuditGate, automaton, forbidden-combination or verb vector files | § 5, the "Required, missing" entry | no shared vector file in `Tests/` or `rust/tests/`; the verb vectors are mirrored inline in `Tests/SubstrateLibTests/VerbsParityVectorTests.swift` and `rust/tests/verbs_parity_vectors.rs` |
| BUG-6: the verbs write through no `StorageRow` interface | § 2 (requirement: SPEC § 2) | `Sources/SubstrateLib/Verbs.swift:62-63`; `rust/src/verbs/substrate.rs:14-15` |
| BUG-7: the Rust transition table is not public | § 2; Concordance, row-state automaton namespace | `rust/src/row_state/transitions.rs:8-9`; Swift `Sources/SubstrateLib/RowStateAutomaton+Transitions.swift:11` |
| BUG-8: the Swift metric names are not public | §§ 1–3; Concordance, telemetry metric-name constants | `Sources/SubstrateLib/SubstrateLibTelemetry.swift:77`; Rust `rust/src/lib.rs:36` |
