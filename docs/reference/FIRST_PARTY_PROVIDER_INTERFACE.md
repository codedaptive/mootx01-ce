---
title: FirstPartyProvider Interface
version: 1.14.1
status: accepted-1.1-target
date: 2026-12-09
description: Wire and catalog interface for the authenticated native ARIA provider.
spec_type: protocol
authors: MOOTx01 maintainers
relates_to:
  - FIRST_PARTY_PROVIDER_SPEC.md
  - ARIA_MCP_INTERFACE.md
  - ../../packages/kits/AriaMcpKit/Tests/Conformance/first_party_provider_v1_vectors.json
---

# FirstPartyProvider Interface

## 1. Discovery

`FirstPartyProviderCatalog` in
`packages/kits/AriaMcpKit/Sources/AriaMCP/FirstPartyProviderCatalog.swift`
is the executable catalog authority. Its discovery record has this exact
shape:

```json
{
  "provider": "FirstPartyProvider",
  "contract_version": "1.3.0",
  "aria_supported_version": "v2",
  "capabilities": ["memory.capture", "memory.read", "memory.mutate", "memory.connect", "connection.read", "fact.capture", "fact.read", "fact.review", "fact.retire", "journal.read", "recall.precise", "cognition.review", "estate.inspect"],
  "capability_digest": "071b40ea4ca8c4f2df722d102e41ee643bc6c26a3bcdbb2b0a326a42f17c4e47"
}
```

`aria_supported_version` is mandatory discovery data. The record is additive
first-party metadata at the exact authenticated initialization path
`result.serverInfo.first_party_provider`; it does not widen the frozen
Community identity response.

## 2. JSON-RPC compatibility

The authenticated endpoint is exactly `POST /mcp/first-party` and continues to
receive JSON-RPC 2.0. It preserves the existing MCP methods and parameter
grammar:

```json
{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}
```

```json
{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"moot_file_memory","first_party_provider":{"contract_version":"1.3.0","aria_supported_version":"v2","capability_digest":"<value from initialize>"},"arguments":{"content":"The lake path is on the north side.","subject":"Lake path","location":"field notes"}}}
```

The stable-provider portion of `tools/list` projects exactly the fixed catalog
descriptors. The authenticated endpoint adds its separately governed Community
portion as described below. A stable `tools/call` accepts the name and argument
object shown above, then invokes the typed ARIA operation with caller, estate,
and policy supplied by the authenticated composition root.

### Authenticated namespace composition

The authenticated endpoint exposes two independent namespaces in one
`tools/list` response: the 28 `FirstPartyProvider` operations listed here and
the frozen 35-operation `moot_community_*` Community contract. A stable name
is dispatched only to this provider; a Community name is dispatched only to
the Community coordinator. Neither namespace falls through to the public MCP
dispatcher, and the ordinary public endpoint exposes neither namespace.

A Community call receives the caller's real unlock (see changelog 1.5.0; LOCUSKIT_SPEC
§ B-8c): `CommunityToolHandler.dispatch(name:arguments:recallPolicy:)` is
handed the verified call context's `FirstPartyRecallPolicy` restricted by the
daemon's Community `FirstPartyRecallPolicyAuthority` (below; a stable-provider
call is restricted by its own authority in the same way, and so is an
in-process owner call, see In-process owner entry below). It is never read
from the request arguments. A restricted session
(`restrictsRecallToExportable`) carries `.elevated` and exportable-only. The
Community review lists and tombstones only within it (ARIA_MCP_SPEC § 12.4).

The Community grant authority (see changelog 1.6.0). The dispatcher holds two
authorities: `communityRecallPolicyAuthority` for Community calls and
`firstPartyRecallPolicyAuthority` for stable-provider calls. Unless a
composition passes one, the Community authority reads the live sensitivity
unlock grant in the dispatcher's own ledger: the ledger `POST /api/control/unlock` writes (`mootx01 unlock
private|secret`), `POST /api/control/lock` clears and `GET
/api/control/grants` reports, on the same server. A live `secret` grant gives
`.secret`, a live `restricted` grant `.restricted`, none `.elevated`; the
grant is read at each call, so the first call after expiry is back at
`.elevated`. The community daemon composes this default, so its control
endpoints now grant, lock and report instead of answering 404, a no-op and
null. The merge (`FirstPartyRecallPolicy.restricted(by:)`): an unrestricted
owner session takes the authority's sensitivity; a restricted session takes
the lower of its `.elevated` cap and the authority's, so no grant lifts it;
exportability is exportable-only when either side requires it. The
stable-provider authority keeps its `FirstPartyNoGrantRecallPolicyAuthority`
default, so the unlock grant does not reach provider operations: the provider
closes aggregate reads under any policy other than the no-grant one, and its
filings carry no grant floor. The community-only initializer gains the
optional `communityRecallPolicyAuthority:` parameter (nil = the unlock-grant
default); with no live grant that default answers `.elevated`, any
exportability, as before.

The `initialize` result retains its existing `serverInfo` identity fields. The
provider discovery record is returned as
`serverInfo.first_party_provider`, with exactly the five fields in §1. Every
stable-provider `tools/call` must include a `first_party_provider` object with
exactly `contract_version`, `aria_supported_version`, and `capability_digest`,
matching that discovery record. A mismatch or omission is rejected before
provider dispatch and performs no estate mutation. This requirement applies
only to the 28 stable names: existing Community and public MCP clients retain
their prior `tools/call` grammar.

The provider additionally admits three older compatibility tuples, each for calls
using that contract's original argument grammar:

- `contract_version: 1.0.0`, ARIA `v2`, digest
  `88d682d7dd74754040b9a6ae5c81c9ddabcb830ee1fc0d0891e573edbebbfde7`.
- `contract_version: 1.1.0`, ARIA `v2`, digest
  `3cb6f168d86fc2c1dc0f5384f1ac5972c8c16d49ff08b32a862abaaab2d3a77e`.
- `contract_version: 1.2.0`, ARIA `v2`, digest
  `7c463881e3522eb5c6a5f9265b94508def5585c5b3060a092e95bc083ef06e06`.

Supplying an argument that the claimed tuple does not support is an
invalid-parameters error. Under `1.0.0` that covers every 1.1-only argument and
`filter: "exportable"` on `moot_memory_list` (refused with the same 1.2.0 message).
Under `1.1.0` it covers `filter: "exportable"` on `moot_memory_list`, refused as
shown in the refusals subsection below. Under every older tuple, `1.2.0`
included, a call naming `moot_review_fact` or `moot_connection_proposals` is
refused by name before any argument is checked, as shown below, and `filter` on
`moot_fact_search` is refused at `$.filter` with the message `filter on
moot_fact_search requires FirstPartyProvider 1.3.0` and the correction `Send
contract_version 1.3.0 to use the review-state filter.`, with no `allowed` list.
These compatibility paths do not change the current discovery record.

### Refusals carry the structured error data

Every argument refusal on the first-party lane is a JSON-RPC error whose `data`
object is the same shape the v2 lane emits, so a caller can correct and retry
without reading prose:

```json
{"jsonrpc":"2.0","id":2,"error":{"code":-32602,"message":"Unsupported value for mutation.","data":{"code":"invalid_argument","path":"$.mutation","message":"Unsupported value for mutation.","allowed":["correct_sensitivity","correct_text","retitle"],"correction":"Use one of the allowed values."}}}
```

`data.code`, `data.path` and `data.message` are always present. `data.path` is
JSONPath (`$.mutation`, `$` for the arguments object), as on the v2 lane
(ARIA_MCP_INTERFACE §16.1). `data.allowed`
is present when the refused argument has a finite value set (an enum member, an
unknown argument key, an argument the caller's `contract_version` does not
support) and lists the values or keys accepted, sorted. `data.correction` is a
one-sentence fix. The list is derived from the operation's declared schema, so
it is byte-identical to what `tools/list` advertises.

A 1.1.0 caller that sends `filter: "exportable"` on `moot_memory_list` receives
the same shape, with the message naming the contract version that admits the
value:

```json
{"jsonrpc":"2.0","id":2,"error":{"code":-32602,"message":"filter 'exportable' requires FirstPartyProvider 1.2.0","data":{"code":"invalid_argument","path":"$.filter","message":"filter 'exportable' requires FirstPartyProvider 1.2.0","allowed":["missing_subject"],"correction":"Send contract_version 1.2.0 to use the exportable filter, or use 'missing_subject'."}}}
```

A caller on an older tuple that names a 1.3.0 operation receives the same shape
with `path` `$` and no `allowed` list:

```json
{"jsonrpc":"2.0","id":2,"error":{"code":-32602,"message":"moot_review_fact requires FirstPartyProvider 1.3.0","data":{"code":"invalid_argument","path":"$","message":"moot_review_fact requires FirstPartyProvider 1.3.0","correction":"Send contract_version 1.3.0 to call moot_review_fact."}}}
```

### Host call outside the provider catalog

The authenticated lane also answers `mootx01/host/hosted-estates`, a lane
method with no params. A call with no `id` is a notification and gets no reply:
a sealed, empty HTTP 204 (S-563, S-595). It is named beside
`mootx01/session/restrict-recall-to-exportable`. It is not a provider operation
and not a `tools/call`: it is absent from the 28-name catalog, from
`tools/list`, from the discovery record and from the capability digest, and it
carries no `first_party_provider` object. `contract_version` stays 1.3.0. The
result is the estate listing of ARIA_MCP_INTERFACE § 13.3, the same listing
`GET /api/admin/estates` returns. Admission is the lane's own: an
unauthenticated request is refused with 401 before parsing, a restricted
(exportable-only) session's call with an `id` gets -32601, and the other refusals
are ARIA_MCP_INTERFACE § 13.3's. The method is Swift only because the
first-party entry is Swift only (ARIA_MCP_SPEC § 13.2; ruling R-130); that is
the declared shape of the surface, not a parity gap.

### In-process owner entry (Swift)

The endpoint above is the authenticated daemon's. The process that owns the
estate has a second, transport-free caller of the same stable provider, the
Swift `FirstPartyInProcessProvider` actor
(`packages/kits/AriaMcpKit/Sources/AriaMCP/FirstPartyInProcessProvider.swift`;
ruling R-44). Its public shape is:

```swift
public actor FirstPartyInProcessProvider {
    public static var discovery: FirstPartyProviderDiscovery
    public static var compatibility: JSONValue
    public init(estateSession: FirstPartyProviderEstateSession) async
    public func callTool(name: String, arguments: JSONValue, compatibility: JSONValue?) async throws -> JSONValue
}
```

- `discovery` is `FirstPartyProviderCatalog.discovery`, the five-key record § 1
  describes, which the authenticated daemon advertises at initialize. A caller
  reads it to learn the contract it will pin.
- `compatibility` is the three-key current tuple: exactly `contract_version`,
  `aria_supported_version` and `capability_digest`, with the catalog's values. It
  is the object the authenticated `tools/call` carries as `first_party_provider`.
  It is not the five-key discovery record: that record adds `provider` and
  `capabilities`, and admission accepts exactly the three keys. A caller passes
  `compatibility` back as the `compatibility` argument of `callTool`.
- `init(estateSession:)` takes the open estate the caller owns. The provider
  answers only for that estate, and the call context it mints names it.
- `callTool` returns the value the authenticated `tools/call` branch places in
  `result` for the same call: the § 4 envelope. Its `arguments` follow the § 3
  schemas.

`callTool` runs the same admission as the authenticated `tools/call` provider
branch, in this order, and each refusal is a thrown `JSONRPCError`:

1. A name outside the 28-operation catalog throws `methodNotFound` (-32601) with
   the message `Method not found: <name>`.
2. `compatibility` nil, not an object, or matching none of the four admitted
   tuples (the current tuple and the `1.2.0`, `1.1.0` and `1.0.0` tuples above)
   throws `invalidParams` (-32602) with the message `stable FirstPartyProvider
   calls require a matching first_party_provider compatibility record`. No
   estate state is touched.
3. Every older admitted tuple, `1.0.0`, `1.1.0` and `1.2.0`, is held to its own
   argument grammar. `arguments` that is not an object throws `invalidParams` with the
   message `tools/call arguments must be an object`, and an argument that tuple
   does not support is refused as in the refusals subsection above.
4. The current tuple's argument grammar is enforced by the provider's own
   executor; its refusals carry the `data` shape of the refusals subsection.

The owner's call context is minted once per instance, inside the type, and no
caller can obtain it. The context starts at the `.noGrant` recall policy, and
the stable-provider authority `FirstPartyNoGrantRecallPolicyAuthority` narrows
it per call; the sensitivity unlock grant does not lift it. No argument chooses
or widens the recall policy.

`FirstPartyProviderCallContext` has no public initializer, and no public
function mints one. The dispatcher's manager lane (`managerLane(_:)`,
ARIA_MCP_INTERFACE § 13.4) takes the capability that only
`FirstPartyAuthServer.managerLaneCapability()` issues, once per authenticator,
and mints a manager session with a fresh random session identifier, held at the `.noGrant`
recall policy, which no grant lifts; it takes no policy argument (R-363). So no
caller can choose a context's session identifier or widen its recall policy.

The entry is not an MCP tool. `tools/list`, the selected catalog, the discovery
record, the capability digest and the provider's `contract_version` (1.3.0) do
not change. The entry is Swift only; the Rust port hosts no first-party server
(ARIA_MCP_SPEC § 13.2).

## 3. Operation schemas

Every schema is an object with `additionalProperties: false`; no operation
accepts `estate_id`. UUID fields are hyphenated 8-4-4-4-12 hexadecimal
strings, in either case; a simple, braced, `urn:uuid:` or any other spelling is
refused with `Argument '<key>' must be a UUID string.` `limit`/`topK` are positive
integers, and omitted arguments are optional. The executable vector pins one
accepted argument object for every operation.

| Tool | Effect | Required arguments | Optional arguments |
|---|---|---|---|
| `moot_file_memory` | write | `content`, `subject`, `location` | `wing`, `sensitivity`, `exportability`, `kind`, `event_time`, `impatient` |
| `moot_memory_get` | read | `memory_id` | n/a |
| `moot_memory_list` | read | `wing` | `room`, `filter` (`missing_subject` or `exportable`), `limit`, `cursor` |
| `moot_memory_search` | read | exactly one of `query`, `near` | `limit`, `filter: "exportable"` |
| `moot_update_memory` | write | exactly one of `id`, `memory_id`; `mutation` | `subject`, `sensitivity`, `exportability`, `note` |
| `moot_withdraw_memory` | write | exactly one of `id`, `memory_id` | `reason` |
| `moot_erase_memory` | write | exactly one of `id`, `memory_id`; exactly one of `confirmed: true`, `confirmation: true` | `reason` |
| `moot_confirm_memory` | write | exactly one of `id`, `memory_id` | n/a |
| `moot_move_memory` | write | exactly one of `id`, `memory_id`; exactly one of `location`, `room` | `wing` |
| `moot_link_memories` | write | `from_id`, `to_id`, `relationship` | `confidence`, `evidence` |
| `moot_review_tunnel` | write | `tunnel_id`; exactly one of `verdict`, `decision` | `note` |
| `moot_connection_proposals` | read | n/a | `limit` |
| `moot_file_fact` | write | `subject`, `predicate`, `object` | `source_memory_id`, `event_time` |
| `moot_fact_search` | read | n/a | `query`, `subject`, `predicate`, `object`, `source_id_exact`, `subject_exact`, `limit`, `filter` (`provisional` or `accepted`; from 1.3.0) |
| `moot_retire_fact` | write | exactly one of `id`, `fact_id` | `reason` |
| `moot_review_fact` | write | `fact_id`, `decision` (`accept` or `decline`) | `note` |
| `moot_read_journal` | read | n/a | `limit`, `before`, `after` |
| `moot_recall_precise` | read | `query` | `limit`, `filter: "exportable"` |
| `moot_list_lenses` | read | n/a | `verbose` |
| `moot_lens_keystones` | read | `wing` | `topK`, `keystoneOnly` |
| `moot_lens_theme_weather`, `moot_lens_contradiction` | read | n/a | n/a |
| `moot_lens_cohesion` | read | n/a | `dataset_id` |
| `moot_lens_drift` | read | `splitAt` | n/a |
| `moot_estate_status`, `moot_drain_status`, `moot_rebuild_status`, `moot_timing_report` | read | n/a | n/a |

## 4. Result grammar

Every listed operation returns the current ARIA v2 result envelope nested in
the existing `tools/call` JSON-RPC result:

```json
{
  "jsonrpc": "2.0",
  "id": 2,
  "result": {
    "content": [{"type": "text", "text": "..."}],
    "structuredContent": {
      "surface_version": "v2",
      "tool": "<called tool name>",
      "data": {"...": "typed ARIA result data"},
      "meta": {"effect": "read|write", "...": "typed ARIA metadata"}
    },
    "isError": false
  }
}
```

The `tool` and `meta.effect` constants inside `structuredContent` match the
selected descriptor. The typed operation owns `data` and all other metadata,
including any completeness state; this catalog does not fabricate a fixed
completeness value. Runner failures remain JSON-RPC successes with
`result.isError: true`; protocol faults are JSON-RPC `error` responses. A
refusal (`isError: true`, `structuredContent.error`) carries `meta` with
exactly `build_id` (this contract's version, `1.3.0`), `capability_digest`
(this catalog's digest, as discovery reports it), `effect` (the selected
descriptor's) and `completeness` (`incomplete`), as every v2 refusal does
(ARIA_MCP_INTERFACE §16.1, ruling R5 A).

For `moot_fact_search`, `source_id_exact` and `subject_exact` are case-sensitive
equality filters. They combine with the existing fields. An empty
`source_id_exact` is valid and selects sourceless facts; an omitted field does
not constrain the source. Filtering occurs before `limit` is applied.

For memory search and precise recall, `filter` has the sole accepted value
`exportable`. The executor removes this wire selector after mapping it into the
server-owned authorization context. Effective exportability is exportable-only
when either the caller requests it or `FirstPartyRecallPolicy` requires it;
the policy's sensitivity ceiling is always retained.

For `moot_memory_list`, `filter` takes `missing_subject` or, from contract 1.2.0,
`exportable`. The `exportable` value is a selector only: it lists only drawers
whose exportability is public, and it does not change the row shape or widen
what the caller may see. Any other value is refused.

For `moot_fact_search`, `filter` (from contract 1.3.0) takes `provisional` or
`accepted` and keeps only facts in that review state, as on the v2 tool
(ARIA_MCP_INTERFACE § `moot_fact_search`). A value outside the two gets the
ordinary enum refusal at `$.filter`.

The native mutation grammar uses `id` for memory update, withdrawal, erasure,
confirmation, move, and fact retirement; `confirmed` for erasure; `location`
for the move destination room; and `verdict` for tunnel review. The original
stable names remain accepted as explicit alternatives so existing clients can
upgrade their compatibility tuple without rewriting calls. Supplying both
names for one field is invalid. The provider translates the accepted form once
at its authenticated executor boundary. For `moot_move_memory`, omitted `wing`
is resolved from the authorized target memory and retained exactly; the
provider does not guess a default wing.

## 5. Native operation inventory

The native app routes durable capture, memory reads and mutation follow-ons,
facts, journal reads, recall, lenses, and estate status through the matching
stable operation above. Fact review uses `moot_review_fact`, and proposal
review uses `moot_connection_proposals` and `moot_review_tunnel`, one call per
reviewed item. `moot_memory_search` exposes only the exportable
narrowing from the broader public-v2 filter controls. Mutation follow-ons use
the native grammar documented in §3. Community lifecycle/capture/review/transfer/LAN
operations remain in the `moot_community_*` lane. ProductDock and licensed
product workflows remain separate connections and are not aliases for this
provider.

## 6. Conformance vectors

[`first_party_provider_v1_vectors.json`](../../packages/kits/AriaMcpKit/Tests/Conformance/first_party_provider_v1_vectors.json)
is executable from `FirstPartyProviderCatalogTests`. It pins discovery,
operation identities/effects, and the unchanged `tools/list`/`tools/call`
JSON-RPC examples. The Rust provider tests run the same vector against the Rust
provider (`rust/tests/first_party_provider_tests.rs`; S-533).
