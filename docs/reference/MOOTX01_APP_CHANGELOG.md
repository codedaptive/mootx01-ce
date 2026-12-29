# MOOTX01_APP changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from MOOTX01_APP_INTERFACE.md on 2026-11-12

### 3.0.0 -- 2026-11-08

Major: redefines share harvest admission. Adds §2.1, the share harvest
contract. Binary property lists pass an iterative structural gate, and cyclic,
too-deep (container height above 8) and unsupported binary inputs are skipped as
archives in both the URL and text passes. No Foundation property-list parser
runs on share bytes: the harvester reads admitted input itself at constant call
depth, so no input reaches Foundation's recursive text fallback. A reachable
ordered set or non-string dictionary key keeps the raw-bytes result, as
Foundation's binary builder did; full Foundation equivalence is not claimed.
Full-length legacy strings, MainActor provider ownership and the URL-first,
text-fallback order are unchanged.

### 2.0.0 -- 2026-11-01

Makes `PowerConditionSource.current()` asynchronous; callers through the protocol
must await it. Documents UIKit's main-actor sampling, unchanged synchronous
concrete macOS/fixed reads and eligibility snapshots, and the LAN server's
fail-closed rechecks and lifecycle ownership across suspension.

### 1.9.0 -- 2026-10-24

Adds §7, the managed server process lifecycle (`start`, `stop`, `send`, `isRunning`,
`LaunchError`) and the stop-during-verify behaviour of `DaemonController` (K-541).
§6: states that the newest hosted-estates refresh wins and that a listing with no
ready caller reads `notLoaded`. Statement of existing behavior; no signature changed.

### 1.8.1 -- 2026-10-24

§3: states the current transport of the app-hosted `MootLANServer`: plain HTTP with
a bearer token, behind its authority grant, on a trusted LAN only. Statement only;
no signature or behavior changed.

### 1.8.0 -- 2026-10-21

§6: adds the resident daemon hosted-estates listing. It names the authenticated
first-party method `mootx01/host/hosted-estates`, the reply and its six wire
fields, the default-first order, the unknown-value and whole-read failure rules,
and the Swift public surface that the Community and Pro app models expose.

### 1.7.0 -- 2026-10-21

§3: adds the `GatewayCallFailureDisposition.notSent` disposition for a call that
provably never left the app. The unavailable path of `RecoveringGatewayCaller` and
of the Community daemon connector's recovering caller returns it.
`GatewayCall.intentCallResult` maps it to `IntentCallResult.notSent`, which the
intent layer throws as `IntentToolError.notSent(String)`. Consumers that match
`IntentToolError` must handle `notSent` as well as `transportFailed`. A lost
connection or an ambiguous write still maps to `transportFailed`. The broad
`isTransportFailure` predicate still includes `.notSent`, so the widget refresh and
the retry and replay rules are unchanged. No wire change.

### 1.6.1 -- 2026-10-20

Three changelog lines name no private document. No interface change.

### 1.6.0 -- 2026-10-19

§3: names the public property `GatewayCall.intentCallResult` (MootGateway,
`MootCaller+MootToolCalling.swift`), the one mapping from a settled gateway call to
`IntentCallResult`. A transport or ambiguous call maps to
`IntentCallResult.transportFailure`. A success or a server refusal maps to a plain
result that keeps its text, structured body and error flag. The `MootToolCalling`
adapters call the property from `callTool`, so the widget refresh's recall inherits
it. The `AppModel.runIntent` capture path calls it directly. No change to
`IntentToolError` or to the wire.

### 1.5.0 -- 2026-10-19

§3: intent adapters (`MootCaller`, `MootBridge`, `RecoveringGatewayCaller`) report a
transport or ambiguous call as `IntentCallResult.transportFailure`. The intent layer
therefore throws `IntentToolError.transportFailed` where it previously threw
`IntentToolError.substrateRefused` for a lost connection. An unavailable recovering
caller is a transport failure. The first-party in-process caller keeps its failures as
refusals. Consumers that match `IntentToolError` must handle `transportFailed` for a
lost connection.

### 1.4.0 -- 2026-10-19

§2: the miner's caller is selected per platform by `GatewayRuntime.minerCaller()`.
On iOS and iPadOS it is `MootBridge.firstPartyToolCaller()`, which serves the
first-party provider through the embedded owner (R-44); the public grammar that
`bridge()` serves there is not used by the miner. The native discovery tuple is
corrected from 1.1.0 to 1.2.0 to match `FirstPartyProviderCatalog.contractVersion`.
Version aligned with the app specification (one number).

### 1.3.1 -- 2026-10-18

Version aligned with the app specification (one number). No interface change:
the recall widget's snapshot gate is specified in the SPEC.

### 1.3.0 -- 2026-10-15

Version aligned with the app specification (one number). No interface change:
the miners' first-party surface contract (R-41) is specified in the SPEC §5.

### 1.2.0 -- 2026-10-14

Corrected §2 to the code: the macOS caller is `RecoveringGatewayCaller` over
the authenticated `MootCaller`, obtained from `GatewayRuntime`; `MootBridge` is
the iOS/iPadOS embedded owner only; the Share and Widget extensions exchange
app-group data rather than using the client route. Version aligned with the
app specification at one number.

### 1.1.1 -- 2026-10-14

`relates_to` no longer names the app specification, which is maintainer-only and
not part of this directory. No contract change.

### 1.1.0 -- 2026-09-16

Define embedded matrix migration, interruption recovery and deferred physical reclamation.

## 4.0.0 -- 2026-11-12

- 2026-11-12 — agent-a101ce9c155c72b8f (R-350): federation comments name ProGatewayRuntime as the session manager source, and FederationSessionLease documents the lifecycle coordinator it holds. Comment lines only; no behaviour change.

## 5.0.0 -- 2026-11-12

- agent-a204386ccf68c8ce2: fix(Mootx01-App): AppModel and PortableServerController take an injected UserDefaults; the Quick Capture FAB yield is a model behaviour (R-349, R-350) (Changed: init init (apps/Mootx01-App/Sources/MootProUI/AppModel.swift), var onPowerOnly (apps/Mootx01-App/Sources/MootProUI/PortableServerController.swift), var serviceName (apps/Mootx01-App/Sources/MootProUI/PortableServerController.swift))

## 5.1.0 -- 2026-11-14

- 2026-11-14 — agent-a02be5804be32a0ca (S-522, S-527): the manager setup window appears in the Community and Pro engine panes, with the publish, dismiss and generation rules and the strings both presentations use.
- 2026-11-14 — mgr-lane-set-docs (no K or R id named; settled S-527 item 4): MOOT_MGR_SPEC's two Rust port-gap notes (the lane client, and the Rust client following the Rust daemon lane) cite the settled item that names that follow-up; wording only, and no behaviour or INTERFACE section changes.

## 6.0.0 -- 2026-11-17

- 2026-11-17 — agent-a6ffbd17e5a65db64 (no K or R id): Mootx01-App pins the Community contract identity to 1.2.0 and the new fixture digest (the folder keeps its community-1.1 name), and its two contract-identity tests move from the unit group to the integration group as rit_ tests, because they read apps/mootx01/Contracts from disk and cross into the daemon's contract. Test code and one identity constant; no production behaviour changes.

## 7.0.0 -- 2026-11-18

- 2026-11-18 — agent-a486c8b3d79c57e6c (S-634, R-363): the Community review session and partial outcome carry skippedCount, shown as a count with a VoiceOver label; a partiallyApplied reply refuses an empty-string kept id and accepts an empty kept array; ever-accepted and above-unlock refusals read as human sentences; INTERFACE 6.2 records the Community 1.2 review values.

## 7.1.0 -- 2026-11-19

- 2026-11-18 — agent-a20484c58ee002b9d (S-619; no K id): embedded Review Center actions (retire a fact, accept or reject a proposed tunnel, confirm a memory) route through the bridge's first-party provider entry when the app's caller is the embedded MootBridge (ReviewActionRoute), so the owner session reviews as the trusted user and Accept activates the link; the daemon route is unchanged; the INTERFACE paragraph names the routing.

## 8.0.0 -- 2026-11-21

- 2026-11-20 — agent-ac0d2a88b3fd9c9e1 (no K or R id): the LAN request parse finds the header colon and the request-line spaces by Unicode scalar, so a combining mark after either stays in the value or target and cannot merge with the separator to hide a Content-Length in that position; a leading-zero Content-Length is read as decimal (010 is ten bytes); the parse doc and the listener interface state the request-head conditions under which the 400 applies.
- agent-afa1958577148c670: agent-afa1958577148c670 (Changed: func parse (apps/Mootx01-App/Sources/MootGateway/LANServer/LANRequestGate.swift); Added: struct ParseRefusal (apps/Mootx01-App/Sources/MootGateway/LANServer/LANRequestGate+ParseRefusal.swift), let invalidContentLength (apps/Mootx01-App/Sources/MootGateway/LANServer/LANRequestGate+ParseRefusal.swift))
- 2026-11-20 — agent-ace5029be49537088 (Mootx01-App): the app's LAN listener now refuses over-cap request heads and bodies, Transfer-Encoding, invalid header field names and repeated Authorization, before the bearer check. An over-cap head closes the connection without an answer; an oversized body declaration answers 413 before the body is read. INTERFACE states the limits.

## 8.1.0 -- 2026-11-21

- 2026-11-20 — agent-aad2772128e22d111 (Mootx01-App): the app's miner runs through a caller that admits only the five tools the miner calls and refuses every other tool, review and verdict tools included, before any estate call. A refused call is a refusal result, not a throw. The INTERFACE and the app's AGENTS list the wrapper.

## 8.2.0 -- 2026-11-22

- 2026-11-21 — agent-ad3c4cb797ddd6b19 (Mootx01-App, S-643): on iOS and iPadOS the App Intents route their memory mutations through the embedded bridge's first-party entry, so device-authenticated accept and confirm run as the trusted user; the other five mutations keep the session's first-party identity. Batch curation tests move to the integration group and cover accept, confirm and filed confirmation; the intent caller and the embedded proposal review get integration tests. No change on macOS.

## 9.0.0 -- 2026-11-28

- uwnnsqpunrmoolvxlqrrspltytwvkvoo: Mootx01-App: LAN gateway adopts LoopbackHTTP's header-line rules (S-689) and refuses a bare CR or LF in the head; attach refuses a non-estate file; late withdrawal keeps unpairIncomplete; intent registrar injected; ManagedServer failed-write fix; CE export entry
- xsyrrolutwuupznupkoxvlnoznswwxkx: Mootx01-App: LAN gateway uses LoopbackHTTP's Content-Length parse (S-688); managed server pipes are close-on-exec and closed when each launch ends; lexicon cite
- lwtsuksrlxppzlkrpszrvsuwwswpnntt: Mootx01-App: LAN gate answers 400 to unparseable complete heads and bounds bytes after the head; ManagedServer pipe-end test pins identity
- tswpyykwsskpsvmvtpzvtlxuorxmlxut: Mootx01-App (set drain-wait-retry): Community contract 1.3.0 (destination-exists, no Replace in the export panel), and the LAN gate moves onto LoopbackHTTP's parseHeadThrowing and bareLineBreak with LANRequestGate+FieldRefusal.swift retired.
- ssoswrwzvuzunrnrpnlxowpklmvotyol: Mootx01-App: the attended grant mint reads the installation root through AriaMcpKit's DataProtectionKeychainRootProvider.installationRoot(), with no hand-rolled keychain query, and any thrown error is refused as installationRootUnavailable.

## 9.1.0 -- 2026-12-09

- vsxlwopnwzlmmonvrztttzkzmxwlzxrz: land vsxlwopnwzlmmonvrztttzkzmxwlzxrz (zone/Mootx01-App)
- xlyltquyutrlqrpxuypquyzxpsxnzzqp: land xlyltquyutrlqrpxuypquyzxpsxnzzqp (zone/Mootx01-App)

## 10.0.0 -- 2026-12-14

- qoolpovtmtlqlxylxuqxqppowuxzmmku: land qoolpovtmtlqlxylxuqxqppowuxzmmku (Mootx01-App)
- mtrwquxouotpkwvzptxpmrrkwsykzlpx: land mtrwquxouotpkwvzptxpmrrkwsykzlpx (Mootx01-App)
- kqonknoxsuvkrpntorslkzxrlwzvzznp: land kqonknoxsuvkrpntorslkzxrlwzvzznp (Mootx01-App)
- ptvvkrnvvvrmozxsqqqrntqzlultloww: Mootx01-App: refusals keep their structured body; a lost connection on iOS reads as a transport failure

## 10.0.1 -- 2026-12-24

- yzmpotroummqtmoyrqvulnrzzpvwqsrq: land yzmpotroummqtmoyrqvulnrzzpvwqsrq (Mootx01-App)

## 10.0.2 -- 2026-12-24

- sxryqlsmysmlumuuormmlrqtmvyxwmsk: land sxryqlsmysmlumuuormmlrqtmvyxwmsk (Mootx01-App)

## 11.0.0 -- 2026-12-28

- konzouuzqwpklwwottvzzvqmnszxokoy: land konzouuzqwpklwwottvzzvqmnszxokoy (orc)
- pzvssnvtsqzlvxssqwvkkyoyonqvttps: land pzvssnvtsqzlvxssqwvkkyoyonqvttps (Mootx01-App)

## 11.0.1 -- 2026-12-28

- nmsyykmzyynolloukzvkzwoxxlmslqlo: land nmsyykmzyynolloukzvkzwoxxlmslqlo (Mootx01-App)
