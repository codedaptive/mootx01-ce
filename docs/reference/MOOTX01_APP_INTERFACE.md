---
title: MOOTx01-App Interface
version: 11.0.1
status: draft
date: 2026-12-28
description: Platform-boundary contract for the native app's embedded and resident-provider routes and the macOS Pro federation public module API.
spec_type: protocol
authors: MOOTx01 maintainers
relates_to:
  - FIRST_PARTY_PROVIDER_SPEC.md
  - FIRST_PARTY_PROVIDER_INTERFACE.md
---

# MOOTx01-App Interface

## 1. Scope

This interface defines how the Apple app reaches an estate and the macOS Pro
federation public module API in `MootProUI` and `MootProGateway`. It does not define
the first-party provider's operation catalog, JSON schemas, discovery record,
or authentication protocol; those remain canonical in
[`FIRST_PARTY_PROVIDER_SPEC.md`](FIRST_PARTY_PROVIDER_SPEC.md) and
[`FIRST_PARTY_PROVIDER_INTERFACE.md`](FIRST_PARTY_PROVIDER_INTERFACE.md).

## 2. Platform routes

On macOS, the Pro app uses one authenticated resident daemon. Every
estate-calling app surface obtains its caller from the process-wide
`GatewayRuntime`, which on
macOS returns `RecoveringGatewayCaller` over the authenticated daemon
`MootCaller` and never attaches an embedded estate. App Intents, callback URLs,
miners, the Share-inbox drain, widget snapshot refresh, and LAN management use
that same client route. The Share and Widget extensions do not call it: they
exchange a durable spool item or a public-only snapshot through the app group,
and the host app moves that data across the client. A caller is usable only after it has verified the
exact `FirstPartyProvider` 1.2.0 / ARIA v2 discovery tuple, including its
ordered capabilities and digest. Every stable call carries the verified
three-field compatibility record required by the provider interface.
In the Pro app, helper registration is reached only from DaemonController and the attended takeover coordinator.

iOS and iPadOS retain the embedded owner. There `GatewayRuntime.bridge()`
returns `MootBridge`, which invokes the in-process ARIA dispatcher through the
public v2 grammar; they never acquire a macOS resident provider. The miner's
caller is chosen per platform by `GatewayRuntime.minerCaller()`. On macOS it is
the caller `bridge()` returns. On iOS and iPadOS it is
`MootBridge.firstPartyToolCaller()`, a `FirstPartyProviderToolCaller` over the
bridge's in-process `FirstPartyInProcessProvider` entry, because the public
grammar refuses the exact selectors the miner reconciles on (R-44). The platform
split is resolved at compile time. On both platforms `minerCaller()` returns
that caller wrapped in a `MinerToolCaller`, which admits only the miner's five
tools (`moot_memory_list`, `moot_file_memory`, `moot_file_fact`,
`moot_fact_search`, `moot_retire_fact`) and answers any other tool with an
error result before any estate call.

`MootBridge.attach(record:serverName:applicationSupportDirectory:)` refuses
before it makes any write of its own to an estate database, with
`MootBridge.AttachError`, or with GeniusLocusKit's
`EstateOpenPosture.PostureMismatch` or `EstateOpenPosture.Error` passed through
unchanged. `applicationSupportDirectory` (default: the user Application Support
folder) is where the pre-catalog check looks; passing `nil` skips that check and
the legacy posture check. Each estate path in an `AttachError` description, and
in the app's `EstateFormatError.storage` open-refusal reasons, is written by
EstateEncryption's display quoter
(`EstateEncryptionMigrator.quotedForDisplay`): escaped, each `"` written as
`\"`, and wrapped in `"`.
`notAnEstate(database:)`: the record's database is a non-empty SQLite file with
no PersistenceKit schema ledger, so it is not an estate (S-234 R-1); attach
makes no write of its own to the file (no schema, no journal-mode change, no
checkpoint). SQLite's own first read may roll a hot rollback journal into it and create empty `-wal` and
`-shm` files beside a WAL file with none.
`upgradeRequired(database:)`: the estate's format is older than this build's
current format. Attach admits an existing estate file with no write of its own
and reads its format stamp before the estate is activated or opened. It throws
`upgradeRequired(database:)` when the stamp is older than this runtime's, or
when the estate carries no stamp; the estate is refused before it is activated
or opened, with no write of its own to the database at the record's path.
Before this check, attach refuses a pre-catalog app estate
(`mootx01/mootx01.sqlite` under `applicationSupportDirectory`, when the record
is the registered default) with `upgradeRequired(database:)` naming that legacy
path; nothing is moved, opened or written. A newer stamp, or a stamp that cannot be read, is refused
with `EstateFormatError`, also with no write of its own. An app attach is a
serve open: it runs no migration chain and leaves the stamp unchanged. The estate opens only after
`mootx01 upgrade` has run with the estate stopped. The app shows this as a
distinct status, not as a relaunch-and-retry failure: on macOS the status line
names `mootx01 upgrade` and asks the user to quit the app and run it with the
estate stopped; on iOS it says the estate must be upgraded on a Mac with
mootx01 before it can open here.

Attach also refuses on at-rest posture, before it resolves, opens or writes the
estate database. After the pre-catalog refusal, for the registered default
record, it runs GeniusLocusKit `EstateOpenPosture.requireLegacyPosture` on the
legacy path: a key held for an absent legacy database is refused
(`PostureMismatch.keyHeldForAbsentLegacyDatabase`) and no key is minted. It then
checks the posture the estate's `estate.json` declares against the record with
`EstateOpenPosture.requireRequestedPosture`; a mismatch throws
`EstateOpenPosture.PostureMismatch`. With no `estate.json`, that check is
skipped. An absent or empty database file is created under the declaration,
except that an `estate.json` declaring encryption with no key held for the file
is refused with `EstateOpenPosture.Error.encryptedManifestWithoutKey`. Attach
itself writes the manifest only when it creates the database. The app's
`EstateAttachState.postureRefused` shows one localized sentence per mismatch
case, and GeniusLocusKit's description goes to the log only. An attach that
throws `EstateOpenPosture.Error.encryptedManifestWithoutKey` shows its own
status (`EstateAttachState.encryptedManifestWithoutKey`), not the generic attach
failure. ADR 0327 records the Community contract's `posture-mismatch` reason
code.

`LegacyAppEstateRefusal.check(applicationSupportDirectory:record:) throws`
(public, MootGateway) throws `MootBridge.AttachError.upgradeRequired` when a
pre-catalog app estate is pending for `record`, which it reads from the file
system through GeniusLocusKit's `AppContainerLayoutMigration.pending`. For the
registered default record with no pending legacy estate, it then runs
`EstateOpenPosture.requireLegacyPosture`, which throws
`EstateOpenPosture.PostureMismatch.keyHeldForAbsentLegacyDatabase` when a key is
still held for the absent legacy database. It writes nothing. Attach and macOS
helper activation both run it first. The app never converts a pre-catalog
estate; `mootx01 upgrade` does (MOOTX01_CLI_SPEC, Swift app-container adoption).

Review actions (retire a fact, accept or reject a proposed tunnel, confirm a
memory) are routed per caller by `ReviewActionRoute.resolve`. When the app's
caller is the embedded `MootBridge`, each action is one `callTool` on
`MootBridge.firstPartyToolCaller()`, with the 1.1 caller names (`tunnel_id`,
`verdict`, `id`): the provider's owner session runs as the trusted user, while
the public v2 grammar runs with agent identity and refuses review verdicts
(S-619). Any other caller, which on macOS is the resident daemon's
authenticated caller, receives each action through `callToolFull` unchanged.

App Intents resolve their caller through `IntentRuntimeBridge`, which the app
registers from `GatewayRuntime`. On iOS and iPadOS the registered caller sends
`moot_update_memory` and `moot_confirm_memory` through
`MootBridge.firstPartyToolCaller()` with the intents' argument names
(`memory_id`, `mutation`) unchanged. `MutateDrawerIntent` and
`BatchMutateIntent` accept and confirm as the trusted user (S-643), behind
local device authentication when the system runs them.
`UndoLastBatchWithdrawIntent`'s `revive` and the intents' other mutations
reach the estate through the same entry, and so does the app's own in-app
intent runner, as the Review Center's actions do. No App Intent sends
`moot_confirm_memory` today; the caller routes it the same way. Every other
intent tool goes through the bridge's public v2 grammar. On macOS the
registered caller is the one `bridge()` returns, unchanged.

The frozen 35-operation Community contract, including
`moot_community_estate_inspect`, `moot_community_estate_create`,
`moot_community_estate_open`, `moot_community_estate_migrate`,
`moot_community_estate_recover`, and `moot_community_estate_cancel`, is
composed only on the verified authenticated first-party endpoint. Community
calls use their established grammar and do not carry the stable provider tuple.
The ordinary selected-v2 public MCP lane remains the 80-operation surface: it
neither lists Community names nor calls them, returning JSON-RPC
`methodNotFound` (`-32601`) for a Community name.

### 2.1 Share harvest contract

The Share extension's `NSItemProvider` query and load run on the main actor and
stay there across every suspension point of the load. The URL-first,
plain-text-fallback order applies. The plain-text decoder is the internal,
nonisolated, synchronous `ShareTextHarvester.text(from:)`. It applies the archive
security checks and returns full content, with no byte-size cap and no
truncation of legacy strings.

No Foundation or Core Foundation property-list parser runs on share bytes.
When Foundation's binary builder rejects an input that starts with `bplist00`,
`PropertyListSerialization` re-reads the same bytes as XML and as old-style
text, and the old-style parser recurses once per nesting level; a format check
after the parse cannot protect the parse. The harvester therefore reads binary
property lists itself, in two steps that use loops and flat arrays only, so
their call depth is constant whatever the input.

1. The internal `ShareTextHarvester.BinaryPlistSafety` gate reads the
   `bplist00` trailer, validates every declared encoding and container
   reference, including unreachable objects, and checks cycles and height only
   in the root-reachable graph. It admits a root only if its reachable graph is
   complete and acyclic and its container height is at most 8. Scalars have
   height 0, and a container has height 1 plus the height of its deepest child.
   A standard string archive reaches a container height of at most 4.
2. For an admitted input, a reader works from the gate's validated objects. It
   first checks the content of every root-reachable object, then reads only the
   fixed paths the archive rules consume: the root's `$archiver`, `$top` and
   `$objects`, `$top`'s `root`, and each `$objects` entry with its class names.
   It builds no value tree.

The gate's verdict is applied the same way in the URL and text passes:
- `malformed`: the raw-bytes result.
- `unsupported` or `unsafe`: the input is skipped as an archive.
- `safe`: the reader runs. A reachable ordered set, or a reachable dictionary
  with a key that is not a string, keeps the raw-bytes result, and so does a
  root that is not a dictionary whose `$archiver` is `NSKeyedArchiver`. An
  archive that then fails an archive rule is skipped; one that passes yields its
  string.

Input that does not start with `bplist00` follows the direct-bytes rule.

This structural admission rule skips binary property lists whose reachable
graph has a cycle or exceeds the container height bound, and those that use
encodings outside the supported set. The height limit is an admission rule
with room above a standard string archive's shape; the reader's stack use does
not depend on it. It is not a byte cap.

Supported encodings: `bplist00` with offset and reference widths of 1 to 8
bytes; null, false and true; integers of 1, 2, 4, 8 and 16 bytes; reals of 4
and 8 bytes; dates; UIDs as scalars that are never followed; data, ASCII and
UTF-16BE strings whose length is inline or given by a following integer of 1, 2,
4 or 8 bytes; arrays, ordered sets, sets and dictionaries, where a dictionary's
key and value references both count toward depth. Anything else fails closed.
Unsupported encodings include prefix 7, reserved subtypes and extended-length
count markers `0x14` through `0x1F`; count markers `0x10` through `0x13` are
supported when their unsigned length fits the input and `Int`.

String objects: an ASCII-marker string's bytes read as ISO-8859-1 scalars,
including bytes 0x80 to 0xFF, and a UTF-16BE string's ill-formed sequences are
repaired. Dictionary keys are searched in encoded order, and the first equal key
wins. A key is compared with a name only when its length could match, because a
string canonically equal to an ASCII name of L characters has at most L
scalars. Each comparison is therefore bounded by the name, and the reader's work
is linear in the input, on top of the gate's.

For admitted inputs, archive rules check class names, check UIDs as types without
following them, select the first duplicate-key value, require a sole candidate
and return full-length legacy strings.

Compatibility: the content rule mirrors the two Foundation binary-builder
failures observed on macOS 27.2, a reachable ordered set and a reachable
dictionary with a non-string key, and the observed reading of high ASCII-marker
bytes. It does not claim full equivalence with Foundation. An input that
Foundation's binary builder rejects for another reason can be read as an
archive here. The archive rules still
validate exactly the objects whose string is returned.

Test design: the production path runs on a dedicated `Thread` that requests a
256 KiB stack, with no `Task` and no actor hop in the measured closure. The test
reads the thread's stack size with `pthread_get_stacksize_np` and asserts it is
greater than zero and at most 512 KiB. Requesting 256 KiB leaves headroom
between requested and reported size; it is not a guarantee of any fixed
overhead. On that thread, plain and archived controls, non-ASCII archived
strings and archived strings of 70,000 characters decode. A 13,000-level nested
payload, a cycle, a nine-container dictionary chain and an unsupported encoding
yield nil. Gate-admitted inputs that carry a 512-level old-style text body
directly after `bplist00`, with an ordered-set, array or high-byte string root,
keep the raw-bytes result without crashing. Parity vectors pin, for nine
hand-written archives, the result Foundation's binary builder gives. Truncated,
out-of-range and overlapping fields are covered by the gate's own assertions.

The 512 KiB ceiling is an acceptance bound on the reported stack size. It is
grounded on Apple's archived Threading Programming Guide, Table 2-1
(https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Multithreading/CreatingThreads/CreatingThreads.html),
which lists 512 KB for secondary threads, below the 1 MB iOS main-thread
default. It is not a measurement of the iOS share extension or of the current
iOS stack.

The reader's constant call depth is a property of its source, checked in
review; the tests are regression evidence for it, not its proof. The reader does
not guarantee operation on an already exhausted stack, and does not rule out
bugs in the platform SDK. The binary layout follows Apple's open-source
CoreFoundation reader, a historical source
(https://raw.githubusercontent.com/apple-oss-distributions/CF/main/CFBinaryPList.c),
not a claim about the current SDK.

Limitations: the evidence is macOS only. The iOS share extension's stack and
its runtime behaviour remain untested here, and device-SDK compilation alone is
not proof of either.

## 3. Recovery and authority

After a macOS transport failure, the client re-runs authenticated admission and
provider compatibility verification. A declared read retries once on the
replacement caller. A write whose response was lost returns the structured
ambiguous outcome `daemon-result-ambiguous` and is never replayed.

A call that provably never left the app carries its own disposition,
`GatewayCallFailureDisposition.notSent`, which is distinct from `.transport`.
`.transport` means the outcome may be unknown. `.notSent` means no request was
sent and no estate answered, so nothing was applied. A recovering caller produces
`.notSent` when no caller is admitted after a failed reconnect. Both
`RecoveringGatewayCaller` (MootGateway) and the caller that the Community daemon
connector, `RecoveringCommunityDaemonConnector` (MootCommunityGateway), installs
return their unavailable call with that disposition. Retry and replay apply only to a
`.transport` first attempt, so a `.notSent` call is returned without a retry and
is never replayed.

Intent adapters that conform to `MootToolCalling` (`MootCaller`, `MootBridge` and
`RecoveringGatewayCaller`) report a transport or ambiguous call as
`IntentCallResult.transportFailure`, so the intent layer throws
`IntentToolError.transportFailed` rather than reading a lost connection as an estate
refusal. `MootBridge` reports a call its in-process dispatcher does not answer as
`.transport`, so it reaches an intent as `IntentToolError.transportFailed`. A call
that never left the app is reported as `IntentCallResult.notSent`,
which the intent layer throws as `IntentToolError.notSent`; the unavailable
recovering caller is such a call. The first-party in-process caller,
`FirstPartyProviderToolCaller`, has no transport and keeps its failures as refusals.

The mapping is one public property, `GatewayCall.intentCallResult`, declared in
`MootGateway` in `GatewayCall+IntentCallResult.swift`. It classifies three failure
origins, named by `IntentCallFailureOrigin`:

- `substrate`: a `.none` or `.server` call maps to a plain result that keeps the
  text, the structured body and the error flag. A refusal keeps the estate's own words.
- `transport`: a `.transport` or `.ambiguous` call maps to
  `IntentCallResult.transportFailure`.
- `notSent`: a `.notSent` call maps to `IntentCallResult.notSent`.

For the two failure origins that carry a reason, the reason is the call's text or,
when the text is empty, its response record. The `MootToolCalling` adapters call the
property from `callTool`, so the widget refresh's recall reads through it. The
throwing recall and the widget's hydration convert any `isTransportFailure` result,
which still includes `.notSent`, into `IntentToolError.transportFailed`, so a
never-sent call keeps the last snapshot as a transport failure does. The widget's
snapshot behaviour on a transport failure is in the app spec §8. The
`AppModel.runIntent` capture path calls the property directly and throws the result
through `throwIfFailed()`. Its run log gives a never-sent capture the sentence
"Capture was not sent: the app could not reach your estate, so nothing was filed."
A never-sent expunge logs "Expunge did not run: the app could not reach your
estate, so nothing was erased." A connection lost during either call keeps its
unknown-outcome sentence, which does not claim that nothing was filed or erased.

Consumers that match `IntentToolError` must handle `transportFailed` for a lost
connection and `notSent` for a call that never left the app.

On macOS, `PortableServerController` owns the app-hosted `MootLANServer`
listener, its Bonjour advertisement, and its owner-presence bearer gate.
Permitted requests pass through `GatewayRuntime.lanBridge` to the
daemon-authenticated exportable-only session. The resident daemon owns the
default estate, `ProductDock`, and canonical execution authority; it does not
own the app listener or its bearer credential. The embedded iOS/iPadOS owner
may serve only while its app is active.

The `MootLANServer` listener serves plain HTTP with the bearer token, behind its
authority grant, on a trusted LAN only; it has no TLS. TLS on the LAN lane is a
queued feature, and until it lands the listener is unchanged.

Before any bearer check, the listener closes the connection without an answer
when the request head (its ending CRLFCRLF included) exceeds 65536 bytes
(64 KiB), or when more than 65536 bytes arrive with no end of head; a head of
exactly 65536 bytes is accepted. For a head within that cap, it answers 400 and
closes the connection when the request head, complete or still arriving, has a
CR not followed by LF (a CR that is the last byte so far waits) or an LF not
preceded by CR. It answers 400 and closes when a complete head is not UTF-8, or
when its request line has fewer than two non-empty SP-separated parts (a method
and a target). It also answers 400 and closes when the head declares a
`Content-Length` that, after SP and HTAB are trimmed from both ends, is not
1*DIGIT within `Int`, or declares `Content-Length` more than once with
differing values. Repeats of the same decimal value (`5` and `005`) declare one
length. It also answers 400 and closes for any `Transfer-Encoding` header, for a field name that is not an RFC 9110
token (field names are not trimmed, so SP or HTAB before the colon is refused),
for a header line that starts with SP or HTAB (obs-fold), and for more than one
`Authorization` line. It answers 413 and closes, without waiting for the body,
when the declared `Content-Length` exceeds 65536 bytes (64 KiB); a length of
exactly 65536 is accepted. After a complete head, the buffer holds at most the
head, fewer than `Content-Length` body bytes, plus one read of up to 65536
bytes; a head without `Content-Length` is handled at once.

### 3.1 Power-source ownership

`PowerConditionSource: Sendable` exposes
`func current() async -> PowerCondition`. Calls through the protocol await a
sample so a source can own its platform executor without blocking another actor.
A conformer may implement the requirement synchronously when its isolation
permits it. `FixedPowerSource.current()` remains synchronous.

`PlatformPowerSource.init()` is synchronous and accesses no UIKit state. On iOS
and iPadOS its concrete `current()` is `@MainActor`: it enables battery monitoring
and samples `UIDevice.batteryState` on that actor. Charging and full map to
`onPower`, unplugged to `onBattery`, and unknown or unrecognized states to
`unknown`. On macOS the concrete `current()` remains synchronous and reads the
IOKit snapshot. The main-actor `PlatformLocalExecutionEligibility.snapshot()`
therefore remains synchronous on both platforms.

With its default on-power gate enabled, `MootLANServer` defers on battery or
unknown before requesting owner authentication and checks power again after
authentication before listening. Awaited power and authentication results cannot
undo a stop or a newer start; superseded overlapping polls are ignored. Only
`onPower` permits serving. Disabling the power gate skips these power reads.

## 4. Activation gate

Before macOS helper activation (registration, takeover and the attended grant
mint), the app checks its pre-catalog estate read-only. A pending estate
refuses with `DaemonController.GrantRefusalReason.legacyEstateUpgradeRequired`
(raw `legacy-estate-upgrade-required`) and no helper is activated; it replaces
`legacyEstateConflict` (raw `legacy-estate-conflict`), which is removed. A legacy
estate whose posture check refuses (`EstateOpenPosture.PostureMismatch`, in
practice a key still held for an absent legacy database) refuses with
`DaemonController.GrantRefusalReason.legacyEstatePostureRefused` (raw
`legacy-estate-posture-refused`) and no helper is activated. Any other failure of
the check refuses with `legacyEstatePreparationFailed`. Registration, takeover
and the attended grant mint classify the failure the same way. The app
never converts a pre-catalog estate; `mootx01 upgrade` does. The readiness
marker (`legacy-app-estate-ready.v1`) is published only when that check passes.
Helper activation never creates an empty default estate in place of a pending
pre-catalog estate.

## 5. Validation boundary

This contract records focused authenticated HTTP composition and named
unit-test evidence in this checkout; it does not establish a general
source-wide validation result, a signed GUI, `SMAppService`, App Group, or
Keychain live smoke. Shipping iOS validation remains unproven: the latest
`SecTask` check has no retained transcript.

## 6. Resident daemon hosted-estates listing

The resident daemon lists the estates it hosts through the authenticated
first-party method `mootx01/host/hosted-estates` (R-124, amended by R-130 to
the Swift port). The app sends the request with `params` absent. A call that
carries `params`, or lacks an `id`, is answered with an invalid-params error.
A restricted session is answered with method-not-found.

The reply is `{"hosted":[...]}`. Each row carries six string fields:
`estateUUID`, `estateName`, `kind`, `backend`, `mountState` and `dutyState`.
The daemon's order is kept. The first row is the default estate, and no flag
marks it. The application does not call the admin estates route; this method
is its only source of the listing.

`mountState` takes one of `mounted`, `quiesced`, `draining`, `closed` or
`unmounted`. `dutyState` takes one of `notStarted`, `starting`, `running`,
`stopped` or `unhosted`. A value outside its set decodes to an unrecognized
case that keeps the wire text. Presentation shows a neutral label for that case
and never echoes the text.

A reply is read whole or not at all. A missing or non-array `hosted` member
fails the read, and so does a row that lacks any of the six string fields. An
RPC error and a call with no reply each fail the read with their own case. A
failed read replaces any earlier listing with the unavailable state.

The Swift public surface is `HostedEstateMountState`, `HostedEstateDutyState`,
`HostedEstate`, `HostedEstatesListing` (`estates`, and `defaultEstate`, the first
estate), `HostedEstatesReadFailure` (`unanswered`, `rpcError(code:)`,
`missingHosted`, `malformedEntry(index:)`), `HostedEstatesDisplayState`
(`notLoaded`, `unavailable`, `loaded`) and `HostedEstatesReader` (`decode`,
`read(from:)`). The Community and Pro app models each expose `hostedEstates` and
`refreshHostedEstates()`. The Pro model reads on macOS only, and the iOS
application sends no request for this listing.
Refreshes are ordered: when refreshes overlap, the newest one decides the listing,
and a late reply to an older refresh never overwrites it. When no ready caller
exists (the runtime bridge throws, or none has been obtained), the listing reads
`notLoaded`, not `unavailable`; `unavailable` means a read was made and failed.

## 6.1 Manager setup window

The app asks the resident daemon to open the manager setup window through the
authenticated first-party method `mootx01/manager/open-setup-window`
(ARIA_MCP_INTERFACE § 13.4). It sends one id-bearing request with `params`
absent, through the caller's generic request lane.

Each daemon answer maps to one of three outcomes, by its result shape or error
code only. The error message is never read or kept.
- `opened`: the result is an object with a non-empty string `setup_code`.
- `refused`: any other result (`malformedResult`), or a JSON-RPC error whose
  code is not -32603 (`rpcError(code:)`). Until the daemon serves the method it
  answers -32601, which is refused with that code.
- `daemonUnavailable`: no ready caller exists and nothing is sent
  (`noConnection`), the caller returns no response (`unanswered`), or the
  daemon answers -32603, whatever its message (`internalError`).

The Swift public surface, in module `MootCommunityGateway`, is
`ManagerSetupWindowCode` (`value`), `ManagerSetupWindowRefusal`
(`rpcError(code:)`, `malformedResult`), `ManagerSetupWindowUnavailability`
(`noConnection`, `unanswered`, `internalError`), `ManagerSetupWindowOutcome`
(`opened`, `refused`, `daemonUnavailable`) and `ManagerSetupWindowClient`
(`method`, `decode`, `open(from:)`, `logLine(for:)`).

The setup code is a secret. Its description, debug description and reflection
are redacted, and an outcome's description names the case and, for an RPC error, its code only. The app never
logs the code, stores it or puts it in an error description. It shows the code
on screen only, as text that cannot be selected, because the AriaMcpKit
interface does not say it may be copied. `logLine(for:)` names the outcome kind and,
for an RPC error, its code.

The request is never replayed automatically: it is not on
`DaemonOperationReplayPolicy`'s replay list, so the default applies.

The Pro and Community app models each expose `managerSetupWindow`,
`isOpeningManagerSetupWindow`, `openManagerSetupWindow()` and
`dismissManagerSetupWindow()`. The Pro model sends the request on macOS only;
on iOS it reports the daemon unavailable without sending. When opens overlap,
the newest one decides the shown result.

## 6.2 Community review session values

The Community review session read (`moot_community_review_session`, Community
contract 1.4.0) answers `{"outcome":"session","session":{...},"skippedCount":N}`.
`DaemonReviewCenterPort` keeps N on `ReviewSession.skippedCount`: the number of
records outside the caller's unlock that the daemon counted and does not list
(R-363). A reply whose `skippedCount` is missing, not an integer, or negative is
read as `blocked` with reason `malformed-daemon-response`.

A duplicate resolution that removed some older records and kept or skipped
others answers `partiallyApplied`;
`ReviewActionOutcome.partiallyApplied(keptMemoryIDs:skippedCount:)` keeps both
values. An empty `keptMemoryIDs` is valid when only skipped records made the
resolution partial: the contract types each element as a non-empty string, not
the array's length (S-634). A missing array, a non-string or empty-string
element, or a missing or negative count is read as `failed("malformed-daemon-response")`.

The Review Center shows the skipped count only, never the hidden records, with a
VoiceOver label; a count of zero shows nothing. The action banner shows the
count of skipped records for a partial resolution.

The refusal reasons `ever-accepted` and `above-unlock` are shown as human
sentences through `CommunityDaemonReason`, with the code kept as a labelled
detail.

The Swift public surface, in module `MootCommunityUI`, is
`ReviewSession.skippedCount` (and its `init` parameter `skippedCount`, default
0) and `ReviewActionOutcome.partiallyApplied(keptMemoryIDs:skippedCount:)`.

## 7. Managed server process (macOS)

`ManagedServerProcess` (module `MootGateway`, a public actor, macOS only)
supervises one separate `aria-mcp` child process and exchanges newline-delimited
JSON-RPC with it over the child's stdin and stdout. It is created with
`init(binaryURL:estateSelector:)`: the child serves the registered estate or
transient directory `estateSelector` names (`--db <selector>`), or its own
in-memory estate when the selector is nil.

- `start() throws`. Launches the child. Throws `LaunchError.binaryNotFound` when
  the binary is not executable, and `LaunchError.alreadyRunning` while a child is
  alive, even one whose stdout has closed. A child that has exited is retired by
  the next `start()`, with no `stop()` between: its pending sends fail with
  `notRunning` and a new child is launched.
- `stop()`. Terminates the child without waiting for stdin to drain or for the
  process to exit, and fails every queued or pending `send` with
  `LaunchError.notRunning`. It never blocks on a child that has stopped reading.
- `send(method:params:) async throws -> JSONRPCResponse`. Writes one request line
  and awaits its response. Throws `LaunchError.notRunning` when the child is not
  running, a write fails, stdout ends, the child exits, or `stop()` runs before
  the answer arrives. Answers the child wrote before it exited are still
  delivered. A full stdin pipe suspends that request's writing, never the actor,
  so `stop()` and other lifecycle calls always run. A failed write closes that
  launch's stdin permanently and fails the requests not yet fully written; requests
  already fully written can still be answered. `JSONRPCResponse` and `JSONValue` are
  ServingLib's types: a caller that names them imports ServingLib, because MootGateway
  and MootCommunityGateway do not pass them through.
- `isRunning: Bool`. Whether the child process is alive, even if its stdin or
  stdout has closed. It does not promise that a request can still be answered.
- `LaunchError` cases: `binaryNotFound(String)`, `notRunning`, `alreadyRunning`.

Each launch's pipe ends are closed when its transport ends (stdin closes, stdout
ends, the child exits, `stop()`, or a failed launch), even while the instance
remains. The child's stdin and stdout pipes are created close-on-exec, so no
other process spawned by the app inherits them; a failure to create them throws
`LaunchError.notRunning`.

The app's `DaemonController` (macOS) is the one caller. A `stop()` on the
controller detaches the server and shows the stopped state before it waits for
shutdown, and a verification still in flight then yields to it: a stop is not a
failed verification. A child that dies without a stop ends as a verification
failure with no response.

## 8. macOS Pro federation

### 8.1 Public peer values and migration

`MootProUI.KnownPeer: Identifiable, Hashable, Sendable, Codable` exposes immutable
`id: String`, `displayName: String`, `lastSession: Date?` and
`publicKeyData: Data?`, with this initializer:

```swift
public init(id: String, displayName: String,
            lastSession: Date? = nil, publicKeyData: Data? = nil)
```

The id is a display/discovery fingerprint; the key is the peer's full Ed25519
public key. Neither constructing this value nor possessing cached key bytes
confers trust. `lastSession` records a UI session end or expiry, not confirmation
that the daemon ended access.

**Breaking migration:** `KnownPeer.isVerified: Bool` is removed from the public
surface. Consumers must remove reads of that member, not reconstruct trust from
`publicKeyData`, a fingerprint, or persisted data. There is no public per-peer
trust getter replacing it. Delegate admission to
`MootProUI.FederationController.startSession(peer:posture:)` and handle its typed
refusal. The controller's trust queries and peer collection are not public API.

`MootProUI.FederationPeerListState: Sendable, Equatable` has cases `loading`,
`confirmed` and `unavailable`, and a localized `noEligiblePeerText: String`.
`confirmed` means this run's peer-list load answered, including an empty answer;
it does not mean every displayed or cached peer is verified. A failed load
confirms no cached peer. A pairing accepted on this run can independently confirm
a peer even when the load is unavailable.

`MootProUI.FederationPeerTrust: Sendable, Equatable` is presentation vocabulary:
`verified`, `awaitingConfirmation`, `unconfirmed` and `notListed`. `verified`
describes exact-key confirmation on this run; `awaitingConfirmation` describes
an unverified peer while the load is pending. `unconfirmed` describes failed
confirmation or a provisional-cancellation fence, and `notListed` describes a
negative answer, including an id answered under a different key. Its public
members are:

- `static var nearbyRegionDescription: String`: localized Nearby help describing
  a badge as confirmation since the app opened, not historical pairing alone.
- `var statusText: String?` and `var statusSymbolName: String?`: nil for
  `verified`; the other states supply localized unverified text and a symbol so
  status does not depend on colour alone.
- `func rowAccessibilityLabel(displayName: String, lastSession: Date?) -> String`:
  combines the name with session history for `verified`, or an unverified state
  and inability to start a session for the other cases.

Constructing a `FederationPeerTrust.verified` value is not a trust grant and
cannot change the controller's admission decision.

### 8.2 Controller and notice channels

`MootProUI.FederationController` is an `@MainActor`, `@Observable`, public final
class conforming to `MootProUI.FederationSessionManaging`. Its production
`public init()` reads and writes its visibility choice and peer display cache in
`UserDefaults.standard`: it restores the saved visibility choice and cached peers
for immediate display, then asynchronously loads the estate's paired-peer list.
Runtime confirmation starts empty; restoring the display cache never restores
trust. The public, privately set properties are:

- `activeSession: MootProUI.FederationSession?`
- `lastNotice: MootProUI.FederationNotice?`
- `peerListState: MootProUI.FederationPeerListState` (initially `loading`)
- `peerListNotice: MootProUI.FederationNotice?`

`lastNotice` is the action-outcome channel. A later success normally clears it,
except that still-unconfirmed explicit unpairs restore `unpairIncomplete`.
`peerListNotice` is independent: a failed bootstrap sets `peerListUnavailable`,
and discovery and subsequent actions do not overwrite or clear it. Bootstrap
failure includes both a refused read and a transport failure; the UI does not
classify them separately here. There is no automatic peer-list retry.

`MootProUI.FederationNotice: String, Sendable, Equatable` retains
`identityLoading`, `peerNotVerified`, `sessionManagerUnavailable` and
`pairingFailed`, and adds `peerListUnavailable`, `unpairIncomplete` and
`sessionEndIncomplete`. Each synthesized raw value is its case name. Its public
`message: String` is localized and value-free: it exposes no key, fingerprint or
raw underlying error. The messages describe unavailable or unconfirmed outcomes,
not retry readiness. Failed pairing or unpairing can leave a durable paired-peer
row; an unconfirmed end can leave access active. A notice is not proof that no
write occurred.

Each refused action requests a distinct accessibility announcement, even when
its notice equals the preceding notice. A successful load that leaves a cached
peer not listed also requests an announcement. The panel's ordered delivery
mechanism is internal, not another public event API or proof of live VoiceOver
delivery.

### 8.3 DEBUG initializer

Only DEBUG builds expose this initializer on
`MootProUI.FederationController` (`FederationSessionManager` here is the
`MootProGateway` actor):

```swift
public init(sessionManager: FederationSessionManager,
            peerFingerprint: @escaping (Data) -> String = lanFingerprintFromPublicKey,
            pairingWaitLimit: Duration? = nil,
            defaults: UserDefaults? = nil)
```

The default fingerprint function is the production LAN fingerprint function.
A supplied function is a collision-testing seam, not an alternative production
trust mechanism. `nil` selects the 30-second bound on a pairing waiting for
preceding writes; a custom duration lets tests bound that wait differently.
`defaults` is the store for the visibility choice and the `KnownPeer` cache.
`nil` gives the controller an empty suite of its own, so its visibility starts
`.off` and nothing it writes reaches `UserDefaults.standard` or another
controller; that suite is removed when the controller goes away. A suite the
caller passes stays the caller's to remove. This initializer reads the
visibility choice from that store, but does not restore the peer cache or
automatically bootstrap. It starts with no peers, no runtime confirmation and
`peerListState == .loading`. No Release initializer has this shape.

The declaration replaces the one-parameter `init(sessionManager:)` declaration.
A one-argument construction call still works through defaults; the exact old
initializer/function-reference arity is not retained. Consumers must not infer
full source compatibility from that construction-call compatibility.

### 8.4 Gateway manager state and errors

`MootProGateway.FederationSessionManager` is a public actor initialized with
`init(caller: any FederationDaemonCalling)`. Its public, privately set
`sessionState: MootProGateway.FederationSessionState` uses a `Sendable, Equatable`
enum with cases `idle`, `starting`, `active(peerPublicKey: Data)` and `ended`.
`starting` claims the start before the first daemon await, because actor
reentrancy must not admit a second start while the first reply is pending.

The public methods are:

```swift
public func startSession(peer: Data,
                         posture: MootProGateway.FederationPosture = .balanced,
                         scope: SyncManifest) async throws
public func endSession() async throws
public func reset() throws
public func registerPairedPeer(publicKey: Data, pairedAt: String) async throws
public func loadPairedPeers() async throws -> [(publicKey: Data, pairedAt: Date)]
public func removePairedPeer(publicKey: Data) async throws
```

`SyncManifest` is the `ConvergenceKit` manifest; its zone identifier is forwarded
as scope. Start requires `idle`: another start while `starting`, `active` or
`ended` throws `MootProGateway.FederationSessionError.sessionAlreadyActive`.
Only `.balanced` is functional. A successful start stores the returned opaque
token and enters `active`. A throwing start returns to `idle` and propagates the
caller error. The absence of a returned token does not prove that the daemon
opened no session: a lost start reply can leave no token with which to request
cleanup.

End requires `active` and a token; while `starting` it throws `noActiveSession`.
A failed end retains the active state and token. A confirmed end clears the
token and enters `ended`; `reset()` then enters `idle`. Reset is a no-op in
`idle` and throws `sessionAlreadyActive` in `starting` or `active`.

`MootProGateway.FederationSessionError: Error, Sendable, Equatable` exposes
`sessionAlreadyActive`, `noActiveSession`,
`postureUnavailable(MootProGateway.FederationPosture)` and `description: String`.
The gateway posture enum (`Sendable, Equatable`) has `balanced`, `open`,
`convenient`, `locked`, `inPerson` and `sealed`; all but `balanced` are refused.
These are distinct from the UI's posture and error types.

The peer methods forward to the caller and propagate its errors. Registration's
`pairedAt` argument is an ISO8601 timestamp string; loading returns dates.
A `Void` registration result and key-only removal provide no conditional write
generation identity or transactional rollback. The local manager does not
enforce a daemon peer-row count bound.

### 8.5 UI session admission and tracking

`MootProUI.FederationSessionManaging` is an `@MainActor`, `AnyObject` protocol
with these unchanged requirements:

```swift
var activeSession: MootProUI.FederationSession? { get }
func startSession(peer: KnownPeer, posture: MootProUI.FederationPosture) async throws
func endSession() async
```

The controller exposes the same public start/end signatures. It excludes a
pending start as well as an active UI session. Admission requires runtime
confirmation of the exact full key for the peer's id, not a fingerprint match
alone. Confirmation comes from this run's estate answer or accepted pairing,
subject to explicit Unpair precedence shared by controllers using the same
manager. The controller rechecks trust across awaits; a revocation or window
close while start is pending prevents publication of a UI session and requests
cleanup if a token was returned. Cached keys alone cannot pass admission.

`MootProUI.FederationSessionError: Error, Sendable` retains
`postureNotFunctionalInF1(MootProUI.FederationPosture)`, `sessionAlreadyActive`,
`peerNotVerified` and `sessionManagerUnavailable`. The last case also covers
manager start failures without exposing their underlying payload. These are
not the gateway's similarly named errors. The UI posture enum offers `open`,
`convenient`, `balanced`, `locked` and `inPerson`, with no `sealed` case; only
`balanced` is functional.

`MootProUI.FederationSession: Sendable` retains immutable `peer: KnownPeer`,
`posture: MootProUI.FederationPosture`, `startedAt: Date`, `expiresAt: Date` and
`whatsCrossing: String`, and this initializer:

```swift
public init(peer: KnownPeer, posture: FederationPosture, startedAt: Date = Date())
```

Constructing this tracking value does not open a channel. `expiresAt` is
`startedAt + 1800` seconds; the controller's scheduled cleanup attempts to end
the owned session then. Neither the tracking value nor its expiry proves the
daemon confirmed cleanup. A non-throwing UI `endSession()` clears the panel's
session after the attempt and reports an unconfirmed end through
`sessionEndIncomplete`; a nil `activeSession` is not proof access ended.

### 8.6 Public views, ownership and limits

`MootProUI.FederationPanelView.init()` and
`MootProUI.ContentView.init(model: AppModel)` retain their public signatures,
as do their `public var body: some View` properties. The production root retains
one controller per window across navigation. Actual `NSWindow` close invalidates
pending work and requests cleanup only for that window's owned session
generation. Navigation, backgrounding and panel disappearance are not session
close signals. The standalone public panel initializer creates a panel-owned
controller; it does not by itself promise the production root's window-close
hook.

Cancel never sends peer removal. It fences unfinished provisional confirmation
without revoking established confirmation, and callbacks from a stale pairing
origin do nothing. A later explicitly accepted pairing can confirm the peer.
Manager-scoped, full-key write generations protect newer accepted pairings from
older explicit Unpair cleanup across windows. A read is not a new accepted
registration: reading a row while removal overlaps does not supersede Unpair.

Session cleanup and expiry ownership outlive the controller. Overlapping ends
join the same owned cleanup, and an older generation cannot end a later session.
Reset follows only a confirmed end. Refused cleanup retains ownership and
session exclusion rather than letting another window take over; expiry makes
an attempt, not an automatic retry loop or a guarantee of eventual cleanup.

These fences and ownership records are process-local, not cross-process rollback,
and are not persisted across restart. An uncertain durable peer row can remain;
a lost start reply without a token or an unreachable daemon can leave access
unconfirmed. The GUI courier owns no estate engine, storage or writer authority.
The current production `MootProGateway.DarkFederationDaemonClient` throws
`DarkFederationDaemonClient.FederationDaemonError.daemonNotAvailable` on every call, and macOS identity
key delivery is not wired, so discovery and pairing fail closed. iOS has no
resident-daemon federation session UI. This contract claims neither a live
courier/key-delivery path nor live native-window, VoiceOver or contrast
validation.

## Matrix maintenance and embedded recovery

macOS uses the resident owner. iOS/iPadOS invoke native Swift GLK migration and
refresh through the embedded owner, without a CLI, macOS provider or subprocess.
Upgrade holds normal use until calibration preservation, legacy retirement,
regeneration and physical reclamation finish. Suspension or termination causes
an unfinished rebuild to restart; completed rebuilds retry only reclamation.
Physical compaction requires exclusive estate access. Ordinary recall never
launches compaction. There is no online migration handover requirement.
