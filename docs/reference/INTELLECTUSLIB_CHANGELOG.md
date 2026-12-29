# INTELLECTUSLIB changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from INTELLECTUSLIB_SPEC.md on 2026-11-13

### 1.3.0 -- 2026-11-08
§ 7 and § 11 drop `closure_not_evaluated_when_disabled` (an exact duplicate of
the fresh-holder test) and `noop_sink_is_callable` (no assertion), in both
ports. No invariant is removed: I-2 and I-6 remain covered by the fresh-holder
test in both ports, and § 5 stands as text. § 7 and
§ 11 name the Rust-only direct `report_sample` and compile-time `Send + Sync`
tests and all 13 paired `StatSample` equality tests. The window-via-gate test
drives the global gate in both ports.

### 1.2.5 -- 2026-10-24
§ 9.2: the Rust `Think` emitter is `EstateDreamingSink::propose` (neuron-kit),
not `AutonomicGovernor::tick`, and it emits once per stored proposal for the
ALPHA `pump`, `pump_on_event` and THETA callers, as Swift does (NeuronKit 2.4.0,
K-524 closed). The `Known divergence (BUG K-524)` note is removed. No
requirement is added or removed.

### 1.2.4 -- 2026-10-24
§ 9.2: the `Known divergence (BUG S-20)` note is removed, because it is closed.
Rust `Estate::capture_batch` now emits one `Capture` per inserted drawer, as
Swift `captureBatch` does (LocusKit 6.1.1), and the Rust emitter list names it.
Only `Known divergence (BUG K-524)` remains in § 9.2. No requirement is added
or removed.

### 1.2.3 -- 2026-10-24
§ 9.2: the two Rust-Swift event-emission divergences carry their labels (R-159
item 10): `Think` emission is `Known divergence (BUG K-524)` and the missing
`capture_batch` `Capture` event is `Known divergence (BUG S-20)`. No requirement
is added or removed.

### 1.2.2 -- 2026-10-24
§ 2 and § 9.2: the topology-worker text is corrected to S-21. The
`AutonomicGovernor` topology-snapshot duty is a scheduled full recompute from
caller-supplied reads and reads no event stream. `structurePending` is true
until the first snapshot exists and false after it. The old text said the duty
consumed the observed stream alongside its recompute, and it said the reverse
of `structurePending`. § 9.2 now also names the `event` emitters per port,
the readers, and the Rust-Swift divergence in `Think` emission.
No requirement is added or removed. § 11: row 25 `event_kind_equality` is
paired with Swift `eventKindEquality`, so the Swift suite gains one test
(Swift conformance 25, was 24; Swift total 38, was 37). Rust is unchanged.

### 1.2.1 -- 2026-10-24
Test-name and count sync to the code; no requirement is added or removed. § 4.3:
both conformance suites pin the `EventKind` count at two. § 7: the Rust test
that named the default installed sink is renamed `fresh_holder_is_disabled_and_skips_evaluation`
(Swift `freshHolderIsDisabledAndSkipsEvaluation`), and its description states the
I-6 default: a fresh holder is disabled and the report skips evaluation. § 7 gains
`event_kind_case_count` beside `event_kind_equality`. § 11: row 9 takes the new
names; row 16 is re-paired to `event_kind_case_count` / `eventKindCaseCount`; new
row 25 `event_kind_equality` is Rust-only. The gap paragraph now states that both
ports pin the count and that Swift has no `EventKind` equality test. The 1.1.0
entry's "24" is history and is unchanged.

### 1.2.0 -- 2026-10-18
Shared kit version with INTELLECTUSLIB_INTERFACE, bumped with the MINOR equality
change there (VERSIONING.md § 5 rule 6). § 7 and § 11: the Rust test
`report_macro_does_not_evaluate_closure_when_disabled` is renamed
`report_macro_does_not_evaluate_expression_when_disabled`, because the payload it
checks is an argument expression, not a closure. The Swift counterpart
`publicAPIDoesNotEvaluateClosureWhenDisabled` is unchanged. § 9: "crossed the
gate" is replaced with "the samples the sink received, whatever the gate said",
matching the ungated direct `receive` in § 5, point 5. No requirement is added
or removed in this document.

### 1.1.0 -- 2026-10-14
Synced to the code. § 1: dependents list corrected (SubstrateTypes does not
depend on IntellectusLib; the real dependents are named). I-7: the sink method
is `receive` only. I-3: the 10 000-reports-under-10 ms off-path gate both
suites enforce is documented alongside the ~1 ns figures.
§ 5: new point 5, the enabled gate lives in the facade, not the sink.
§ 7 and § 10: the listed names are identified as Rust test function names.
New § 11: Rust-to-Swift test name map for all 24 tests, with a note that the
Swift `@Suite` labels are local numbering.
Post-flight corrections, same release: § 1 names the Swift-only app dependents
moot-mgr and moot-bridge. I-1: Swift depends on Foundation and Synchronization
(system modules) only. I-3: the per-call off-path figures are labelled estimates,
not measurements; only the 10 000-report gate is timed. § 11: the
`Process-global Intellectus` parent suite is named.

### 1.0.0 -- 2026-06-14
Established under VERSIONING.md: version number removed from the filename; front matter normalized; baselined at 1.0.0.

## 1.3.1 -- 2026-11-13

- 2026-11-13 — intellectus-spec-alpha-think (R-284): the IntellectusLib SPEC § 9.2 says think events come only from THETA proposals (NeuronKit's EstateDreamingSink.propose, in both ports), and that REM-ALPHA writes dreamed tunnels through the dream sink and emits no event; the SPEC and its public twin only, no version change.
