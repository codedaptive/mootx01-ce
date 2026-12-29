# SUBSTRATELIB changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from SUBSTRATELIB_INTERFACE.md on 2026-11-22

### 3.3.4 -- 2026-11-09

Tracks SPEC 3.3.4 (which adds § 9 BUG-9), PATCH: remove temporal wording;
source anchors refreshed; the 2.4.2 entry names the crate's moot-test metadata
table in plain words. No public signature or behaviour changed.

### 3.3.3 -- 2026-11-08

Tracks SPEC 3.3.3, PATCH: test inventory correction. Tests whose outcome is
decided by SubstrateTypes, SubstrateKernel or SubstrateML are no longer in this
package (R-338); new tests are listed in § 5. No public signature or requirement changed.

### 3.3.2 -- 2026-10-28

Tracks SPEC 3.3.2, PATCH: documentation only; no public signature or behaviour
changed. The 2.0.3 and 2.0.2 changelog entries no longer name the review agent
who raised the finding; they state the fact.

### 3.3.1 -- 2026-10-28

Tracks SPEC 3.3.1, PATCH: documentation only; no public signature or behaviour
changed. The opening line under the § 2 `Substrate`, `SubstrateError` heading
names `Substrate` as the in-memory reference driver struct, not a namespace. The
consumer statements the SPEC corrects (§ 1: no kit constructs `Substrate`;
LocusKit calls `admit`, the automaton and `MerkleHash`; its production content-ID
callers are Rust-only, but Swift tests reach internal `contentID` via `@testable import SubstrateLib`)
are in the SPEC, which this document does not repeat. Its line citations are unchanged.

### 3.3.0 -- 2026-10-28

Tracks SPEC 3.3.0, MINOR: a new requirement and a visible change in Swift.
`SubstrateError` has one text per case in both ports (the § 2 table, which
SPEC § 6 states with the rendering rule). Swift `SubstrateError` supplies
`description` and `errorDescription`, both the Rust `Display` text, so
`"\(error)"` and `localizedDescription` print it. Twin tests:
`SubstrateErrorTextTests` and `rust/tests/substrate_error_text.rs`. Corrections
in the same edit: the Swift-only cases `proposalRequired` and
`nonProposalCannotUseProposalVerb` are described as declared with text and as
produced by no verb (the Swift driver does not construct them), and the
concordance row names the twin tests. The § 1 source list names
`SubstrateErrorText.swift`, and the § 5 totals are recounted. Line citations
into this document are re-anchored.

### 3.2.7 -- 2026-10-28

Tracks SPEC 3.2.7, PATCH: no public signature or behaviour changed. The S-4
refusal text is one string in both ports, `S-4: accepted row must have
sensitivity <= elevated`; the Swift port now emits the ASCII `<=` where it
emitted U+2264. Twin tests pin the full string on the validate path
(`RowStateAutomatonTests`, `row_state.rs`) and on the verbs path (`VerbsTests`,
`verbs_parity_vectors.rs`). The § 5 per-suite test counts are updated for those
four new tests: RowStateAutomatonTests 26, VerbsTests 25, `row_state.rs` 28,
`verbs_parity_vectors.rs` 16.

### 3.2.6 -- 2026-10-28

Tracks SPEC 3.2.6, PATCH: no public signature changed. The § 10 verb-edge
predicate (`canTransition` in Swift, `verbs::can_transition` in Rust) now
returns true for `(contested, expunge) → tombstoned` in both ports, as
cookbook 2.0.10 § 9.3 (line 2637) gives it; the accepted edge stays refused.
SPEC § 5.2 counts move to 35 § 10 edges, 27 with a § 9 edge and eight
without, and states S-4 and S-2 (S-182). Test counts: RowStateAutomatonTests
25, row_state.rs 27. Source anchors are re-anchored to the new lines.

### 3.2.5 -- 2026-10-28

Tracks SPEC 3.2.5, PATCH: no public signature or behaviour changed. The
SPEC § 5.2 cookbook line citations are re-anchored to cookbook 2.0.10,
and the I-22 citation names § 9.5 and § 9.9. The S-3 citations in four
source comments move from cookbook § 9.5 to § 9.3 and § 9.4, and the
other source-comment section citations are corrected (K-730).

### 3.2.4 -- 2026-10-27

Tracks SPEC 3.2.4, PATCH: no public signature or behaviour changed. The
SPEC § 5.3 sentence "Seal custody code outside the package writes it"
(3.2.2) is corrected: adjective bit 27 has no writer yet (BUG K-571). K-729.

### 3.2.3 -- 2026-10-27

Tracks SPEC 3.2.3, PATCH: no public signature or behaviour changed. The
SPEC removes an obsolete cookbook-override note and refreshes cookbook
and in-document line citations.

### 3.2.2 -- 2026-10-25

Tracks SPEC 3.2.2, PATCH: documentation pointers only; no public signature
or behaviour changed. The § 2 content-ID test pointers now name
`content_id_shared_vector` at `rust/src/audit_gate.rs:684` (it was :678). The
BUG-4 row now points at Concordance
line 859, the telemetry emit-helpers row that carries the gap, not line 856,
the write-gate row.

### 3.2.1 -- 2026-10-24

Tracks SPEC 3.2.1, PATCH: brings Swift to the stated requirement that hashes
are bit-identical across ports. Swift now sorts and compares model IDs by
UTF-8 bytes to match Rust and the canonical leaf preimage; model IDs are not
NFC-normalised. KeyedCommitment shares this encoder. ASCII IDs are unchanged;
all shipped model IDs are ASCII and every out-of-zone production caller passes
empty vectors, so no stored hash moves. The new pinned non-NFC twin leaf vector
raises the test counts to Swift 215 (182 unit + 33 conformance) and Rust 158
(90 lib + 68 integration). No public signature or byte layout changed.

### 3.2.0 -- 2026-10-24

MINOR (S-65, LocusKit R-279). Tracks SPEC 3.2.0: `mutate` → `regradeFromSource` is newly admitted in both ports; test counts and source anchors refreshed, no other behaviour change.

### 3.1.0 -- 2026-10-24

Tracks SPEC 3.1.0, MINOR. The doc lines of `can_transition` (Rust) and
`RowStateAutomaton.canTransition` (Swift) now state that they are the § 10
verb-edge predicate, read only by `Substrate.mutate` and `withdraw`, and that
eight of the edges they admit have no key in the § 9 table (SPEC § 5.2). No
signature or code change.

### 3.0.0 -- 2026-10-24

Tracks SPEC 3.0.0, MAJOR. S-1 on an accepted row now admits only trust raws 3,
4 and 5. This rebooks the S-1 floor introduced in 2.6.0 as MAJOR (VERSIONING
§ 3.3): S-1 refuses ambient (6) on every gated write that keeps a row accepted,
which redefines the stated requirement that ambient is admitted. The S-1
refusal text is now `S-1: accepted row must have trust canonical, derived or
proposed`, and consumers' accepted rows at trust 6 are refused on gated mutate
until moved to trust 3-5. No public signature changed. The Rust test
`accepted_accepts_declared_trust_raw_three_to_five` is renamed
`accepted_allows_canonical_derived_and_proposed_trust` (twin of the Swift
`testAcceptedAllowsCanonicalDerivedAndProposedTrust`); the S-1 comments cite
cookbook § 9.5 and § 2.6. The 2.7.0 verb-table change (a rejected row admits only `expunge`, S-16) ships in this version too (K-528). Test counts unchanged. Source anchors refreshed.

### 2.7.0 -- 2026-10-24

Tracks SPEC 2.7.0: a rejected row admits only `expunge` (→ `tombstoned`) in the
§ 10 verb table; `confirm` on a rejected row is refused with
`invalidStateTransition(from: .rejected, to: .accepted, verb: "confirm")` (S-16)
in both ports. Behaviour change in the reference driver; no public signature
change. Test counts refreshed (Swift 212: 179 unit + 33 conformance; Rust 155:
87 lib + 68 integration). Source anchors refreshed.

### 2.6.0 -- 2026-10-24

Tracks SPEC 2.6.0: S-1 admits only canonical (3), derived (4) or proposed
(5) trust; ambient (6), raws 0-2 and undeclared raws 7-63 are refused
with `S-1: accepted row must have trust canonical, derived or proposed`.
§ 5 records the 2026-10-24 passing runs: Swift 210 (177 unit + 33
conformance), Rust 153 (86 lib + 67 integration, `serde-support` enabled).
Source anchors refreshed; no public signature or transition-table change.

### 2.5.0 -- 2026-10-24

Tracks SPEC 2.5.0: the §9 lifecycle table gains three Cluster-A `mutate` self-loops without changing public signatures or the §10 verb table; § 5 records the 2026-10-24 passing runs (Swift 209: 176 unit + 33 conformance; Rust 152: 86 lib + 66 integration), and shifted source anchors are refreshed.

### 2.4.2 -- 2026-10-24

At 2.4.2, the crate's moot-test metadata table in `rust/Cargo.toml` listed the
test feature serde-support, so the default Rust gate (`make test-one`) ran all 149
tests, the 28 wire-format conformance tests included. § 5 restated. No
contract change; no public API change.

### 2.4.1 -- 2026-10-24

Rust integration tests are one program: `rust/tests/main.rs` declares each
test file as a module (`autotests = false`, `[[test]] name = "main"`). The
process-wide Intellectus lock is `crate::serial::global_lock()` in
`tests/serial/mod.rs`, shared by the telemetry module (it replaces the
module-private `GLOBAL_LOCK`). The `serde-support` gate moves from a file-level
`#![cfg]` to the `mod` line in `tests/main.rs`. § 5 entries updated to match.
No contract change; no public API change.

### 2.4.0 -- 2026-10-20

Rows tracked with SPEC 2.4.0: the §9 lifecycle table gains `contested` →
`superseded` on `supersede` (R-150 item 1) in both ports; no signature
changed. The § 5 counts are restated from the 2026-10-20 run (Swift 173 in
25 suites plus 33 conformance; Rust 121 run, 149 defined), and the
`row_state.rs` anchors in § 2 are moved by the three lines the new edge
adds.

### 2.3.0 -- 2026-10-19

§ 2 documents the refusals SPEC § 5.2, § 5.3 and § 6 now state for both
ports. `mutate` refuses an undeclared new state raw with
`forbiddenStateCombination` (Rust `ForbiddenStateCombination`) before the
transition check, and the shared S-1 rule also refuses an undeclared trust
raw. No signature changed. MINOR, because the refusals add requirements
without invalidating an existing one.

Anchors re-pointed for the shifted sources: the § 1 Rust re-exports, the
§ 2 `transitions` and `admit` notes, the Concordance rows, the § 7 code
anchors and the BUG table. The BUG-1, BUG-4 and BUG-7 cites follow the new
code lines.

### 2.2.0 -- 2026-10-17

§ 2 states the one-`Substrate`-per-estate contract (SPEC § 5.1) for Swift
`Substrate.init(estateUuid:hlc:)` and Rust `Substrate::new`: each instance
has its own row-id counter, so two instances on one estate mint colliding
ids; there is no counter namespace. MINOR, because it adds a requirement
on consumers without invalidating an existing one.

Anchors corrected, with no API changed: the § 1 Rust re-export lines, the
§ 2 `transitions`, `content_id_shared_vector` and `SubstrateLibMetric` /
`metric` anchors, every Concordance row whose cite had drifted, the
read-anchored `admit` notes, and the § 7 code anchors and document line
numbers. § 5 names both values the conformance smoke suite compares. The
1.2.0 entry no longer carries a finding id.

### 2.1.1 -- 2026-10-17

Driver text brought in line with the code. No requirement changed, so PATCH.
Both `Substrate` drivers mint row ids the same way (Swift `allocRowId`, Rust
`alloc_row_id`) and apply the same forbidden-combination rules
(`ForbiddenCombinations.check`, `row_state::check_forbidden_combinations`).
§ 2 (driver note and the private `next_row_seq` comment), the Concordance rows
for the row identifier and the in-memory verb driver, and the Gap summary say
so. The pinning vectors are named: Set A and Set B in
`rust/tests/verbs_parity_vectors.rs`, `VerbsParityVectorTests.swift`, and
`VerbsTests.swift` (`testAccepted*`). The row identifier row is `Confirmed`.
BUG-2 and BUG-3 are removed from the § 7 table, with the numbering of the other
rows unchanged (SPEC § 9). Row anchors for the `RowId` alias, its re-export,
and the driver struct are corrected.

Corrections in this revision, with no requirement changed. The BUG-1 and
BUG-6 anchors in § 7 follow the current code (`appendAudit`, `append_audit`,
`rows`, `auditEvents`). The § 5 "Required, missing" entry and the BUG-5 row
say that the verb vectors exist as mirrored inline vectors while the shared
vector files remain absent. The § 5 counts are measured: Swift 164 tests in
25 suites; Rust 112 run, 140 defined, the file list now names
`verbs_parity_vectors.rs`. The § 2 concordance rows for `SubstrateError` and
the row-state automaton namespace carry corrected anchors.

### 2.1.0 -- 2026-10-14

Synced to the code; the kit version, shared with SUBSTRATELIB_SPEC.
§ 1 lists every Swift and Rust public function per file, marks the
telemetry layer and `canonical_leaf_bytes` non-public, and records the
Rust substrate-types re-exports. § 2: full `Substrate` verb signatures
in both ports (`ts` on all nine verbs); Swift
`canTransition(from:to:viaVerb:)`; Rust `row_state` keeps the public
`TRANSITIONS` contract (the code's table is private, SPEC § 9 BUG-7),
`validate(state, verb, fields)` and `TransitionKey { from, verb }`;
Rust `FieldSlot.label: String` with its constructors and accessors,
`basis()`, `slot_for`, tuple `GateViolation` variants and the real
`admit` parameter names; Swift `SubstrateLibMetric` keeps its public
contract (`internal` in the code, SPEC § 9 BUG-8). § 1 notes that removal
of the Rust re-exports is pending a ruling. § 3
names every namespace in both ports. § 5 lists the real test files and
counts (Swift 157 tests in 24 suites plus 33 in 3; Rust 129 defined,
101 run, 28 wire-format tests behind `serde-support`). § 6 examples
pass `event` and `reason` and freeze a slot that meets no basis slot.
Concordance: line anchors, test counts and bindings, telemetry
visibility, the `ts` row and the `BitmapFields` binding corrected;
rows with a parity gap are marked `Gap`. § 5 names the required,
missing conformance gates and shared vector files (SPEC § 9 BUG-5).
New § 7 Known defects, BUG-1 to BUG-8.

### 2.0.4 -- 2026-10-13

Changelog wording: process references removed. No contract change.

### 2.0.3 -- 2026-10-07
The AuditGate source pointers in §2, the concordance table and its notes point at
the current lines (review round 3, finding 1; most were stale before this change).

### 2.0.2 -- 2026-10-07
§2 Swift `GateViolation` block and the §4 Errors table list `unregisteredEventName`
(review round 2).

### 2.0.1 -- 2026-10-07
The "Gate violation surface" concordance row lists `unregisteredEventName`.

### 2.0.0 -- 2026-10-07
Breaking (VERSIONING.md: a consumer must act). `admit` takes `event` and `reason` with
no defaults in either port (Rust gained two required arguments in 1.5.0; Swift's
defaults are gone). A recorded name other than the verb's token must be registered in
the new closed table `AuditGate.recordedEventNames` / `audit_gate::recorded_event_names`,
else the new `GateViolation` case `unregisteredEventName` / `UnregisteredEventName`.

### 1.5.0 -- 2026-10-07
`AuditGate.admit` / `audit_gate::admit` gain the recorded event name
(`event`, default the verb's token; the content ID is computed over it)
and `reason` (recorded on the event, not part of the ID), both ports. Swift defaults both to nil;
Rust takes them as explicit `Option`s. Signatures in §2 and the write-gate
concordance row updated.

### 1.4.0 -- 2026-07-16
Added `Codable` to `KeyedCommitmentValue` Swift signature (§2 and concordance table
"Keyed commitment value" row); the conformance was present in source (`KeyedCommitment.swift:26`)
but omitted from the doc. Rust `KeyedCommitmentValue` has no serde derivation: noted in the
concordance row. Added `audit_gate::content_id` (`pub fn`) to §2 Rust `audit_gate` block, §3,
and a new concordance table row ("Event-identity hash fn"): the Rust function is public for
conformance harness use; the Swift equivalent `AuditGate.contentID` is `internal`.

### 1.3.0 -- 2026-07-16
Corrected `Vocabulary.basis` type from `[FieldSlot]` (array) to `Set<FieldSlot>` in
the Swift signature block. Corrected Rust `freeze` parameter from `HashSet<FieldSlot>`
to `Vec<FieldSlot>`. Added second `MerkleHash.interior` overload (Swift
`interior(childRoots:[(UUID,MerkleRoot)])`) and its Rust counterpart
`interior_roots`: used at wing/estate level where children carry MerkleRoots
rather than ContentHashes. Added prose note explaining the second interior overload.
Updated concordance table row for "Row-state automaton namespace" to document the
Rust-only `verbs::can_transition(from, to, verb)` convenience predicate (module and
signature differ from Swift `canTransition(from:on:)`).

### 1.2.0 -- 2026-06-28
Security fix: corrected vectorIndex/vector_index type from Int32/i32 to
UInt32/u32 in MerkleVectorInput interface docs and parity table. Updated
v2 canonical leaf encoding note: model_id and vector_index are now written
into the preimage before the float payload. Cross-port pin added
to canonical_leaf_bytes description. Parity table vector-input row updated.

### 1.1.0 -- 2026-06-20
Added six new public types for the node-integrity contract §16-17: MerkleHash, MerkleVectorInput,
KeyedCommitment, KeyedCommitmentValue, KeyedCommitmentAuditEntry,
CommitmentAuditLog. Updated §1 layout (4→7 files), §2 type docs,
concordance table (6 new rows), and §5 test entry points.

### 1.0.0 -- 2026-06-14
Established under VERSIONING.md: version number removed from the filename; front matter normalized; baselined at 1.0.0.

## Earlier entries, moved from SUBSTRATELIB_SPEC.md on 2026-11-22

### 3.3.4 -- 2026-11-09

PATCH: clarify sealed-bit custody and remove temporal wording; § 9 gains
BUG-9: the `Substrate` driver's `associate` discards its endpoints, signal
sources and weight; the fix follows LocusKit's `Association`. Source anchors
refreshed. No requirement or behaviour changed.

### 3.3.3 -- 2026-11-08

PATCH: version follows INTERFACE (one kit version); no requirement changed.

### 3.3.2 -- 2026-10-28

PATCH: documentation only; no requirement, interface or behaviour changed. The
1.4.1 changelog entry no longer names the review agents who raised its finding;
it states the fact (S-3 bars only the direct `accepted` → `tombstoned` edge).

### 3.3.1 -- 2026-10-28

PATCH: documentation only; no requirement, interface or behaviour changed. The
consumer statements are corrected to today's callers, per port. § 1 no longer
calls LocusKit "the canonical verb-driver": no kit constructs the `Substrate`
reference driver in either port, and `canTransition` / `verbs::can_transition`
have no caller outside this package. LocusKit's stores and source re-grade call
`AuditGate.admit` in both ports, the events its estate verbs author themselves
are built as `AuditEvent` values directly, and production callers of
`audit_gate::content_id` are Rust-only. Swift `contentID` is `internal` but
reachable from LocusKit tests via `@testable import SubstrateLib`. The automaton
is called directly and through `admit`; the Estate Merkle rollup calls `MerkleHash`.
§ 1 labels production site lists as examples and names GeniusLocusKit's production
and test uses of the re-exports. § 2 and § 3 follow the same statements. The
§ 5.1 note on LocusKit's use of an `admit`-returned event no longer implies it drives
the `Substrate` driver. The § 5.2 identity-refresh citation points at the
current LOCUSKIT_SPEC section, the § 9 BUG-6 anchors into PersistenceKit and
ObserverSink are re-anchored, and the § 9 citations of this document's own
lines are re-anchored to this version. The documentation of the declared but
never constructed `SubstrateError` cases is unchanged (S-192).

### 3.3.0 -- 2026-10-28

MINOR: a new requirement, and a visible change in Swift. § 6 now states the
text each `SubstrateError` case renders to, one table for both ports. Swift
`SubstrateError` now supplies `description` and `errorDescription`, both the
Rust `Display` text, so `"\(error)"`, `String(describing:)` and
`localizedDescription` print it. Rust's `Display` is unchanged. Row states print
as PascalCase variant names, row ids as `RowId(<decimal u128>)`.
Twin tests pin the table: Swift `SubstrateErrorTextTests` and
`rust/tests/substrate_error_text.rs`. The two Swift-only cases,
`proposalRequired` and `nonProposalCannotUseProposalVerb`, stay declared and
carry text; no verb produces them. Two corrections in the same edit: § 6 no
longer names LocusKit as a caller of `SubstrateError` (no LocusKit code names
or constructs it), and the `mutate` refusal states its rendered text. The § 9
line citations into §§ 7 and 8 are re-anchored to this version.

### 3.2.7 -- 2026-10-28

PATCH: no public signature or behaviour changed in the contract. The § 5.2 S-4
refusal is one string in both ports, `S-4: accepted row must have sensitivity
<= elevated`. The Swift port emitted U+2264 in place of `<=`; it now emits the
ASCII form, so the two ports' refusal text is byte-identical. Twin tests pin the
full string in both ports on the validate path and on the verbs path. The
§ 5.2 S-4 paragraph keeps its ten lines, so the later line citations into this
document still hold.

### 3.2.6 -- 2026-10-28

PATCH: no public signature changed. The § 10 verb table admits
`(contested, expunge) → tombstoned` in both ports, as cookbook 2.0.10 § 9.3
(line 2637) gives it; `canTransition` and `verbs::can_transition` return true
for that edge. The accepted edge stays refused (S-3). The § 5.2 counts move to
35 § 10 edges, 27 with a § 9 edge and eight without. § 5.2 states S-4 and S-2
from the shipped behaviour of both ports (S-182); no rule is added. The source
anchors that the new lines moved are re-anchored in this document, in
SUBSTRATELIB_INTERFACE and in the lane guide.

### 3.2.5 -- 2026-10-28

PATCH: documentation only; no requirement, interface or behaviour
changed. The § 5.2 cookbook line citations are re-anchored to cookbook
2.0.10 (K-730), and the § 5.2 list states that version once. The
`(pending, automated_confirm)` entry now also cites its § 9.3 line
(2628). The I-22 citation names both § 9.5 (state form) and § 9.9
(sensitivity form). The S-3 citations in four source comments move from
cookbook § 9.5 to § 9.3 and § 9.4, and the other source-comment section
citations are corrected to the 2.0.10 sections (K-730).

### 3.2.4 -- 2026-10-27

PATCH: documentation only; no requirement, interface or behaviour
changed. § 5.3 corrects the 3.2.2 sentence "Seal custody code outside the
package writes it": adjective bit 27 (sealed) is assigned to seal custody
and has no writer yet (BUG K-571). K-729.

### 3.2.3 -- 2026-10-27

PATCH: documentation only; no requirement, interface or behaviour
changed. The § 5.2 note that read cookbook § 10.4 and § 9.3 with the S-16
and S-3 overrides is removed: the cookbook (2.0.6) no longer lists
`rejected` as a withdraw source or grants `(accepted, expunge)`. The
eight-edge list's cookbook line citations now point at cookbook 2.0.9.
The § 9 BUG-5 and BUG-7 line anchors are corrected to the § 7 span and
the RowStateAutomaton vectors bullet after the deletion.

### 3.2.2 -- 2026-10-25

PATCH: documentation clarifications only; no requirement, interface or
behaviour changed. § 5.3 now states that adjective bit 27 (sealed) lies
outside the gate vocabulary: no basis slot covers it; without a consumer
union slot the gate neither validates, sets, clears nor checks it, and
carries it from the prior row as found (0 on capture). Seal custody code
outside the package writes it. The note after the eight-edge list now gives
three reasons, matching the three bullets that follow it.

### 3.2.1 -- 2026-10-24

PATCH: brings Swift to the stated requirement that hashes are bit-identical
across ports. Swift now sorts and compares model IDs by UTF-8 bytes, matching
Rust and the bytes written into the canonical leaf preimage (§ 5.4). Model IDs
are not NFC-normalised; canonically equivalent spellings with different bytes
remain different IDs. The shared encoder gives KeyedCommitment the same order.
ASCII IDs are unchanged. All shipped model IDs are ASCII, and every out-of-zone
production caller passes empty vectors, so no stored hash moves. A new pinned
non-NFC twin leaf vector verifies byte order in both ports (§ 7); the parity
list now has seven pinned values. No public signature or byte layout changed.

### 3.2.0 -- 2026-10-24

MINOR (S-65, LocusKit R-279). § 5.3 registers `mutate` → `regradeFromSource` in both ports, retaining the stored event name; no other behaviour change.

### 3.1.0 -- 2026-10-24

MINOR (S-47). § 5.2 states the split between the two transition tables. The
§ 9 lifecycle table is keyed on `RowVerb` and is read through `validate`. The
§ 10 verb table is the verb-edge predicate for `MutationKind` and `withdraw`,
read only by `Substrate.mutate` and `Substrate.withdraw`. § 5.2 names the eight
§ 10 edges that have no § 9 key, with their cookbook lines, and no sentence
promises that one table will replace the other. The sentence calling the § 9
table the canonical encoding of cookbook § 9.3 is corrected. The S-41 sentence
(K-539) names raws 0-2 as reaching an accepted row only from a peer or from a
writer that skips S-1. The R-150 and R-122 references in § 5.2 are replaced
with the rule descriptions. No code changed.

### 3.0.0 -- 2026-10-24

MAJOR. § 5.2 S-1 now admits only trust raws 3, 4 and 5 (canonical, derived,
proposed) on an accepted row. This rebooks the S-1 floor introduced in 2.6.0 as
MAJOR (VERSIONING § 3.3): S-1 refuses ambient (raw 6) on every gated write that
keeps a row accepted, which redefines the stated requirement that ambient is
admitted. Consumers' accepted rows at trust 6 are refused on gated mutate until
a write moves them to trust 3-5. The S-1 refusal text is now `S-1: accepted row
must have trust canonical, derived or proposed`. § 5.2 gains one sentence
(S-41) on accepted rows with trust outside 3-5: they stay readable and can leave
accepted. The S-1 citation moves to cookbook § 9.5 and § 2.6 (K-504); the Rust
test `accepted_accepts_declared_trust_raw_three_to_five` is renamed
`accepted_allows_canonical_derived_and_proposed_trust` (K-505). The 2.7.0 verb-table change (a rejected row admits only `expunge`, S-16) ships in this version too (K-528). Source anchors
refreshed.

### 2.7.0 -- 2026-10-24

§ 5.2 states that the § 10 verb table admits only `expunge` (→ `tombstoned`)
out of `rejected`, matching the § 9 table. `confirm` on a rejected row is
refused in both ports with `invalidStateTransition(from: .rejected, to:
.accepted, verb: "confirm")` (S-16); the § 10 entry `(rejected, confirm) →
accepted` is removed from the Swift `verbTable` and the Rust `transition`
table. Behaviour change in the reference driver; no public signature change.
Source anchors and § 9 self line references refreshed.

### 2.6.0 -- 2026-10-24

§ 5.2 and § 6 restrict S-1 to canonical (3), derived (4) or proposed (5)
trust in both ports, per cookbook §2.6 and R-122 item 2. Ambient (6) is
declared but refused, alongside raws 0-2 and undeclared raws 7-63, with
`S-1: accepted row must have trust canonical, derived or proposed`.
Source anchors refreshed; no public signature or transition-table change.

### 2.5.0 -- 2026-10-24

§ 5.2 adds `mutate` self-loops on `pending`, `contested` and `accepted` for active-cluster identity refresh (36 lifecycle edges total); the accepted self-loop still checks forbidden combinations. Paired tests and whole-table pins cover both ports; source anchors refreshed.

### 2.4.2 -- 2026-10-24

Version aligned with SUBSTRATELIB_INTERFACE 2.4.2 (one number per kit, VERSIONING.md §5 rule 6). The default Rust gate now runs the `serde-support` wire-format tests; no behavioral or contract change.

### 2.4.1 -- 2026-10-24

Version aligned with SUBSTRATELIB_INTERFACE 2.4.1 (one number per kit, VERSIONING.md §5 rule 6). The Rust integration tests are now one program (`rust/tests/main.rs`); no behavioral or contract change.

### 2.4.0 -- 2026-10-20

§ 5.2 adds the `contested` → `superseded` edge on `supersede` to the §9
lifecycle table in both ports (R-150 item 1), aligning it with the §10
verb table, and states that `pending` has no `supersede` edge. The
lifecycle table now has 33 edges. Paired tests `contestedCanBeSuperseded` /
`contested_can_be_superseded` and `pendingCannotBeSuperseded` /
`pending_cannot_be_superseded` pin both facts; the whole-table pin counts
the new edge.

### 2.3.0 -- 2026-10-19

§ 5.2, § 5.3 and § 6 state the fail-closed rules for undeclared raws, in
both ports. S-1 now refuses an accepted row whose trust raw is not
declared (raws 0-6), not only one below canonical. An undeclared prior
state decodes to `rejected` at `AuditGate.admit`, which admits only
tombstone; both ports previously decoded it to `active`. `mutate` refuses
an undeclared new state raw with `forbiddenStateCombination` before the
transition check. MINOR, because each refusal adds a requirement without
invalidating an existing one.

Anchors re-pointed with no requirement changed: § 5.2 the capture and
`validate` branches of `admit`; § 9 BUG-1, BUG-4 and BUG-7; and the
document line numbers § 9 cites.

### 2.2.0 -- 2026-10-17

§ 5.1 states the one-`Substrate`-per-estate contract for both ports: row
ids come from a per-instance counter, so two instances on one estate mint
colliding ids, and the counter carries no per-instance namespace. MINOR,
because this adds a requirement on consumers without invalidating an
existing one.

Anchors corrected, with no requirement changed: § 4 I-1 (and "cleared"
for what expunge does to `content`), I-22, I-27 and O-5; § 5.2 the
capture and `validate` branches of `admit`; § 9 BUG-1, BUG-4, BUG-7 and
BUG-8, and the document line numbers § 9 cites. The 1.2.0 entry no longer
carries finding ids.

### 2.1.1 -- 2026-10-17

§ 9: BUG-2 and BUG-3 are closed by the code, and their entries are
removed. BUG-1 and BUG-4 to BUG-8 keep their numbers. BUG-2: Rust
`is_legal_row_state` delegates to `row_state::check_forbidden_combinations`
(I-22, S-1, S-2, S-4), as Swift `isLegalRowState` delegates to
`ForbiddenCombinations.check`. Pinned by the Set A vectors in
`rust/tests/verbs_parity_vectors.rs` and by `VerbsTests.swift`
(`testAccepted*`). BUG-3: Swift `Substrate.capture` mints row ids with
`allocRowId()` (estate UUID high 64 bits, then a big-endian counter), as
Rust `alloc_row_id` does. Pinned by the Set B vectors in
`rust/tests/verbs_parity_vectors.rs` and by
`Tests/SubstrateLibTests/VerbsParityVectorTests.swift`. No requirement
changed. PATCH, because the code now meets § 4 I-22 and § 7 as written.

Anchors and wording corrected in this revision, with no requirement
changed: the BUG-1 anchors (`appendAudit`, `append_audit`) and the BUG-6
anchors (`rows`, `auditEvents`) follow the current code; the BUG-6
`StorageRow` anchor is the import in `store.rs`. BUG-5 states that the verb
vectors exist as mirrored inline vectors in both ports while the shared
vector files remain absent. § 7 lists six pinned values, adding the two Set
B row-id vectors (the estate A sequence and the estate B low-bit drop).

### 2.1.0 -- 2026-10-14

Version steps from 1.6.2 to 2.1.0 to carry the kit version, shared
with SUBSTRATELIB_INTERFACE. Synced to the code: § 1 and § 3 name
every consumer (LocusKit, CorpusKit, GeniusLocusKit Rust, the
GeniusLocusKit Swift import that uses no symbol, CognitionKit Rust
dev-dependency) and name the two stateful types, `Substrate` and
`CommitmentAuditLog`; the verb driver is the `Substrate` struct, not a
`Verbs` namespace; § 2 keeps the `StorageRow` write-through
requirement and notes that the in-memory driver does not meet it; § 4 adds I-1 and I-27, states I-22 as the cookbook § 9.5
forbidden-combination invariant, and notes the Rust const slices
under O-5; § 5.1 lists the four row-creating verbs that return an
id; § 5.2 states that `validate` takes a non-optional state and that
`admit` handles capture; § 5.4 lists four Merkle functions per port;
§ 6 widens `violatesInvariant`; § 7 records what pins parity today.
New § 9 Known defects, BUG-1 to BUG-8: requirements the code does not
meet yet, kept as requirements. BUG-6: no `StorageRow` write-through.
BUG-7: the Rust transition table is private. BUG-8: the Swift metric
names are internal.

### 1.6.2 -- 2026-10-13

Changelog wording: process references removed. No contract change.

### 1.6.1 -- 2026-10-07
§6 error model lists `unregisteredEventName`.

### 1.6.0 -- 2026-10-07
§5.3:
the recorded event name is closed. A name other than the verb's own
token must be registered for the verb in the gate's table, or the
write is refused with the new `unregisteredEventName` violation; one
entry, `contest` → `contestFromSourceRegrade`. Every caller states the
event name and reason in both ports.

### 1.5.0 -- 2026-10-07
§5.3: `AuditGate.admit` / `audit_gate::admit` take the recorded event
name and a reason. The
verb still drives the state check; the content ID is over the recorded
name; the reason is not part of the ID. Callers that annotated a gate
event afterwards now pass the reason in.

### 1.4.1 -- 2026-10-07
§5.2 review round 1: S-3 bars only the direct `accepted` →
`tombstoned` edge; a row that has left `accepted` through an audited move
can be tombstoned from its new state (open ruling K1).

### 1.4.0 -- 2026-10-07
§5.2: the lifecycle table carries the cookbook §9.3 edges out of `accepted`
(contest, supersede, retract, decay), matching the §10 verb table. `accepted` → `tombstoned` stays
refused (S-3). `AuditGate.admit` and LocusKit's `DrawerStateValidator` read
this table, so both now admit those four moves from `accepted`.

### 1.3.1 -- 2026-08-26

Hedging-vocabulary sweep (Bob ruling 2026-08-25): normative prose now states facts as facts. No contract change.

### 1.3.0 -- 2026-07-16
Corrected §5.1: `Substrate` is a stateful struct with mutating verb methods,
not a static-function namespace; verb return types clarified (capture/propose
return Result<UUID,SubstrateError>, others Result<(),SubstrateError>, recall
is non-mutating). Corrected §5.3: `AuditGate.admit` returns
`Result<AuditEvent, GateViolation>`, not `Result<AuditEvent, AuditGateError>`.
Corrected §6 error model: `AuditGateError.*` cases replaced with the actual
`GateViolation.*` case names (`undeclaredField`, `illegalValue`,
`basisViolation`, `stateInconsistentWithVerb`); `RowStateError.forbiddenCombination`
corrected to `RowStateError.violatesInvariant`; `Substrate.Error` corrected to
`SubstrateError`.

### 1.2.0 -- 2026-06-28
Security fix: §5.4 leaf encoding upgraded to v2. vector_index type corrected
to u32 BE (was incorrectly specified as i32 BE). v2 per-vector layout binds
model_id and vector_index into the preimage before the float payload, closing
the vector substitution gap in keyed commitments. Cross-port
conformance pin added. New invariant: vector identity-bound. Added withdraw
verb matrix update to §2 invariants.

### 1.1.0 -- 2026-06-20
Added §5.4 MerkleHash pipeline (the node-integrity contract §16) and §5.5 KeyedCommitment API
(the node-integrity contract §17) behavioral contracts. Extended §2 scope and §7 conformance
requirements to cover MerkleHash, KeyedCommitment, and CommitmentAuditLog.

### 1.0.0 -- 2026-06-14
Established under VERSIONING.md: version number removed from the filename; front matter normalized; baselined at 1.0.0.

## 4.0.0 -- 2026-11-22

- 2026-11-21 — agent-a8497be3ef8b6a380 (no K or R id recorded): the SubstrateLib Rust crate and Swift package are split to one public item per file, with the same public names kept through the crate root and the module's re-exports. The moved declarations, the test counts (151 Rust and 154 Swift) and the public surface are unchanged; the comments and the package guides point at the new file paths.

## 5.0.0 -- 2026-11-28

- 2026-11-22 — zlnrrvrswluvwznpznzzyulwysukosno (SubstrateLib, R-295 set r295): the mutating verbs take the next audit stamp after their precondition checks and before any write; a clock with no successor stamp refuses the verb with a new `counterExhausted` error, and the substrate is left unchanged, in both ports; the interface names the new case and its text.
- zmulxururtvompzswzlnnkuvpyosoquu: SubstrateLib: R-295 SPEC text (verb stamp order, counterExhausted refusal leaves the Substrate unchanged, error text) and re-anchored cites

## 5.0.1 -- 2026-12-09

- nmnqlovxkzqxwxwolmmqvuomlouupztk: land nmnqlovxkzqxwxwolmmqvuomlouupztk (zone/orc)
- zosslmlysptqtzmzkosllvypmoqwqqxv: land zosslmlysptqtzmzkosllvypmoqwqqxv (zone/orc)
- uopnyqwmpnpokoqpqnzkzmsnonkpnxwx: land uopnyqwmpnpokoqpqnzkzmsnonkpnxwx (SubstrateLib)
