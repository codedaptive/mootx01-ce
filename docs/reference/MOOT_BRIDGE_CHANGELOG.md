# MOOT_BRIDGE changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from MOOT_BRIDGE_INTERFACE.md on 2026-11-11

### 0.5.1 -- 2026-11-09
The routing row for a tool named in `verbMap.write` (§ 4) says both ports relay
an in-bound primary reply before attempting the mirror, and a primary transport
failure skips it. The `-32700` parse-error row (§ 4) covers a within-cap client
line that is not UTF-8. § 7 drops the reply-order and non-UTF-8-line divergence
rows, and its anchors are updated. SPEC shares version 0.5.1.

### 0.5.0 -- 2026-11-08
Both ports attempt to kill and wait for children on teardown. Updated the test entry points
and the closed-stream anchor; SPEC shares version 0.5.0.

### 0.4.1 -- 2026-10-25
Lockstep with SPEC 0.4.1, which drops the retired ruling identifier from its
write-confirmation lead-in (B-6). No INTERFACE surface, schema, reply, error
text, test entry point or divergence changed. Earlier changelog entries keep
their original wording and identifiers as history.

### 0.4.0 -- 2026-10-24
S-29: § 4 names the 4 MiB client-frame and 16 MiB backend-reply constants in
both ports, defines raw-byte counting (CR included, LF excluded, the same EOF
tail bound, exactly-cap line content allowed), and gives bounded-discard
behaviour and exact errors for client, primary, mirror and initialize paths.
An over-cap primary reply to a write is not mirrored. § 8 records Swift's
`RawMCPBackend.ReplyTooLarge` and Rust's `BackendError::{ReplyTooLarge, Message}`;
§ 5 lists the twin cap suites and § 9 the constants. Re-anchored § 7's Swift
sends, run loop and mirror catch, and the Rust line-ending trim; § 5's
closed-stdin test remains at `BridgeUnitTests.swift:274-296`. Other transport
errors and write ordering retain their documented divergences. The EOF-tail
row makes the existing backend framing difference explicit. SPEC shares 0.4.0.

### 0.3.3 -- 2026-10-24
The file list no longer names `Tests/Fixtures/acceptance-config.json`. The
fixture is removed: no test in either port loaded it, since both write their
acceptance configuration inline. No behaviour or contract changed.

### 0.3.2 -- 2026-10-21
§ 4 gains a "Handshake failure details" part. It gives the full text of the three
reply-check failures after the unchanged prefix: `reply is not a JSON object`,
`error reply: <error value>` and `reply has no result member`. It states the check
order and the lexical rule for the error value. The rule removes only RFC 8259
whitespace outside strings and keeps member order, nested duplicates, number
lexemes, escapes and string whitespace; it is compaction, not canonicalization.
For identical accepted reply bytes, both ports produce the same detail.
The § 7 exit cite names the top-level `catch` in place of a line range. Earlier changelog entries keep their original wording
and line references as history.

### 0.3.1 -- 2026-10-20
Documentation only; no behaviour changes. Reviewer rework items 7-8: every
file:line cite in this document was recomputed against the code as committed for this change.
§ 1 now describes `StrictJSONScan` as a check-then-decode step.
§ 7 names the real throwing primary sends and the error exit
(`main.swift:332-338`) in place of the earlier send list. The `JSONValue.swift`
number-case cite and the test-suite cites in § 5 are corrected. Earlier changelog
entries keep their original wording and line references as history.

### 0.3.0 -- 2026-10-19
§ 3: the `resultFormat` row and forms text state that the secondary's write reply is
read by `kind`, and by `idKey` when set, for B-6 write confirmation (R-142).
`contentKey` is not read, because query replies are relayed unparsed. The row no
longer reports the field as unimplemented; SPEC § 9.2 BUG-1 is closed and removed.
§ 5 lists the write-confirmation suites, and § 9 lists the write-confirmation entry
points.

### 0.2.0 -- 2026-10-19
§ 1: the layout names the `--report-interval` parser, the `BackendCommand`
parser and the strict pre-scan. § 2: `--report-interval` accepts only finite,
positive values whose nanosecond value is below 2^64 and whose truncation to whole
nanoseconds is at least 1, and states the rule: `1e-10` is refused and `1e-9` is
accepted as 1 ns. § 3:
`command` is parsed by shell-style quoting with a validated program name, in
place of splitting on whitespace; the leading `KEY=value` prefix is kept. § 4:
the startup handshake's failure criteria and error text, the notification
diagnostics line, and the write-row order per port. § 6: the shutdown drain and
the monitoring flag. § 7: the frame-grammar row, the command-splitting row and the
pinned-divergence row are removed, because both ports now refuse the same frames
and split `command` the same way; the env-prefix and program-not-found rows are
restated. § 8 and § 9: the parse and handshake texts, the new entry points, and
the private Rust functions named without line numbers.

This is a MAJOR change under VERSIONING § 3.3: the command rule and the frame rule
redefine behaviour 0.1.3 stated, and the startup rule makes a failed handshake
fail the start where 0.1.3 let it succeed. It is recorded as 0.2.0, not 1.0.0,
because VERSIONING § 1.5 says the first public release is 1.0.0.

### 0.1.3 -- 2026-10-14
§ 7: the trailing-comma client-frame row adds the notification case: Swift
forwards it to both backends without reading, and a backend that answers it
with its own error shifts every later reply on that pipe by one (SPEC BUG-4).

### 0.1.2 -- 2026-10-14
§ 7: the trailing-comma client-frame row states that Swift forwards the frame
to the primary and can hang the session against a strict backend that sends
no reply (SPEC BUG-4). The pinned tests are described as what they are:
classifier unit tests on a trailing-comma notification, in a row of their own.

### 0.1.1 -- 2026-10-14
Corrections after review against both binaries. § 7 gains rows for a client
frame strict JSON rejects (served by Swift, `-32700` from Rust), numeric client
ids in replies the bridge builds (SPEC BUG-3), a blank `\r\n` client line,
trailing `\r`/`\n` on backend replies, and a write to a closed client stdout.
§ 5 names the right Swift file for the closed-stdin test
(`BridgeUnitTests.swift`). § 9 notes the two private Rust startup functions.
§ 2 states the usable `--report-interval` range.

### 0.1.0 -- 2026-10-14
Initial interface, written from the code of both ports: package layout and
`make` targets, command line, config schema with defaults, wire table,
bridge-owned tool schemas and replies, test entry points, Swift stats-store
metrics, the Swift/Rust divergence table, errors, and in-code entry points.

*End of moot-bridge Interface.*

## Earlier entries, moved from MOOT_BRIDGE_SPEC.md on 2026-11-11

### 0.5.1 -- 2026-11-09
Rust relays a mirrored write's primary reply to the client before sending the
mirror, as Swift does (§ 5 B-4), so BUG-2 is closed and gone from § 9.2 and
from the port-specific cases in the opening. Both ports refuse a within-cap
client line that is not UTF-8 with `-32700` and a null id, and continue with
the next line. I-7 and B-4 cite symbols instead of line numbers. INTERFACE
shares version 0.5.1.

### 0.5.0 -- 2026-11-08
Documented kill-and-wait shutdown in both ports and updated the test
suite and runtime peer descriptions. INTERFACE shares version 0.5.0.

### 0.4.1 -- 2026-10-25
Cosmetic. The write-confirmation rule of § 5 (B-6) drops its retired ruling
identifier from its lead-in. No check, reply shape or wording of the rule
changed. SPEC and INTERFACE move together to 0.4.1 (VERSIONING.md § 5).
Earlier changelog entries keep their original wording and identifiers as history.

### 0.4.0 -- 2026-10-24
S-29 closes Q-2: client frames are limited to 4 MiB and backend replies to
16 MiB, counted as raw bytes before LF with CR included and exactly-cap line
content allowed. I-2, I-3, B-1, B-6 and B-11 state bounded discard and the
per-path outcomes; B-13 and C-6 record the new requirements, and § 6 lists the
cap failures separately from other transport errors. An over-cap primary write
reply is not mirrored. Updated shifted Swift code anchors. The INTERFACE shares
version 0.4.0; the documented transport-error, write-order, numeric-id and
line-ending differences remain.

### 0.3.3 -- 2026-10-24
Version bump only, to match the INTERFACE, which moved to 0.3.3 when its file
list stopped naming the removed acceptance-config fixture (VERSIONING.md § 5:
a kit's SPEC and INTERFACE share one version). No rule or behaviour changed.

### 0.3.2 -- 2026-10-21
No rule changes: B-11 keeps its conditions and the prefix `backend <name> initialize
failed`. INTERFACE § 4 now documents the full detail text of the three handshake
failures after that prefix, and the deterministic lexical rendering of an `error`
value (K-226). A `result` member, including a `null` one, is accepted unless an
`error` member is also present, as before. The § 9.2 BUG-2 cite to the Rust reply write names `run_bridge` in place of a line range. Earlier changelog entries keep their
original wording and line references as history.

### 0.3.1 -- 2026-10-20
Documentation only; no behaviour changes. Reviewer rework items 7-8: every
file:line cite in this document was recomputed against the code as committed
for this change, and the cites in §§ 4, 5 and 9.2 now name the current sites.
The § 5 B-1 pre-scan sentence is restated to match the code: Swift's
`StrictJSONScan` checks and then decodes a client frame, and it keeps the last
value for a repeated key. BUG-2 still holds: the Rust port mirrors before it
returns the primary's reply. BUG-2's evidence now cites the § 5 rule and the
README's divergence note, which names the Rust order as a divergence. Earlier
changelog entries keep their original
wording and line references as history.

### 0.3.0 -- 2026-10-19
B-6 gains a write confirmation step (R-142). After the five existing checks, a
mirrored write counts as stored only when the secondary's own `resultFormat`
confirms its reply: `mootText` by the `filed memory <UUID>` prefix of the first text
item, `jsonObjects` by a parsed JSON object and, when `idKey` is set, a non-empty
string under that key. A reply that fails this is a mirror failure: it adds one to
`secondaryFailureCount`, records no mirror latency, and leaves the client's reply
unaffected. Nothing is retried, and `bridge_status` is unchanged. Q-6 and BUG-1 are
closed and removed from § 9, because the secondary's write reply now reads
`resultFormat`. B-4 and § 8 state that a query reply is relayed unparsed, so
`contentKey` and the hit-list shape are not read. Nothing is removed from the config
schema.

### 0.2.0 -- 2026-10-19
B-1 and C-2 now require both ports to agree on client frames. Swift pre-scans
each frame with a strict RFC 8259 grammar before decoding, so both ports refuse
every frame that `serde_json` refuses, with `-32700`. B-1 lists those forms, and
the pinned trailing-comma divergence between the ports is gone. BUG-4 is closed
and removed from § 9.2; C-1 no longer carries its exception. The I-2 boundary
paragraph in B-1 is restated for backends whose parser is stricter than RFC 8259.

B-2 names the diagnostics line written when a notification send fails. B-11 makes
the startup handshake a checked step: a failed handshake stops any started
backend and exits 1. B-12 turns the Swift monitoring flag on for the run and off
at its end, and bounds the sink drain at 5 seconds. § 6 gains rows for the
startup handshake and notification failures. § 8 excludes shell processing of
the backend command. Q-5 is closed and removed from § 9.1: `--report-interval`
refuses a value that truncates to zero nanoseconds, so its lower bound is 1 ns.
INTERFACE § 2 states the accepted range.

This is a MAJOR change under VERSIONING § 3.3: B-1, B-11, B-12 and C-2 redefine
requirements that 0.1.3 stated. It is recorded as 0.2.0, not 1.0.0, because
VERSIONING § 1.5 says the first public release is 1.0.0.

### 0.1.3 -- 2026-10-14
BUG-4 states the cases separately: a request against a backend that sends no
reply hangs; a request against a backend that replies with its own error is
answered with that error and nothing shifts; a notification against a backend
that replies with its own error shifts every later reply on that pipe, primary
or secondary, by one. B-1 names both consequences.

### 0.1.2 -- 2026-10-14
B-1 no longer claims that each port's parser is the one its backends use;
backends are arbitrary stdio servers. B-1 states that the I-2 boundary is only
as strict as the bridge's own parser. New BUG-4: Swift forwards a frame its
lenient parser accepts and a strict backend refuses, and the session hangs when
the backend sends no reply. I-2, C-1 and C-2 qualified to match.

### 0.1.1 -- 2026-10-14
Corrections after review against both binaries. B-1 and C-2 now state that the
JSON parsers differ (a trailing comma in a client frame is served by Swift and
refused by Rust) and how each port treats a blank `\r\n` line. I-4 states
that Rust strips trailing `\r`/`\n` from backend replies and that Swift
changes numeric client ids in replies it builds (new BUG-3); B-7 qualified to
match. B-11 corrected: Swift opens the stats store and starts the flush task
before the ready line, and a stats-store open failure is fatal (added to § 6).
§ 6 states that Swift ends on a write to a closed client stdout. Q-5 gives the
full `--report-interval` range. § 1 states the edition rule inline instead of
citing a private record.

### 0.1.0 -- 2026-10-14
Initial specification, written from the code of both ports: frame
classification, notification fan-out, the `tools/list` splice, write
classification and mirror translation, mirror failure accounting, the two
bridge-owned tools, the derived subject, statistics, startup and shutdown,
error model, open questions, and the BUG list.

*End of moot-bridge Specification.*

## 0.5.2 -- 2026-11-11

- 2026-11-11 — agent-a9d61aea98cc822e3 (R-338, R-351): moot-bridge AGENTS.md records the live-backend session as a step-4 entry (R-338 item 2); the SPEC and INTERFACE 0.5.1 changelog bodies say what 0.5.1 changed (reply before mirror, non-UTF-8 refusal with -32700, citation changes). Docs only; public twins regenerated; each changed governed document has its own Doc-Level line.

## 0.6.0 -- 2026-11-12

- 2026-11-12 — agent-a8500f1d34def5ff5 (request bridge-validation-group-gate; no K or R id cited): moot-bridge declares its Swift validation target only when GROUP=validation, so a unit run never compiles it. The validation run form is in apps/moot-bridge/AGENTS.md and MOOT_BRIDGE_INTERFACE § 5.

## 0.6.1 -- 2026-11-28

- ptoolqxtopykwmstyymuouxpqwzspvon: moot-bridge: bridge_status wording matches B-8; no expect() in frame classification or initialize-error scan

## 0.6.2 -- 2026-12-15

- kupxxvnypqstppmztsowkvlmyovkonzw: orc: spec text for sets walk-norung and onnx-provider-lists follow-ups (ADR 0092-0097), install.sh records and removes what it places in a custom layout, the estate tree home rule, and jin.toml MOOT_NUEXTRACT_ONNX_TINY

## 0.6.3 -- 2026-12-16

- yszyywnsvtqtsqtmzvssypwkmkxqytsl: moot-bridge: the Swift client reader follows the CR rule (SPEC B-1, ADR 0092). It strips every trailing CR before the empty check and before forwarding, in the LF path and the EOF tail, and skips a line that is then empty. Twin rows in both ports. The SPEC, INTERFACE and AGENTS.md now state one client rule for both ports. Doc-Level: patch FIX-FORWARD: apps/moot-bridge/Tests/moot-bridgeTests/BridgeFrameRejectionTests.swift:376 sev 3 (moot-bridge) convention: new CR rows (and rig accessor at :539) added to a 729-line test file; move them to their own file (e.g. BridgeFrameCRTests.swift) with StubRig in shared setup. FIX-FORWARD: apps/moot-bridge/rust/tests/frame_rejection.rs:980 sev 3 (moot-bridge) convention: new CR rows, raw_log and drive_with_tail (:1217) added to a 1296-line file; move them to rust/tests/frame_cr.rs (declared in tests/main.rs) with StubRig in a shared module. FIX-FORWARD: apps/moot-bridge/rust/tests/frame_rejection.rs:980 sev 3 (moot-bridge) test: Rust has no twin of the Swift tail row's inner-CR case (a\rb\r\r -> a\rb), and neither port has a no-CR tail row.

## 0.6.4 -- 2026-12-16

- orzpwrzqkzsovqxmpvovtkqpmvlnqnts: moot-bridge tests: the client-CR rows move to their own files in both ports (BridgeFrameCRTests.swift, rust/tests/frame_cr.rs), and the stub rig is shared once per port (StubRig.swift; stub_rig.rs and stub_program.rs). New rows: Rust inner-CR unterminated tail, and a no-CR unterminated tail in both ports. Test maps in AGENTS.md and MOOT_BRIDGE_INTERFACE updated. FIX-FORWARD: apps/moot-bridge/rust/tests/scratch.rs:2 sev 3 (moot-bridge) comment: header lists ScratchDir users and omits stub_rig.rs (ScratchDir::new at stub_rig.rs:30). FIX-FORWARD: apps/moot-bridge/rust/tests/frame_cr.rs:75 sev 3 (moot-bridge) convention: raw_log helper in a test file; move to stub_rig.rs as a pub(crate) fn or a StubRig method. FIX-FORWARD: apps/moot-bridge/rust/tests/frame_cr.rs:31 sev 3 (moot-bridge) test: unterminated_final_line_is_stripped_of_cr runs 4 tail cases in sequence; make it a labelled table so each case reports on its own. FIX-FORWARD: apps/moot-bridge/rust/tests/frame_cap.rs:70 sev 3 (moot-bridge) architecture: own STUB_PROGRAM, backend_entry (:152), handshake_line (:162) copies; use stub_rig.rs/stub_program.rs. FIX-FORWARD: apps/moot-bridge/rust/tests/mirror_confirmation.rs:58 sev 3 (moot-bridge) architecture: own LOG_ENV_VAR copy of the shared rig constant (Swift twin BridgeMirrorConfirmationTests.swift:42 logEnvVar). FIX-FORWARD: apps/moot-bridge/Tests/moot-bridgeTests/BridgeFrameCRTests.swift:8 sev 3 (moot-bridge) test: rig rows spawn awk backends but run in unit; move to integration. FIX-FORWARD: apps/moot-bridge/rust/tests/frame_cr.rs:6 sev 3 (moot-bridge) test: rig rows spawn awk backends but run in unit; move to integration (same for the frame_rejection rig rows).
