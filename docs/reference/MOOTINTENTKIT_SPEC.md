---
title: MootIntentKit Specification
version: 3.1.0
status: active
date: 2026-12-14
description: "Behavioral specification for MootIntentKit: the MootIntentCore caller surface over the ARIA tool seam, its invariants and its conformance requirements."
spec_type: kit
authors: MOOTx01 maintainers
relates_to:
  - docs/reference/MOOTINTENTKIT_INTERFACE.md
  - docs/reference/ARIA_MCP_SPEC.md
  - docs/reference/QUEUEKIT_SPEC.md
  - docs/reference/LOCUSKIT_SPEC.md
  - docs/concepts/ARIA_LEXICON.md
purpose: |
  MootIntentKit is the Apple-native caller surface of MOOTx01, the sibling
  of the MCP server for the Share Sheet, the recall widget, x-callback-url
  and any other in-process caller the host app links. It holds no estate
  and implements no substrate behaviour. Every estate effect is one named
  moot_* tool call through the MootToolCalling seam, answered by the ARIA
  tool surface in AriaMcpKit. The package ships one library,
  MootIntentCore. The companion INTERFACE document carries the signatures.
---

# MootIntentKit Specification

## § 1: What this package is

MootIntentKit is the Apple-system surface of MOOTx01. It gives Apple-side
callers, the Share Sheet, a home-screen widget, x-callback-url and the host
app's own callers, a way to reach the ARIA caller verbs without opening an
estate themselves.

The package is a pure adapter. It owns no storage, no schema and no
substrate algorithm. Its single dependency on the substrate is the
`MootToolCalling` protocol: an actor that answers
`callTool(_ name:arguments:)` with an `IntentCallResult`. The host app
supplies the conforming actor (it owns the estate and the ARIA dispatcher);
this package decides which tool to call, with which arguments, and how to
read the answer.

The package ships one library product:

| Library | Source path |
|---|---|
| `MootIntentCore` | `packages/apple/MootIntentKit/Sources/MootIntentCore` |

`MootIntentCore` carries the seam, structured recall, the runtime bridge,
the read-only x-callback-url router, the capture sink and its subject
fallback, the Share Sheet spool, the widget projection store and the
heavy-verb call and progress helpers. The host app links it.

## § 2: Scope

This specification defines:

- The `MootToolCalling` seam and the `IntentCallResult` shape every tool
  call returns, including the `failureOrigin` that tells a refusal, a transport
  failure and a not-sent failure apart.
- The structured-recall contract: how recall rows become `RecalledDrawer`
  values, and why display text is never a data source.
- The process-wide runtime bridge: the fallback caller for callers that are
  not handed a `MootToolCalling` when they are constructed, and its
  fail-closed rule.
- The x-callback-url router: grammar, read-only verb allowlist, forced
  export gate and callback-scheme allowlist.
- The capture path: `CaptureSink`, the subject resolution rule in
  `CaptureSubject`, and the Share Sheet spool over QueueKit.
- The recall widget projection file.
- The heavy-verb helpers and the drain-status progress feed.

This specification does NOT define:

- API signatures: those live in `MOOTINTENTKIT_INTERFACE.md`.
- Tool semantics, argument validation, privacy gates or result envelopes:
  those are the ARIA tool surface's (`ARIA_MCP_SPEC.md`). This package only
  composes calls to it.
- Queue durability, claim ordering or maildir layout: QueueKit's
  (`QUEUEKIT_SPEC.md`).
- The concrete `MootToolCalling` conformance, estate opening, app-group
  entitlements, URL-scheme registration and widget rendering: the host
  app's.

## § 3: Position in the kit family

```
                         host app (owns the estate, conforms MootToolCalling)
                                         │
              ┌──────────────────────────┴───────────────────────────┐
     host callers, x-callback-url                          Share Extension, widget
              │                                                      │
              └──────────────────────► MootIntentCore ◄───────────────┘
                                          │
     ┌────────────┬───────────────┬───────┴──────────┬─────────────────────────┬──────────────────┐
 ServingLib   AriaMcpKit       LocusKit           QueueKit             MootProductIdentity  SubstrateTypes
 (JSONValue)  (AriaMCP:        (defaultWingName)  (FilesystemBackend)  (Apple.appGroup)     (HLCGenerator)
              ResultComposer)
```

**Depends on:**

- **ServingLib**: `JSONValue` for tool arguments and results. AriaMcpKit does
  not re-export it, so the core imports ServingLib itself (SERVINGLIB_SPEC § 3).
- **AriaMcpKit** (`AriaMCP` product): `ResultComposer.noSubjectMarker` for
  gated-row detection.
- **LocusKit**: the `defaultWingName` constant (`"Agentic Memory"`), used
  when an empty-query recall enumerates the default wing. No LocusKit type
  or store is used.
- **QueueKit**: `FilesystemBackend`, `Job`, `StreamID` and `QueueClaim`
  behind the Share Sheet spool.
- **MootProductIdentity**: `MootProductIdentity.Apple.appGroup`, the app
  group shared by the app, the Share Extension and the widget.
- **SubstrateTypes**: `HLCGenerator` and `EpochMillis`, imported by the
  spool and declared directly in the manifest.

This list is what the core sources import. The manifest declares all
of it (below).

It does **not** import GeniusLocusKit, PersistenceKit or any storage
backend.

**Consumed by:** the host app (its gateway conforms `MootToolCalling`,
registers the runtime bridge, drains the spool and refreshes the widget
projection), the app's Share Extension (spool enqueue) and the app's recall
widget (projection read).

**Manifest and platform floor.** The package manifest
(`packages/apple/MootIntentKit/Package.swift`, swift-tools-version 6.2)
declares macOS 27 and no iOS platform, one library product,
`MootIntentCore`, and two test targets: `MootIntentCoreTests` (unit) and
`MootIntentKitIntegrationTests` (integration: the spool's stamp ordering).
`MootIntentCore` declares `MootProductIdentity`, `AriaMCP` (AriaMcpKit),
`ServingLib`, `LocusKit`, `QueueKit` and `SubstrateTypes`: every module its
sources import. `MootIntentCoreTests` declares `MootIntentCore`, `AriaMCP` and
`ServingLib`.
The 27 floor is the floor of those products.

Apple-only, above the parity line.

## § 4: Invariants

**I-1 (one seam):** every estate effect is a named `moot_*` tool call
through `MootToolCalling.callTool(_:arguments:)`. No source in the package
imports GeniusLocusKit or PersistenceKit, and none reaches a substrate type
directly.

**I-2 (core framework floor):** `MootIntentCore` imports `Foundation` and
the in-repo modules named in § 3, and no other framework. Its only
localized type is Foundation's `LocalizedStringResource`, used by
`IntentToolError`.

**I-3 (entity data never comes from display text):** `RecalledDrawer`
values and the router's rendered callback text read only the
result's `structured` block (the ARIA v2 envelope's `data.results` or
`data.memories` rows). The text block interpolates drawer content
verbatim, so parsing it would let stored content mint an entity with an
attacker-chosen id. JSON field boundaries keep content in its slot.

**I-4 (gated rows are dropped):** a row whose `subject` equals the server's
absence marker (`ResultComposer.noSubjectMarker`), or that carries neither
`subject` nor `content`, or that lacks a string `memory_id`, never becomes
a `RecalledDrawer`. The router's rendered callback text (B-4 step 5) applies
the same rule, so a gated row's `memory_id` and absence marker never reach
the callback.

**I-5 (x-callback-url is read-only):** the router admits exactly one verb,
`recall`. Every other verb is rejected with `.notHandled` before the seam is
called. A URL carries no trustworthy caller identity, so no verb that causes
a persistent estate mutation may be admitted without a per-invocation user
confirmation that names the operation; no such confirmation exists on this
path, and no caller-identity check may stand in for one.

**I-6 (URL recall is export-gated):** recall over x-callback-url always
sends `filter: "exportable"`, set by `ExportGate` after the caller's
arguments are mapped. A caller-supplied `filter` refuses the URL; it is
never overwritten (B-4 step 3).

**I-7 (no open redirect):** the router builds a return URL only when the
`x-success` or `x-error` URL's scheme is in the host-supplied
`permittedCallbackSchemes`. The default empty set never builds one.

**I-8 (fail closed):** `IntentRuntimeBridge.bridge()` throws
`IntentRuntimeError.noBridgeRegistered` when the host registered neither a
caller nor a provider. No in-memory fallback is created.
`ShareInboxSpool.groupSpool()` and `WidgetSnapshotStore.groupStore()` throw
`SpoolError.groupContainerUnavailable` when the app group is missing.

**I-9 (extensions never open the estate):** the Share Extension only
enqueues into the spool; the host drains. The widget only reads the
projection file, which the host writes from an export-gated recall. A
public-only recall with an empty query enumerates the default wing through
`moot_memory_list` with `filter: "exportable"` (B-2), so the rows it yields
are Public drawers of that wing. The list tool refuses a `limit` above 200,
and a refused, transport-failed or not-sent call answers `[]` (B-2).

**I-10 (spool lifecycle):** a drain claims, captures, records a capture
marker (B-6), then completes the job `.done`. A payload that does not decode
is completed `.blocked` and never retried. A capture that fails stays in
flight, un-replied, and the next drain reclaims and retries it. A job whose
marker exists is completed without a second capture. `SharedItem.subject`
stays optional so items spooled before the field existed still decode.
Open defect (narrowed): when the marker cannot be written and completing the
job `.done` then throws, the drain counts the item as remaining, and the next
drain reclaims and captures it again, a possible duplicate drawer. A crash
between the capture and the marker write has the same effect.

**I-11 (every capture carries a subject):** a supplied subject is used after
whitespace normalization; a supplied subject that normalizes to empty is
treated as absent; otherwise a subject is derived from the body by
`CaptureSubject.derive(fromBody:)`. Only an empty body yields an empty
subject, which the tool then refuses.

**I-12 (dates are ISO 8601 text):** `event_time` is sent as ISO 8601 text and
the widget projection encodes `updatedAt` as ISO 8601.

**I-13 (heavy-verb cancellation abandons the wait, never the work):** the
import and dream tools block inside one call whose guards are internal to
the tool, so a caller that stops waiting cannot leave a partial-guard state.
Reindex starts its encode sweep detached and rebuilds derived signals inside
the call before it returns; a caller that stops waiting does not cancel the
detached sweep.

**I-14 (failure is surfaced, and its origin is kept):** an error result is
a refusal, a transport failure, or a not-sent failure, and the three are never
merged. A refusal (`failureOrigin` `.substrate`, the default) means the substrate
or the ARIA surface answered and refused. A transport failure (`failureOrigin`
`.transport`) means no answer arrived: the connection was lost, the call timed
out, or the outcome is unknown. A not-sent failure (`failureOrigin` `.notSent`)
means the call provably never left the app, so the substrate never saw it and
the outcome is known: nothing happened. Every helper that throws through
`IntentCallResult.throwIfFailed()` (`CaptureSink.capture` and the `HeavyVerbCore`
verbs) throws
`IntentToolError.substrateRefused(text)` for a refusal,
`IntentToolError.transportFailed(text)` for a transport failure and
`IntentToolError.notSent(text)` for a not-sent failure. The sites that branch on
`isTransportFailure` (`recallDrawersThrowingTransport` and the callers built on
it) treat a not-sent failure as a transport failure: they
stop, or they throw `transportFailed`, exactly as for a transport failure. The
non-throwing readers (`recallDrawers`, `drainSnapshots`) answer empty for all
three kinds.

## § 5: Behavioral contracts

### B-1: Tool seam

A `MootToolCalling` conformance is an actor. It receives a tool name and a
`[String: JSONValue]` argument map and returns an `IntentCallResult` whose
`text` is the concatenation of the response's text blocks, whose
`structured` is the response's `structuredContent` when present, and whose
`isError` reports an error result. `failureOrigin` says which side of the seam
produced it: `.substrate`, the default, for a refusal by the substrate or the
ARIA surface; `.transport` for a transport failure (no answer arrived:
connection lost, timed out, or outcome unknown), built with
`IntentCallResult.transportFailure(_:)`; or `.notSent` for a call that provably
never left the app, built with `IntentCallResult.notSent(_:)`. `failureOrigin`
is read only when `isError` is true. The seam does not throw for any kind; the
throwing helpers turn a transport failure into `IntentToolError.transportFailed`
and a not-sent failure into `IntentToolError.notSent` (I-14).

### B-2: Structured recall

`recallDrawers(query:publicOnly:limit:)` (default `publicOnly: false`,
`limit: 20`):

1. A query that is empty after trimming whitespace is an enumeration of the
   default wing. It calls `moot_memory_list` with `wing: defaultWingName` and
   `limit`. When `publicOnly == true`, `ExportGate.scoped` adds
   `filter: "exportable"`, and the list tool then serves Public drawers only.
   Without that filter the list tool applies its bulk sensitivity gate alone,
   which does not keep Private drawers out.
2. A non-empty query calls `moot_memory_search` with `query` and `limit`,
   adding `filter: "exportable"` when `publicOnly` is true.
3. An error result answers `[]`, a refusal, a transport failure and a not-sent
   failure alike, including a list `limit` above the list tool's maximum of 200.
   `recallDrawersThrowingTransport` answers the same `[]` for a refusal but
   throws `transportFailed` for a transport or a not-sent failure. A success is
   decoded by `StructuredRecallResults.drawers(from:)`.

`StructuredRecallResults.drawers(from:)` reads `data.results`, falling back
to `data.memories`, from the structured block. Each row maps `memory_id` to
`id`, `subject`, `excerpt` to `bestSpan`, `placement.room` to `room`, and
`content`. Rows are filtered by I-4 and returned in server order.
`RecalledDrawer.excerpt` is `content`, else `bestSpan`, else `subject`, else
the empty string.

### B-3: Runtime bridge

`IntentRuntimeBridge.shared` is the process-wide fallback caller for
callers that are not handed a `MootToolCalling` when they are constructed.

- `register(_:)` stores a caller; the first registration wins and later
  calls are ignored.
- `registerProvider(_:)` stores an async provider; the first wins.
- `bridge()` returns the registered caller when present. Otherwise it runs
  the provider at most once at a time (single flight: concurrent callers
  await the same task), stores the result as the registered caller unless
  one was registered meanwhile, and returns it. A provider failure clears
  the in-flight task and is rethrown. With neither caller nor provider it
  throws `noBridgeRegistered` (I-8).
- `invalidate(_:)` acts only when the registered caller is the same object
  as the argument: it then drops that caller and clears the in-flight
  provider task. When the identity does not match it changes nothing, so a
  late failure from an old caller cannot evict its replacement. The provider is
  retained and re-admits a fresh caller on the next `bridge()`.

Registration is synchronous and lock-protected so a cold invocation from
such a caller cannot race the host's bootstrap.

### B-4: x-callback-url router

Grammar: `mootx01://x-callback-url/<verb>?<arguments>&x-success=<url>&x-error=<url>`.

`MootURLRouter.route(_:using:)`:

1. Scheme not `mootx01`, or host not `x-callback-url`: `.notHandled`.
2. The verb is the first path segment. `capture` and `reanchor` are rejected
   with `.notHandled`, whose reason states that the verb mutates the estate
   and is not permitted over x-callback-url. Any verb outside the allowlist
   `["recall"]` is rejected. Neither rejection calls the seam (I-5).
3. Every query item whose name does not start with `x-` is an argument and
   must be one of `query`, `wing` or `limit`. Any other name, `filter`
   included, refuses the URL with `.notHandled` before the seam is called.
   `limit` must parse as an integer of at least 1, and is clamped to 50.
   The arguments then pass through `ExportGate`, which sets `filter` to
   `"exportable"` last (I-6).
4. The router calls `moot_memory_search`.
5. The rendered result is the response text followed by one line per
   admissible structured row, `memory_id · subject` (or `memory_id` alone),
   in server order; with no admissible rows it is the text alone. Gated rows
   are omitted (I-4).
6. The callback base is `x-error` on an error result, else `x-success`. A
   transport or not-sent failure is an error result, so it takes `x-error` exactly as a
   refusal does. A
   return URL is built only when that base's scheme is permitted (I-7); the
   rendered result is appended as a percent-encoded `result` query item.
7. The outcome is `.routed(returnURL:resultText:isError:)`, unchanged by the
   transport split: a transport or not-sent failure is `isError` true, as a refusal is. The router
   opens nothing; the host decides.

The tool's own argument decoder validates the forwarded arguments; the
router does not convert types. It admits only the keys the search tool
defines and types `limit` before the call, so the tool never receives an
unknown key or a string `limit`.

### B-5: Capture

`CaptureSink.capture(_:using:)` resolves the subject by I-11 and calls
`moot_file_memory` with `content`, `subject` and `location` (default
`"shared"` on `SharedItem`). It returns the tool's confirmation text and
throws `substrateRefused` on a refusal, `transportFailed` on a transport
failure and `notSent` on a not-sent failure (I-14).

`CaptureSubject`:

- `normalize(_:)` collapses every whitespace run, newlines and tabs
  included, to one space and trims the ends. It never truncates: an
  over-long supplied subject reaches the tool and is refused there, so the
  author can rewrite it.
- `derive(fromBody:)` normalizes the body, takes the leading sentence (a
  `.`, `!` or `?` followed by a space or the end, once the candidate is at
  least 12 characters, so abbreviations do not split), and truncates to
  `maxLength` (120) at the last word boundary, with no ellipsis. A single
  word longer than the cap is hard-cut. An empty body yields `""`.
- `resolve(supplied:body:)` is the one precedence rule every capture
  surface uses: the normalized supplied subject when non-empty, else the
  derivation.

`maxLength` mirrors the store's subject length contract (120).

### B-6: Share Sheet spool

`ShareInboxSpool` is a thin adapter over QueueKit's `FilesystemBackend`
rooted at `<app-group container>/ShareInbox` (`groupSpool()`), or at an
explicit directory for tests. All items share one stream, `share-inbox`.

- `enqueue(_:)` (extension side) JSON-encodes the `SharedItem` and writes it
  as a QueueKit job. The write is atomic, so a concurrent drain never claims
  a half-written item. It never touches the estate. Each spool value holds
  one HLC generator at node 0, shared by every copy of that value; each new
  spool value (each `groupSpool()` call, and the host's own spool) has its
  own, and the seed read under the lock orders stamps across them. Each enqueue
  takes an exclusive flock on the spool directory, held over the seed read,
  the stamp and the write, so two enqueuers (two Share Extension processes,
  or two spool values in one process) never seed from the same pending set.
  Under the lock it reads QueueKit's `newestSubmittedAt(stream:)`, the newest
  `submittedAt` among pending jobs in `new/`, `claim/` and `cur/`, takes it
  into the generator through `receive`, then stamps with `send`. So a new
  stamp sorts after every pending share, across extension launches,
  processes and a wall-clock step back. A drained spool has no pending stamp
  to seed from; only that spool value's own generator then orders its later
  stamps.
  - When the generator refuses the stamp (`HLCError.counterExhausted`: no
    representable successor) it throws `SpoolError.shareNotStamped(HLCError)`.
  - When the seed read fails it throws QueueKit's
    `QueueError.backendUnavailable` unchanged.
  - When the directory cannot be opened or locked it throws a `POSIXError`.

  On any of these it writes no job and leaves the generator unchanged.
- `drain(using:)` (host side) first reclaims every in-flight item, holding
  the enqueue's directory lock over the reclaim only (it moves jobs back to
  `new/`, which the seed read could miss), then
  claims batches of `QueueClaim.defaultBatchLimit` until none remain, and
  applies I-10 to each. It never throws. It returns
  `DrainOutcome(captured:remaining:)`, where `remaining` counts this pass's
  items left in flight: failed captures, and also successful captures whose
  `.done` completion threw (the duplicate case in I-10). A backend failure
  ends the pass with the counts so far.
- A successful capture is recorded as a marker file, `<job id>.captured`, in
  the sibling directory `<root>-captured`, not under the QueueKit root. The
  marker is written and fsynced before completion, and removed after a
  successful completion. Its removal is best-effort; a leftover marker cannot
  suppress a later capture, because job ids are unique.

### B-7: Widget projection

`WidgetSnapshot` holds `entries` (each `id`, `content`, `room`) and
`updatedAt`. `WidgetSnapshot.from(drawers:updatedAt:)` maps each
`RecalledDrawer` to an entry, `content` from `excerpt` and `room` from
`room` or `""`, preserving order. Search and list rows never carry
`placement.room`, so `room` is always `""` today and the widget caption is
empty (open defect).

The host feeds the snapshot from a public-only recall (I-9). A public-only
empty-query recall enumerates the default wing's Public drawers (B-2). A
`limit` above 200 is refused by the list tool and answers `[]`, which yields
an empty projection.

The host reads through `recallDrawersThrowingTransport`, so it can tell the
two kinds of empty apart. On a transport failure (`IntentToolError.transportFailed`:
connection lost, timed out, or outcome unknown) or a not-sent failure (also
`transportFailed`: the call never left the app) it does not write: the widget
keeps its last snapshot, file and `updatedAt` unchanged, because no answer came
and nothing is known to have changed. On a refusal, or on an answer with no
drawers, it writes the empty projection, so a stale snapshot never keeps showing
a drawer that has stopped being Public (I-9).

`WidgetSnapshotStore` keeps one file, `WidgetSnapshot.json`, in
`<app-group container>/WidgetProjection` (`groupStore()`) or an explicit
directory. `write(_:)` encodes with ISO 8601 dates and writes atomically.
`read()` answers `nil` for an absent or undecodable file, so the widget
shows its empty state and never falls back to the estate.

### B-8: Heavy verbs and the drain feed

`HeavyVerbCore` composes the four heavy verbs as single tool calls, each
returning the tool's text. On an error result it throws `substrateRefused` for a
refusal, `transportFailed` for a transport failure and `notSent` for a
not-sent failure (I-14):

| Helper | Tool | Arguments |
|---|---|---|
| `startReindex` | `moot_reindex` | none |
| `importPalace(path:background:)` | `moot_palace_import` | `palace_path`, `mode` (`"background"` or `"foreground"`) |
| `importVault(path:background:)` | `moot_vault_import` | `vaultPath`, `mode` (`"background"` or `"foreground"`) |
| `dream` | `moot_dream` | none |

The progress feed is `drainSnapshots(caller:)`: one `DrainSnapshot` (`name`,
`isDraining`, `pending`) per lane in the structured block of the
`moot_drain_status` result, `[]` on an error result of any kind or when that block
has no lanes. The feed does not throw for any kind: a failed poll reads as an
empty feed, and the verb call that started the work throws the error itself. `outstandingWork(_:)` counts only the `corpus_encode` lane, the one
lane the heavy verbs queue and drain. It sums that lane's `pending`, and a
draining `corpus_encode` with nothing pending counts as one unit, so a busy
gating lane never reads as settled. Every other lane contributes zero whatever
its state or `pending`: the derived-signal lanes, `dreaming`, the blocked-encode
lane and any lane name the kit does not know. A lane nobody queues from a heavy
verb (such as `retrain_basis`, paid by the resident worker or `mootx01 drain`)
therefore cannot hold the feed open. Every lane stays listed in the feed. Zero
means the `corpus_encode` lane is settled. `moot_dream` queues no
`corpus_encode` work; the `dreaming` lane it drains and the one
`subject_backfill` batch it may run do not gate. Its Progress therefore
counts only `corpus_encode` work already pending from other sources, and with
that lane idle the intent finishes when the call returns.

Contract: the lanes are read from the result's structured block,
`data.drains[]`, never from the text (the rule I-3 sets for entity data
applies to progress data too). Each lane carries a string `name`, a string
`state` of `draining` or `idle`, and an integer `pending`; `detail` and
`rejected` are optional and not read. A lane that lacks a valid field, has a
negative `pending`, or carries any other `state` is dropped alone, and the
lanes around it are kept. The server reports no in-flight count, so the
snapshot models none. The text block is one compact line
(`moot_drain_status completed for estate <uuid>.`) on every server dispatch
path and carries no lane data.

## § 6: Error model (conceptual)

| Error | Raised by | Meaning |
|---|---|---|
| `IntentToolError.substrateRefused(String)` | `CaptureSink.capture`, `HeavyVerbCore` verbs | The substrate or the ARIA surface answered and refused (`failureOrigin` `.substrate`); the payload is the tool's text. Its `localizedStringResource` reads "The MOOT refused the operation: …" so the caller's surface shows the reason. |
| `IntentToolError.transportFailed(String)` | `CaptureSink.capture`, `HeavyVerbCore` verbs | No answer arrived (`failureOrigin` `.transport`): the connection was lost, the call timed out, or the outcome is unknown. Its `localizedStringResource` reads "The MOOT could not be reached: …" so the caller's surface does not blame the substrate for a lost connection. |
| `IntentToolError.notSent(String)` | `CaptureSink.capture`, `HeavyVerbCore` verbs | The call provably never left the app (`failureOrigin` `.notSent`): the substrate never saw it, so nothing happened and the outcome is known. Its `localizedStringResource` reads "The MOOT could not be reached, so nothing was sent: …" so the caller's surface can say that nothing was sent. |
| `IntentRuntimeError.noBridgeRegistered` | `IntentRuntimeBridge.bridge()` | The host registered neither caller nor provider. |
| `ShareInboxSpool.SpoolError.groupContainerUnavailable(String)` | `groupSpool()`, `groupStore()` | The app-group container is not available to this process. |
| `ShareInboxSpool.SpoolError.shareNotStamped(HLCError)` | `enqueue(_:)` | The HLC generator refused the stamp; nothing is spooled. |
| QueueKit and file-system errors | `ShareInboxSpool.init`, `enqueue`; `WidgetSnapshotStore.init`, `write` | Propagated unchanged. |

Non-throwing paths answer a neutral value instead: `recallDrawers` and
`drainSnapshots` answer `[]` on an error result of any kind, and
`recallDrawersThrowingTransport` answers `[]` on a refusal and throws
`transportFailed` on a transport or not-sent failure. `WidgetSnapshotStore.read()` answers
`nil`, and `ShareInboxSpool.drain` reports counts. A
provider failure in `bridge()` propagates the provider's own error.

## § 7: Conformance requirements

**C-1 (Swift only):** MootIntentKit is Apple-only and above the parity line.
There is no Rust port and no shared test vectors. The behaviour it calls,
the ARIA tool surface, is conformance-gated in both ports inside
AriaMcpKit.

**C-2 (catalog agreement):** every tool name and argument key this package
sends must exist in AriaMcpKit's selected v2 catalog
(`packages/kits/AriaMcpKit/Sources/AriaMCP/AriaV2SelectedCatalog.swift`)
with a compatible type. The keys in use are listed in
`MOOTINTENTKIT_INTERFACE.md` § 3.

**C-3 (structured rows only):** a test must show that drawer content shaped
like a result line, or containing another drawer's id, mints no extra entity
and substitutes none (I-3).

**C-4 (router gates):** tests must show that mutating and unknown verbs are
rejected without touching the estate, that recall carries
`filter: "exportable"` whatever the caller sent, and that a callback with an
unpermitted scheme yields no return URL (I-5 to I-7).

**C-5 (fail closed):** a test must show an unconfigured
`IntentRuntimeBridge` throws, a provider is resolved once, and invalidation
preserves the provider (B-3).

**C-6 (spool and projection):** tests must cover enqueue-then-drain,
idempotent re-drain, an item without a `subject` key, a failed capture left
for the next drain, and widget write/read round-trip, absent file and
corrupt file (B-6, B-7).

**C-7 (subject rule):** tests must cover leading-sentence derivation, the
abbreviation floor, whitespace collapse, word-boundary truncation, the
hard-cut, the empty body, and `resolve` precedence (B-5).

Test placement: the published unit test target covers the subject rule's
`resolve` precedence, whitespace collapse and leading-sentence derivation,
structured-recall decode (B-2), the widget write/read round-trip, the
router's recall parameters (B-4) and the drain feed (B-8). Open defect: the
published unit test target does not hold C-3 to C-5 or the remaining C-6 and
C-7 cases; the edition's test target covers them.
