# MOOTINTENTKIT changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from MOOTINTENTKIT_INTERFACE.md on 2026-11-22

### 1.4.1 -- 2026-11-06
1.4.1: version kept in step with the kit's paired documents; no change to this document's contract.

### 1.4.0 -- 2026-10-21
The not-sent origin (entry 1.3.1 below) adds `IntentCallFailureOrigin.notSent`,
`IntentCallResult.notSent(_:)`, `isNotSent` and `IntentToolError.notSent`, so it is
a MINOR change, not a PATCH (VERSIONING.md § 3.3). The four MootIntentKit contract
documents now carry one version (R-2). The SPEC's changelog carries the same change
at 1.4.0. No surface changes.

### 1.3.1 -- 2026-10-19
A not-sent failure is its own origin (R-133). `IntentCallFailureOrigin` gains
`.notSent`, for a call that provably never left the app. `IntentCallResult.notSent(_:)`
and `isNotSent` are added, and `isTransportFailure` covers the not-sent origin, so the
readers that branch on it throw `transportFailed` for it. `IntentToolError` gains
`notSent(String)`, which `throwIfFailed()` throws for the origin. The SPEC's
changelog carries the same change at 1.3.2.

### 1.3.0 -- 2026-10-19
A transport failure is distinct from a refusal. `IntentCallFailureOrigin`
(`.substrate`, `.transport`) and `IntentCallResult.failureOrigin` say which side
of the seam produced an error result. `IntentCallResult.transportFailure(_:)`,
`isTransportFailure`, `isRefusal` and `throwIfFailed()` are added.
`IntentToolError` gains `transportFailed(String)`; `substrateRefused` is
unchanged. `MootToolCalling.recallDrawersThrowingTransport(query:publicOnly:limit:)`
is added, and `recallDrawers` keeps its signature and answers `[]` for both
kinds. The existing `IntentCallResult(text:structured:isError:)` initializer still
compiles. The version is shared with the SPEC (VERSIONING.md § 5.6).

### 1.2.1 -- 2026-10-18
`outstandingWork` counts only the `corpus_encode` lane (§ 3, Contract for
`drainSnapshots`). Every other lane contributes 0, including the derived-signal
lanes (`retrain_basis`, `wing_lexicon`, `room_topics`, `lattice_score`),
`dreaming`, and any lane name the kit does not know. A lane is still listed in
the feed whether or not it gates. The allow-list is private (`gatingDrainLanes`),
so no public signature changes. The version is shared with the SPEC
(VERSIONING.md § 5.6).
`moot_dream` queues no `corpus_encode` work; the `dreaming` lane it drains and
the one `subject_backfill` batch it may run do not gate. Its Progress
therefore counts only `corpus_encode` work already pending from other sources,
and with that lane idle the intent finishes when the call returns.

### 1.2.0 -- 2026-10-18
The empty-query row for `publicOnly == true` calls `moot_memory_list` with
`filter: "exportable"`, so it returns Public drawers of the default wing. The
`moot_memory_list` row of the tool table lists the `filter` key and states
that `exportable` admits Public drawers only. A list `limit` above 200 is
refused, and the call answers `[]`.

### 1.1.0 -- 2026-10-18
The package floor is macOS 27 and the manifest declares every module the core
imports (§ 1). `DrainSnapshot` drops `inFlight`; `parseDrainStatus` takes the
structured result and reads `data.drains[]` (§ 2, § 3). The router accepts
only the recall keys `query`, `wing` and `limit`, types and caps `limit`,
refuses `filter` from a URL, and renders only admissible rows (§ 3).
`ExportGate` (§ 2, § 3) is the one export-gate filter, and
`MootURLRouter.maximumLimit` (§ 2, § 3) is the `limit` ceiling. The kit
version is shared with the SPEC (VERSIONING.md §5.6).

### 1.0.2 -- 2026-10-14
The router's rejection reason carries the verb and the refusal only, as
§ 5 B-4 states; core comments describe only the core. No contract change.

### 1.0.1 -- 2026-10-14
Manifest, scope and wording clarified; no change to the MootIntentCore
contract. The kit version is shared.

### 1.0.0 -- 2026-10-14
Initial release.

## Earlier entries, moved from MOOTINTENTKIT_SPEC.md on 2026-11-22

### 1.4.1 -- 2026-11-06
1.4.1: version kept in step with the kit's paired documents; no change to this document's contract.

### 1.4.0 -- 2026-10-21
The not-sent origin (R-133, entry 1.3.2 below) adds public cases and a thrown error,
so it is a MINOR change, not a PATCH (VERSIONING.md § 3.3). The four MootIntentKit
contract documents (this SPEC and INTERFACE, and the private pair) now carry one
version (R-2). No requirement changes.

### 1.3.2 -- 2026-10-19
A call that provably never left the app has its own origin, `.notSent` (R-133),
apart from a transport failure, whose outcome may be unknown. The origin is
built by `IntentCallResult.notSent(_:)` and read by `isNotSent`.
`throwIfFailed()` throws the new `IntentToolError.notSent(String)` for it, and the
throwing helpers that call it (`CaptureSink.capture`, the `HeavyVerbCore`
verbs) pass it through. `isTransportFailure` covers the not-sent
origin, so the readers that branch on it stop, keep the widget's last
snapshot and throw `transportFailed`, exactly as for a transport failure. Retry
and replay policy is unchanged.

### 1.3.1 -- 2026-10-19
B-7 states what the widget does with a transport failure (R-132). The host
refresher reads through `recallDrawersThrowingTransport`. On a transport failure
it writes nothing, so the last snapshot and its `updatedAt` stay. On a refusal or
an empty answer it writes the empty projection (I-9). Wording only; no surface
changes.

### 1.3.0 -- 2026-10-19
A transport failure is now kept apart from a refusal. A call that gets no answer
(connection lost, timed out, or outcome unknown) is an error result whose
`failureOrigin` is `.transport`, built by `IntentCallResult.transportFailure(_:)`.
A refusal is `.substrate`, the default. The throwing helpers throw
`IntentToolError.transportFailed` ("The MOOT could not be reached: …") for a
transport failure and keep `substrateRefused` for a refusal (I-14, B-1, B-5, B-8,
§ 6). `recallDrawers` answers `[]` for both kinds. The new
`recallDrawersThrowingTransport` answers `[]` for a refusal and throws for a
transport failure. The router sends a transport failure to `x-error`, as it sends
a refusal; `.routed` is unchanged (B-4). The new names are
`IntentCallFailureOrigin` and `recallDrawersThrowingTransport`. The version is
shared with the INTERFACE (VERSIONING.md § 5.6).

### 1.2.1 -- 2026-10-18
The heavy-verb progress count gates on the `corpus_encode` lane alone (§ 5
B-8). `outstandingWork` is an allow-list: every other lane contributes zero, so
a derived-signal lane that a heavy verb does not queue cannot hold the Progress
feed open, and a lane name the kit does not know never gates. Every lane is
still listed in the feed. The allow-list is private, so the public interface is
unchanged. The version is shared with the INTERFACE (VERSIONING.md § 5.6).
I-13 is restated: reindex starts its encode sweep detached and rebuilds derived
signals inside the call before it returns. `moot_dream` queues no
`corpus_encode` work; the `dreaming` lane it drains and the one
`subject_backfill` batch it may run do not gate. Its Progress therefore
counts only `corpus_encode` work already pending from other sources, and with
that lane idle the intent finishes when the call returns.

### 1.2.0 -- 2026-10-18
A public-only recall with an empty query enumerates the default wing through
`moot_memory_list` with `filter: "exportable"` (§ 5 B-2) and yields Public
drawers of that wing. The export gate sets the filter and replaces any
caller-supplied `filter`. The list tool's `limit` maximum of 200 is stated in
B-2, and a refused call answers `[]`. I-9 and B-7 drop the precondition that
the query be non-empty.

### 1.1.0 -- 2026-10-18
The x-callback-url router admits only `query`, `wing` and `limit`. A
`filter` key, or any other undeclared key, now refuses the URL instead of
being forwarded or overwritten, and `limit` is typed and capped at 50 (§ 5
B-4, I-6). The rendered callback omits gated rows (I-4). The drain feed
reads `data.drains[]` and models no in-flight count (§ 5 B-8). A capture is
recorded as a marker before completion, so a re-drain does not re-file an
item whose completion failed; one case stays open (§ 4 I-10). The manifest
declares every module the core imports. The test-placement note in § 7 states
the published target's coverage gap as a present fact. The kit version is shared across the
MootIntentKit spec pairs (VERSIONING § 5.6).

### 1.0.2 -- 2026-10-14
The router's rejection reason carries the verb and the refusal only, as
§ 5 B-4 states; core comments describe only the core. No contract change.

### 1.0.1 -- 2026-10-14
Manifest, scope and wording clarified; no change to the MootIntentCore
contract. The kit version is shared.

### 1.0.0 -- 2026-10-14
Initial release.

## 2.0.0 -- 2026-11-22

- 2026-11-21 — agent-a13d4368e28821495 (no K or R id recorded): MootIntentKit splits four over-limit sources into one symbol per file: MootToolCalling, BatchCurationCore, CallerVerbIntents and DrawerEntity. The URL router, the share spool and the heavy verbs stay whole, with header lines saying why. No behaviour, name or public-surface change; the one test-file change is a comment. The AGENTS.md and README.md file citations follow the moves, including the closed D2 row.

## 3.0.0 -- 2026-11-28

- 2026-11-22 — rnzwslvpwkrrvsypqovppmrtzqwnuozw (MootIntentKit, grant-floor set member 2 of 2): the capture-drawer intent records a sensitivity on the drawer it files only when the user chose one. Lands only with MootFoundationModelsKit umymlzkt (set member 1).
- vmylluuuurpnwpmkuutoqrplvsqlxtvp: MootIntentKit SPEC: r295 lines. The enqueue bullet says a refused HLC stamp throws SpoolError.shareNotStamped(HLCError) and writes no job; the error table gains its row. Text only, matching the code already on develop.
- rpzwyntmvoykmxxysskwnszwxxywuntk: MootIntentKit: ShareInboxSpool stamps from one generator per spool, seeded under a directory flock from QueueKit's newestSubmittedAt before each stamp, so a share sorts after every share still pending across launches, processes and a clock step back; the drain's reclaim takes the same lock. SPEC B-6 and INTERFACE state the ordering and the two error paths.
- rvywrquvoosxlmsytmtutuplzkmwuzqx: MootIntentKit: the Community manifest declares MootIntentKitIntegrationTests (the spool's stamp-ordering tests cross to CE), and both manifests declare SubstrateTypes where MootIntentCore and the tests import it; both SPECs, both INTERFACEs and AGENTS.md name the targets each manifest declares.

## 3.1.0 -- 2026-12-14

- unvlnoxpztosuvstuvxvxooqtpkkxlvm: land unvlnoxpztosuvstuvxvxooqtpkkxlvm (MootIntentKit)
- xvnwlqqowummktyqpsvrspmluouvmusz: orc: specs after serve-through. ADR 0048: no package re-exports ServingLib's types; ARIA_MCP_INTERFACE 2.2, 2.3, 13.4, 14.1, 14.2.1, 14.5, 15.1, 15.2 and MOOTINTENTKIT_SPEC 3 name ServingLib as the home of the moved types. ADR 0049: ServingLib keeps the ProviderVersionVector type and the host owns its values (SERVINGLIB_SPEC 4 item 6, 5). ADR 0050: ServingLib's loopback_host_vectors.json is the source of the Host table (7). FACTEXTRACTIONKIT_SPEC: the finder package span_budget range is 1...2046, and the Rust v2 judge runs J-v24 fp16 on onnx with its export receipt.
