---
title: MootIntentKit Interface
version: 3.1.0
status: active
date: 2026-12-14
description: "Public API surface of MootIntentKit: the MootIntentCore library in full."
spec_type: kit
authors: MOOTx01 maintainers
package: MootIntentKit
languages: [swift]
relates_to:
  - MOOTINTENTKIT_SPEC.md  (the contract this interface implements)
  - ARIA_MCP_INTERFACE.md  (the tool surface every call reaches)
purpose: |
  Public API surface of MootIntentKit, whose one library is MootIntentCore:
  the MootToolCalling seam, IntentCallResult and its failure origin, structured recall,
  IntentRuntimeBridge, MootURLRouter, CaptureSink and CaptureSubject,
  ShareInboxSpool, WidgetSnapshot and its store, and HeavyVerbCore. Swift
  only; the companion SPEC carries the behavioral contracts (I-1…I-14,
  B-1…B-8, C-1…C-7).
---

# MootIntentKit Interface

## § 1: Package layout

One Swift package, `MootIntentKit`, manifest
`packages/apple/MootIntentKit/Package.swift` (swift-tools-version 6.2).

**Platforms:** `.macOS("27.0")`; no iOS platform.

**Products and targets.** One library product and two test targets.

| Product / target | Kind | Path | Dependencies |
|---|---|---|---|
| `MootIntentCore` | library | `packages/apple/MootIntentKit/Sources/MootIntentCore` | `MootProductIdentity`, `AriaMCP` (AriaMcpKit), `ServingLib`, `LocusKit`, `QueueKit`, `SubstrateTypes` |
| `MootIntentCoreTests` | test | `packages/apple/MootIntentKit/Tests/MootIntentCoreTests` | `MootIntentCore`, `AriaMCP`, `ServingLib` |
| `MootIntentKitIntegrationTests` | test (integration group) | `packages/apple/MootIntentKit/Tests/Integration/MootIntentKitIntegrationTests` | `MootIntentCore`, `QueueKit`, `SubstrateTypes` |

**MootIntentCore files:**

| File | Contents |
|---|---|
| `MootToolCalling.swift` | `MootToolCalling`, `IntentCallFailureOrigin`, `IntentCallResult`, `recallDrawers`, `recallDrawersThrowingTransport`, `RecalledDrawer`, `StructuredRecallResults`, `IntentToolError` |
| `IntentRuntimeBridge.swift` | `IntentRuntimeBridge`, `IntentRuntimeError` |
| `MootURLRouter.swift` | `MootURLRouter` |
| `ExportGate.swift` | `ExportGate` |
| `CaptureSink.swift` | `CaptureSink`, `CaptureSink.SharedItem` |
| `CaptureSubject.swift` | `CaptureSubject` |
| `ShareInboxSpool.swift` | `ShareInboxSpool`, `ShareInboxSpool.DrainOutcome` |
| `ShareInboxSpool+SpoolError.swift` | `ShareInboxSpool.SpoolError` |
| `WidgetSnapshotStore.swift` | `WidgetSnapshot`, `WidgetSnapshotStore` |
| `HeavyVerbCore.swift` | `DrainSnapshot`, `HeavyVerbCore` |

Imports used by the core: `Foundation`, `AriaMCP`, `ServingLib`, `LocusKit`,
`MootProductIdentity`, `QueueKit`, `SubstrateTypes`. The manifest declares
each of these modules, so every import resolves to a direct dependency. The
macOS 27 floor is the highest floor among them (SPEC § 3).

## § 2: Public types

### `MootToolCalling` (protocol)

```swift
public protocol MootToolCalling: Actor, Sendable {
    func callTool(_ name: String, arguments: [String: JSONValue]) async -> IntentCallResult
}
```

The only seam to the substrate (SPEC I-1, B-1). Conformances are actors and
live in the host app or in test infrastructure.

### `IntentCallFailureOrigin`

```swift
/// Which side of the seam an error result came from.
public enum IntentCallFailureOrigin: Sendable, Equatable {
    case substrate   // the substrate or the ARIA surface answered and refused
    case transport   // no answer arrived: connection lost, timed out, or the outcome is unknown
    case notSent     // the call provably never left the app; nothing happened
}
```

### `IntentCallResult`

```swift
public struct IntentCallResult: Sendable {
    public let text: String
    public let structured: JSONValue?
    public let isError: Bool
    /// Read only when isError is true. Defaults to .substrate.
    public let failureOrigin: IntentCallFailureOrigin
    public init(text: String, structured: JSONValue? = nil, isError: Bool,
                failureOrigin: IntentCallFailureOrigin = .substrate)
    /// An error result marked transport.
    public static func transportFailure(_ text: String) -> IntentCallResult
    /// An error result marked notSent: the call provably never left the app.
    public static func notSent(_ text: String) -> IntentCallResult
    /// isError && (failureOrigin == .transport || failureOrigin == .notSent)
    public var isTransportFailure: Bool { get }
    /// isError && failureOrigin == .notSent
    public var isNotSent: Bool { get }
    /// isError && failureOrigin == .substrate
    public var isRefusal: Bool { get }
    /// No-op when !isError. Throws IntentToolError.substrateRefused(text) when
    /// isRefusal, IntentToolError.transportFailed(text) when failureOrigin is
    /// .transport, IntentToolError.notSent(text) when isNotSent.
    public func throwIfFailed() throws
}
```

`text` is the concatenated text blocks; `structured` is the response's
`structuredContent`, verbatim, or nil; `isError` reports an error result.
`failureOrigin` says which kind of error result it is (refusal, transport failure
or not-sent) and is read only when
`isError` is true. Every existing `IntentCallResult(text:structured:isError:)`
call compiles unchanged, and an error result with no transport marking is a
refusal.

### `RecalledDrawer`

```swift
public struct RecalledDrawer: Sendable, Equatable, Identifiable {
    public let id: String
    public let subject: String?
    public let bestSpan: String?
    public let room: String?
    public let content: String?
    public init(id: String, subject: String? = nil, bestSpan: String? = nil,
                room: String? = nil, content: String? = nil)
    public var excerpt: String { get }   // content ?? bestSpan ?? subject ?? ""
}
```

One admissible structured recall row: a plain value type.

| Field | Source key in the v2 row |
|---|---|
| `id` | `memory_id` |
| `subject` | `subject` |
| `bestSpan` | `excerpt` |
| `room` | `placement.room` (memory-get depth `full` only) |
| `content` | `content` (memory-get depths only) |

### `StructuredRecallResults`

```swift
public enum StructuredRecallResults {
    public static func drawers(from structured: JSONValue?) -> [RecalledDrawer]
}
```

Reads `data.results`, else `data.memories`; drops rows per SPEC I-4.

### `IntentToolError`

```swift
public enum IntentToolError: Error, CustomLocalizedStringResourceConvertible {
    case substrateRefused(String)   // "The MOOT refused the operation: \(why)"
    case transportFailed(String)    // "The MOOT could not be reached: \(why)"
    case notSent(String)            // "The MOOT could not be reached, so nothing was sent: \(why)"
    public var localizedStringResource: LocalizedStringResource { get }
}
```

`substrateRefused` is a refusal by the substrate or the ARIA surface.
`transportFailed` is a transport failure: no answer arrived. `notSent` is a call
that never left the app. All three are thrown by
`IntentCallResult.throwIfFailed()`, which the throwing helpers call. The readers that
branch on `isTransportFailure` throw `transportFailed` for a not-sent failure too.

### `IntentRuntimeBridge`

```swift
public final class IntentRuntimeBridge: @unchecked Sendable {
    public static let shared: IntentRuntimeBridge
    public typealias Provider = @Sendable () async throws -> any MootToolCalling
    public init()
}
```

Lock-protected, process-wide fallback caller for callers that are not
handed a `MootToolCalling` when they are constructed (SPEC B-3). Methods in § 3.

### `IntentRuntimeError`

```swift
public enum IntentRuntimeError: Error, CustomStringConvertible {
    case noBridgeRegistered
    public var description: String { get }
}
```

### `MootURLRouter`

```swift
public struct MootURLRouter: Sendable {
    public static let scheme: String   // "mootx01"
    public static let host: String     // "x-callback-url"
    public static let maximumLimit = 50   // the clamp ceiling for `limit` over x-callback-url
    public init(permittedCallbackSchemes: Set<String> = [])

    public enum Outcome: Sendable, Equatable {
        case routed(returnURL: URL?, resultText: String, isError: Bool)
        case notHandled(reason: String)
    }
}
```

Private configuration (not API, listed for review): `allowedVerbs =
["recall"]`; `mutatingVerbs = ["capture", "reanchor"]` (named only for the
rejection: `.notHandled`, whose reason states that the verb mutates the
estate and is not permitted over x-callback-url); `verbToTool = ["recall": "moot_memory_search"]`.

### `ExportGate`

```swift
public enum ExportGate {
    public static func scoped(_ arguments: [String: JSONValue]) -> [String: JSONValue]
}
```

The one definition of the export gate on public surfaces. The x-callback-url
router and `recallDrawers(publicOnly: true)` both apply it through `scoped(_:)`,
so the exportable filter is spelled in one place. `JSONValue` is from `ServingLib`.

### `CaptureSink` and `CaptureSink.SharedItem`

```swift
public struct CaptureSink: Sendable {
    public init()

    public struct SharedItem: Sendable, Codable {
        public let text: String
        public let location: String
        public let subject: String?
        public init(text: String, location: String = "shared", subject: String? = nil)
    }
}
```

`SharedItem` is the spool payload. Its synthesized `Codable` keys are
`text`, `location` and `subject`; a payload without `subject` decodes with
`subject == nil`.

### `CaptureSubject`

```swift
public enum CaptureSubject {
    public static let maxLength: Int   // 120
}
```

Functions in § 3. Private tuning: sentence terminators `.`, `!`, `?`;
minimum leading-sentence length 12.

### `ShareInboxSpool`

```swift
public struct ShareInboxSpool: Sendable {
    public let directory: URL
    public static let appGroupID: String   // MootProductIdentity.Apple.appGroup
    public init(directory: URL) throws

    public struct DrainOutcome: Sendable, Equatable {
        public let captured: Int
        public let remaining: Int
    }

    public enum SpoolError: Error, CustomStringConvertible {
        case groupContainerUnavailable(String)
        case shareNotStamped(HLCError)
        public var description: String { get }
    }
}
```

Backed by QueueKit's `FilesystemBackend` with an `HLCGenerator(nodeID: 0)`;
one stream, `share-inbox`. The production root is
`<app-group container>/ShareInbox`.

### `WidgetSnapshot`

```swift
public struct WidgetSnapshot: Codable, Sendable, Equatable {
    public struct Entry: Codable, Sendable, Equatable, Identifiable {
        public let id: String
        public let content: String
        public let room: String
        public init(id: String, content: String, room: String)
    }
    public let entries: [Entry]
    public let updatedAt: Date
    public init(entries: [Entry], updatedAt: Date)
}
```

On-disk JSON keys: `entries` (each `id`, `content`, `room`) and `updatedAt`
(ISO 8601 text).

### `WidgetSnapshotStore`

```swift
public struct WidgetSnapshotStore: Sendable {
    public let fileURL: URL      // <directory>/WidgetSnapshot.json
    public init(directory: URL) throws
}
```

The production directory is `<app-group container>/WidgetProjection`.

### `DrainSnapshot`

```swift
public struct DrainSnapshot: Sendable, Equatable {
    public let name: String
    public let isDraining: Bool
    public let pending: Int
    public init(name: String, isDraining: Bool, pending: Int)
}
```

### `HeavyVerbCore`

```swift
public enum HeavyVerbCore { }
```

A namespace of static functions; see § 3.

## § 3: Public functions

### Seam extension

```swift
extension MootToolCalling {
    public func recallDrawers(query: String, publicOnly: Bool = false,
                              limit: Int = 20) async -> [RecalledDrawer]
    public func recallDrawersThrowingTransport(query: String, publicOnly: Bool = false,
                                               limit: Int = 20) async throws -> [RecalledDrawer]
}
```

| Case | Tool | Arguments |
|---|---|---|
| query empty after trim, `publicOnly == false` | `moot_memory_list` | `wing: defaultWingName` (`"Agentic Memory"`), `limit` (integer) |
| query empty after trim, `publicOnly == true` | `moot_memory_list` | `wing: defaultWingName` (`"Agentic Memory"`), `limit` (integer), `filter: "exportable"` |
| non-empty query | `moot_memory_search` | `query`, `limit` (integer), `filter: "exportable"` when `publicOnly` |

`recallDrawers` answers `[]` on an error result of any kind, including a list
`limit` above 200, which the list tool refuses. `recallDrawersThrowingTransport`
makes the same calls and decodes the same rows. It answers `[]` on a refusal and
throws `IntentToolError.transportFailed` on a transport or not-sent failure.

### `IntentRuntimeBridge`

```swift
public func register(_ caller: any MootToolCalling)          // first wins
public func registerProvider(_ provider: @escaping Provider)  // first wins
public func invalidate(_ caller: any MootToolCalling)         // identity-checked
public func bridge() async throws -> any MootToolCalling      // throws noBridgeRegistered
```

### `MootURLRouter`

```swift
public func route(_ url: URL, using caller: any MootToolCalling) async -> Outcome
```

Forwards only the query items `query`, `wing` and `limit`; `x-` callback
parameters are never forwarded. Any other non-`x-` item returns `.notHandled`
before the tool call, so a URL cannot supply `filter`. `limit` must parse as an integer of at
least 1 and is clamped to `MootURLRouter.maximumLimit` (50); a value that fails either check returns
`.notHandled`. The search call is `moot_memory_search` with `query`, `wing`
when given, `limit` as an integer, and `filter` set to `"exportable"` last.
Returns `.notHandled` for a wrong scheme or host, a mutating verb (`capture`,
`reanchor`), or any verb outside `["recall"]`. The return URL appends a
`result` query item that lists only admissible rows, and exists only for a
permitted callback scheme.

### `ExportGate`

```swift
public static func scoped(_ arguments: [String: JSONValue]) -> [String: JSONValue]
```

Returns `arguments` with `filter` set to `"exportable"`. A `filter` already
present is replaced, never kept. Every other argument is returned unchanged.

### `CaptureSink`

```swift
public func capture(_ item: SharedItem, using caller: any MootToolCalling) async throws -> String
```

Calls `moot_file_memory` with `content` (`item.text`), `subject`
(`CaptureSubject.resolve(supplied: item.subject, body: item.text)`) and
`location` (`item.location`). Throws `IntentToolError.substrateRefused` on a
refusal, `IntentToolError.transportFailed` on a transport failure and
`IntentToolError.notSent` on a not-sent failure, through
`IntentCallResult.throwIfFailed()`.

### `CaptureSubject`

```swift
public static func derive(fromBody body: String) -> String
public static func normalize(_ subject: String) -> String
public static func resolve(supplied: String?, body: String) -> String
```

### `ShareInboxSpool`

```swift
public static func groupSpool() throws -> ShareInboxSpool
public func enqueue(_ item: CaptureSink.SharedItem) async throws
public func drain(using caller: any MootToolCalling) async -> DrainOutcome
```

`enqueue(_:)` throws `SpoolError.shareNotStamped` when the HLC generator
refuses the stamp, QueueKit's `QueueError.backendUnavailable` when the newest
pending stamp cannot be read, and a `POSIXError` when the spool directory
cannot be opened or locked; in each case nothing is spooled.

### `WidgetSnapshot` and `WidgetSnapshotStore`

```swift
public static func from(drawers: [RecalledDrawer], updatedAt: Date) -> WidgetSnapshot
public static func groupStore() throws -> WidgetSnapshotStore
public func write(_ snapshot: WidgetSnapshot) throws
public func read() -> WidgetSnapshot?
```

`from` sets each entry's `room` to the drawer's `room` or `""`; search and
list rows carry no `placement.room`, so it is `""` today (SPEC B-7, open
defect).

### `HeavyVerbCore`

```swift
public static func startReindex(caller: any MootToolCalling) async throws -> String
public static func importPalace(path: String, background: Bool,
                                caller: any MootToolCalling) async throws -> String
public static func importVault(path: String, background: Bool,
                               caller: any MootToolCalling) async throws -> String
public static func dream(caller: any MootToolCalling) async throws -> String
public static func drainSnapshots(caller: any MootToolCalling) async -> [DrainSnapshot]
public static func parseDrainStatus(_ structured: JSONValue?) -> [DrainSnapshot]
public static func outstandingWork(_ snapshots: [DrainSnapshot]) -> Int
```

| Function | Tool | Arguments |
|---|---|---|
| `startReindex` | `moot_reindex` | none |
| `importPalace` | `moot_palace_import` | `palace_path`, `mode` (`"background"` / `"foreground"`) |
| `importVault` | `moot_vault_import` | `vaultPath`, `mode` (`"background"` / `"foreground"`) |
| `dream` | `moot_dream` | none |
| `drainSnapshots` | `moot_drain_status` | none |

Contract for `drainSnapshots` (SPEC B-8): lanes come from the structured
`data.drains[]` entries, never from the text, whose block is one compact
completion line. `parseDrainStatus(_:)` reads that array from a structured
result. Each lane needs a string `name`, a `state` of `"draining"` or
`"idle"`, and an integer `pending` of at least 0; a lane that fails any check
is skipped. A refused, transport-failed or not-sent call answers `[]`; the feed does not throw for
any kind, and the verb call that started the work throws its own error. `outstandingWork` counts
only the `corpus_encode` lane: it sums that lane's `pending`, counting a
draining `corpus_encode` with nothing pending as 1. The allow-list is the
private constant `gatingDrainLanes`, which is not part of the public surface.
Every other lane contributes 0 whatever its state or `pending`, including a
lane name the kit does not know, and each such lane stays listed in the feed.
`moot_dream` queues no `corpus_encode` work; the `dreaming` lane it drains and
the one `subject_backfill` batch it may run do not gate. Its Progress
therefore counts only `corpus_encode` work already pending from other sources,
and with that lane idle the intent finishes when the call returns.

### Tool catalog references

Every tool name and key above is defined in AriaMcpKit's selected v2
catalog, `packages/kits/AriaMcpKit/Sources/AriaMCP/AriaV2SelectedCatalog.swift`:

| Tool | Keys this package sends | Catalog constraint | Request type |
|---|---|---|---|
| `moot_file_memory` | `content`, `subject`, `location` | required `content`, `subject`, `location` | catalog descriptor |
| `moot_memory_search` | `query`, `limit`, `filter` | exactly one of `query`/`near`; `limit` integer 1…500, default 20; `filter` enum includes `exportable` | `AriaV2MemoryOperations.swift` |
| `moot_memory_list` | `wing`, `limit`, `filter` | required `wing`; `limit` integer 1…200; `filter` enum `missing_subject` or `exportable`, where `exportable` admits Public drawers only and rows keep the unfiltered shape; `exportable` is sent only for a public-only empty-query recall | `AriaV2MemoryList.swift` (`AriaV2MemoryListRequest.toolName`) |
| `moot_reindex` | none | optional `scope`, `wing_id`, `lanes` | `AriaV2DataMobility.swift` |
| `moot_palace_import` | `palace_path`, `mode` | required `palace_path`; `mode` `foreground` / `background` (`AriaV2DataMobilityRequest.ImportMode`); vault capability | `AriaV2DataMobility.swift` |
| `moot_vault_import` | `vaultPath`, `mode` | required `vaultPath`; `mode` string; vault capability | `AriaV2DataMobility.swift` |
| `moot_dream` | none | optional `estate_id`, `now`, `associates` | `AriaV2Dream.swift` (`AriaV2Dream.toolName`) |
| `moot_drain_status` | none | optional `estate_id`; data `drains[]` of `name`, `state`, `pending`, optional `detail`, `rejected` | `AriaV2EstateDiagnostics.swift` |

The full argument schema of each tool, including keys this package does not
send, is the catalog descriptor's (`ARIA_MCP_SPEC.md`).

## § 4: Errors

| Type | Case | Thrown by |
|---|---|---|
| `IntentToolError` | `substrateRefused(String)` | `CaptureSink.capture`, `HeavyVerbCore.startReindex` / `importPalace` / `importVault` / `dream`, on a refusal |
| `IntentToolError` | `transportFailed(String)` | the same throwing helpers, on a transport failure; `recallDrawersThrowingTransport` |
| `IntentToolError` | `notSent(String)` | `CaptureSink.capture`, `HeavyVerbCore.startReindex` / `importPalace` / `importVault` / `dream`, on a not-sent failure |
| `IntentRuntimeError` | `noBridgeRegistered` | `IntentRuntimeBridge.bridge()` |
| `ShareInboxSpool.SpoolError` | `groupContainerUnavailable(String)` | `ShareInboxSpool.groupSpool()`, `WidgetSnapshotStore.groupStore()` |
| `ShareInboxSpool.SpoolError` | `shareNotStamped(HLCError)` | `ShareInboxSpool.enqueue(_:)`, when the HLC generator refuses the stamp |

`ShareInboxSpool.init` / `enqueue` and `WidgetSnapshotStore.init` / `write`
propagate QueueKit, `FileManager` and `JSONEncoder` errors unchanged;
`enqueue` wraps the HLC generator's error in `shareNotStamped`. A failed read
of the newest pending stamp reaches the caller of `enqueue` as QueueKit's
`backendUnavailable` and spools nothing; a failed open or flock of the spool
directory surfaces as a `POSIXError`.
`bridge()` propagates a provider's error. `recallDrawers`,
`drainSnapshots`, `read()` and `drain(using:)` do not throw.
`recallDrawersThrowingTransport` throws `transportFailed`, for a transport or not-sent failure, and nothing else.

## § 5: Test entry points

Command: `make test-one DIR=packages/apple/MootIntentKit` from the
repository root. It runs `MootIntentCoreTests`; `MootIntentKitIntegrationTests`
(three spool stamp-ordering tests) runs in the integration group (`GROUP=integration`).

**`MootIntentCoreTests`** (`packages/apple/MootIntentKit/Tests/MootIntentCoreTests`),
no estate:

- subject normalization and the bounded derived fallback;
- structured recall admitting rows with their own text and rejecting
  opaque id-only rows;
- widget snapshot round-trip through the projection store.

## § 6: Examples

Host wiring at launch:

```swift
IntentRuntimeBridge.shared.registerProvider {
    try await openDurableCaller()          // the host's MootToolCalling actor
}
```

Public-only recall for the widget:

```swift
let caller = try await IntentRuntimeBridge.shared.bridge()
let drawers = await caller.recallDrawers(query: "harbour ferry", publicOnly: true, limit: 10)
try WidgetSnapshotStore.groupStore()
    .write(WidgetSnapshot.from(drawers: drawers, updatedAt: now))
```

Share Extension and host:

```swift
// Extension process: never opens the estate.
try await ShareInboxSpool.groupSpool()
    .enqueue(.init(text: sharedText, subject: pageTitle))

// Host process: drains into the estate.
let outcome = await ShareInboxSpool.groupSpool().drain(using: caller)
```

x-callback-url:

```swift
let router = MootURLRouter(permittedCallbackSchemes: ["myapp"])
// mootx01://x-callback-url/recall?query=ferry&x-success=myapp://done
switch await router.route(url, using: caller) {
case .routed(let returnURL, _, _): if let returnURL { open(returnURL) }
case .notHandled(let reason): log(reason)
}
```

## § 7: Swift/Rust Concordance

None. MootIntentKit is Swift only: an Apple-system surface above the parity
line, with no Rust port and no shared test vectors. Every type in § 2 is
Swift-only by design.

The tool surface it calls is the parity-bearing part: tool names, argument
keys, privacy gates and result envelopes are conformance-gated across the
Swift and Rust ports inside AriaMcpKit. Any key in § 3 must exist in that
catalog (SPEC C-2).
