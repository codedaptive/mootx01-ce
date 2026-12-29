---
title: FirstPartyProvider Specification
version: 1.15.1
status: accepted-1.1-target
date: 2026-12-14
description: Behavioral contract for the independently versioned authenticated native ARIA provider.
spec_type: protocol
authors: MOOTx01 maintainers
relates_to:
  - ARIA_MCP_SPEC.md
  - FIRST_PARTY_PROVIDER_INTERFACE.md
  - ../decisions/DECISION_MOOTX01_FIRST_PARTY_AUTHENTICATED_WIRE_2026-08-16.md
---

# FirstPartyProvider Specification

## 1. Authority and scope

`FirstPartyProvider` is the fixed, authenticated native-application ARIA
surface. It is a peer of public MCP discovery, not a forwarding alias for the
public catalog. This document owns its operation meaning and admission
invariants. [FIRST_PARTY_PROVIDER_INTERFACE.md](FIRST_PARTY_PROVIDER_INTERFACE.md)
owns names, JSON shapes, vectors, and package symbols.

The provider is independently versioned at `1.3.0` and supports ARIA semantic
version `v2`. Public MCP catalog selection, including build capability flags,
must not alter its operation names, schemas, discovery record, or capability
digest.

## 2. Admission and authority

Only a request admitted on the existing authenticated first-party lane, or a
call made through the in-process owner entry of § 2.1, may use this provider.
The authenticated lane's exact request endpoint is `POST /mcp/first-party`.
Authentication, descriptor binding, message MACs, replay
protection, and endpoint pinning remain governed by
[DECISION_MOOTX01_FIRST_PARTY_AUTHENTICATED_WIRE_2026-08-16.md](../decisions/DECISION_MOOTX01_FIRST_PARTY_AUTHENTICATED_WIRE_2026-08-16.md).
This contract neither changes those rules nor grants Apple-family admission to
a generic HTTP caller.

The authenticated composition root supplies the caller, selected estate, and
policy context. The catalog accepts no caller or `estate_id` argument. A
request therefore cannot substitute a public selected-v2 session or direct a
call at another estate through the stable operation schema.

The authenticated lane also carries one host call that is not a provider
operation: `mootx01/host/hosted-estates`. It is a lane method, named beside
`mootx01/session/restrict-recall-to-exportable`, that returns the estate
listing `GET /api/admin/estates` returns. The lane answers it ahead of the
provider dispatch, so it is never a `tools/call` on this provider and never a
name in § 3. It passes the same lane admission as every other call: an
unauthenticated request is refused before the body is parsed, and a restricted
(exportable-only) session is refused as method not found. It adds nothing to
the provider catalog, the 28-operation roster, the discovery record or the
capability digest, and it does not change the contract version. The call is
Swift only; the parity statement is in ARIA_MCP_SPEC § 13.2.

### 2.1 In-process owner entry

The process that owns an estate may call the stable provider without a
transport (ruling R-44). The Swift `FirstPartyInProcessProvider` actor serves
the iOS and iPadOS app, which opens its estate itself through MootBridge and
runs no daemon. That process is first-party by construction, not by
credential: only code that already holds the open estate session can construct
the entry, and no authenticated request is involved.

The entry mints one owner call context per instance, from the estate the
session names. The context's session identifier is random and the instance
identifier is fixed at construction, both for the life of the instance, so the
provider keeps one session's cursor and surfaced-recall state for as long as
the entry lives. The context carries the `.noGrant` recall policy and is not
exportable-restricted. No caller can construct or replace it. A call context
has three producers: the authenticated endpoint's verified-request path, this
entry, and the manager session the daemon mints for the moot-mgr lane
(ARIA_MCP_SPEC § 12.5; R-363). The manager session is held at `.noGrant`, which
no grant lifts, and nothing that mints it names a policy. On Rust the manager
session is the only producer (ARIA_MCP_SPEC § 13.2; S-533).

Three kinds of session act as the trusted user: the owner's in-process session, a
manager session, and an authenticated first-party lane session that is not
restricted to exportable recall (S-619). Trust follows from who minted the
session (the daemon, or the in-process entry of this section) and from whether it
was later restricted to exportable recall, never from an argument. Only the trusted user may accept a
proposed connection (`moot_review_tunnel`), or accept or confirm a proposed
memory (`moot_update_memory` with `accept` or `confirm`, and
`moot_confirm_memory`). Any other caller keeps its own identity and is refused
these verdicts (S-642, S-643).

Every call passes the same admission as the authenticated `tools/call`
provider branch, in this order:

1. A name outside the provider catalog is refused as method not found.
2. The compatibility record must be present, must be an object, and must match
   an admitted tuple of § 4 (the current tuple, or the exact `1.0.0`, `1.1.0`
   or `1.2.0` tuple). Otherwise the call is refused as invalid params before the
   provider or any estate state is touched.
3. Every older admitted tuple, `1.0.0`, `1.1.0` and `1.2.0`, is held to its own
   argument grammar, as § 4 states. The current tuple's grammar is enforced by the
   provider's own executor.
4. The recall policy is narrowed by `FirstPartyNoGrantRecallPolicyAuthority`,
   the stable-provider authority the daemon composes by default. The owner
   context starts at `.noGrant`, and the sensitivity unlock grant does not lift
   it. No parameter lets the caller choose or widen the recall policy.
5. The call is dispatched to the provider.

The entry is not an MCP tool and not a transport. It adds nothing to
`tools/list`, and it does not change the discovery record, the operation
catalog, the capability digest or the provider's contract version.

The entry is Swift only. The Rust port hosts no first-party server, so it has
no in-process counterpart. The parity statement is in ARIA_MCP_SPEC § 13.2.

## 3. Operations

The 1.3.0 operation set is a fixed 28-operation snapshot of the native app's
semantic needs: the 26 operations of 1.2.0 and the two review operations below. Capture followed by read is a required discriminator, but not
the roster boundary.

| Capability | Operations |
|---|---|
| `memory.capture` / `memory.read` | `moot_file_memory`, `moot_memory_get`, `moot_memory_list`, `moot_memory_search` |
| `memory.mutate` / `memory.connect` | `moot_update_memory`, `moot_withdraw_memory`, `moot_erase_memory`, `moot_confirm_memory`, `moot_move_memory`, `moot_link_memories`, `moot_review_tunnel` |
| `connection.read` | `moot_connection_proposals` |
| `fact.capture` / `fact.read` / `fact.retire` | `moot_file_fact`, `moot_fact_search`, `moot_retire_fact` |
| `fact.review` | `moot_review_fact` |
| `journal.read` / `recall.precise` | `moot_read_journal`, `moot_recall_precise` |
| `cognition.review` | `moot_list_lenses`, `moot_lens_keystones`, `moot_lens_theme_weather`, `moot_lens_cohesion`, `moot_lens_contradiction`, `moot_lens_drift` |
| `estate.inspect` | `moot_estate_status`, `moot_drain_status`, `moot_rebuild_status`, `moot_timing_report` |

Every operation reuses typed ARIA semantics; the provider does not define a
second privacy, storage, or authorization model.

The five dereference operations record the reward trace on this provider
exactly as on the public lane (ARIA_MCP_SPEC § 7.3), at the host's posture.

`moot_fact_search` accepts `source_id_exact` and `subject_exact` as optional,
case-sensitive equality filters. They compose conjunctively with the existing
search fields. Source and subject equality are applied by the estate query,
before authorization and result limiting. `source_id_exact: ""` deliberately
selects active sourceless facts; omission leaves source ownership unconstrained.
This distinction lets a miner inventory only facts under its own source-anchor
drawer, or narrowly inspect sourceless facts for adoption, without selecting a
different miner's rows for retirement. From 1.3.0 it also accepts `filter`
(`provisional` or `accepted`), which keeps only facts in that review state, as
on the v2 tool; it is how a caller lists the facts awaiting review.

`moot_memory_search` and `moot_recall_precise` accept only one caller-selected
filter value: `exportable`. It narrows the effective server policy. The provider
keeps the server-supplied sensitivity ceiling and applies exportable-only recall
when either the server policy or the caller requests it. A caller therefore
cannot use the argument to widen sensitivity or export authority.

`moot_connection_proposals` (from 1.3.0) lists the estate's proposed connections
awaiting review: proposed, untombstoned tunnels of every kind, with an optional
`limit` (default 50, clamped to 500). A connection above the session's ceiling is
left out, as the connection reads leave it out. It is a read and serves on a
frozen estate. It is the provider form of the v2 tool of the same name.

`moot_review_fact` (from 1.3.0) accepts or declines one provisional extracted
fact: `fact_id`, `decision` (`accept` or `decline`) and an optional `note`, with
the v2 tool's meaning. Reviewing many facts is one call per fact; the provider
has no batch form.

`moot_memory_list` accepts `filter` with the values `missing_subject` and, from
1.2.0, `exportable`. The `exportable` value is a selector only: it lists only
drawers whose exportability is public, the same gate the memory search filter
applies. It narrows the listing and cannot widen the caller's policy. Rows keep
the unfiltered shape.

The 1.1 mutation contract accepts the native app's established field names:
`id` for memory update, withdrawal, erasure, confirmation, move, and fact
retirement; `confirmed` for erasure; `location` for a move's destination room;
and `verdict` for tunnel review. The original stable names remain accepted as
mutually exclusive aliases. Translation occurs once in the authenticated
provider executor, before the typed lower service. It does not alter caller,
estate, sensitivity, or exportability context. An omitted move `wing` retains
the authorized target's stored wing; a default or client-side lookup is not an
acceptable substitute.

## 4. Compatibility invariants

The provider advertises a `contract_version`, `aria_supported_version`, ordered
capability list, and SHA-256 capability digest. The digest is over its fixed
operation definitions, using the shared canonical v2 digest algorithm. A
compatibility mismatch must be detected before estate mutation. The operation
definitions, contract version, capability list and older tuples are written in
the catalog source (ARIA_MCP_SPEC § 3.5), in its `first_party` lane, and
nothing else holds them. Changing a definition there moves the
digest, and the change names a new contract version under the rules below.

The exact `1.0.0`, `1.1.0` and `1.2.0` compatibility tuples remain admitted for
their original argument grammars. A call that claims 1.0 while supplying a
1.1-only field is rejected before provider dispatch. A call that claims 1.0 or
1.1 while supplying a 1.2-only value is rejected before provider dispatch, with
the argument refusal shape the interface defines. A call that claims any older
tuple and names a 1.3 operation is rejected the same way, by name, before any
argument is checked, and so is one that sends the 1.3 fact-search `filter`. Initialization advertises only the current 1.3 discovery
record and digest.

Adding an operation or optional surface field is a minor contract version
change. Changing or removing an operation name, required argument, schema
meaning, or result guarantee is a major version change. Internal runner
refactoring that preserves the catalog and result contract is a patch change.

## 5. Boundaries and limitations

The provider retains the existing JSON-RPC `tools/list` and `tools/call`
envelopes. Its fixed 28-operation catalog does not include Community tools;
the authenticated endpoint composes the frozen Community namespace beside it
under the separate Community contract, and hands each Community call the
caller's real unlock: the verified session's policy restricted by the
Community grant authority (see changelog 1.2.0; FIRST_PARTY_PROVIDER_INTERFACE § 2). The
Community grant authority is the live sensitivity unlock grant
(`mootx01 unlock private|secret`, cleared by `mootx01 lock`): an owner
session's Community calls read up to the grant, and at `.elevated` with no
live grant or after it expires; a restricted exportable-only session never
rises above its own `.elevated` cap, whatever the grant (see changelog 1.3.0). The grant
does not reach this provider's own operations: they keep the no-grant policy,
because the provider closes aggregate reads under any wider policy and its
filings carry no grant floor. The two 1.3 operations are among the reads it
closes: under any other policy both are refused as `recall_policy_restricted`. ProductDock routing, vault and licensed
features, WorkPacket replacement, a direct-method transport, a universal
broker, and a custom-app enrollment provider remain outside this provider.
ProductDock remains a separate licensed and stateful connection.

Under a frozen estate the provider refuses the ARIA_MCP_SPEC § 7.3 refused set
by name, with `estate_frozen` and the public lane's message, before any estate
or policy check, and writes nothing.

Rust serves this contract on the manager lane only, through the authenticated
entry with the manager session at the no-grant policy, and its provider tests
run the same vectors (ARIA_MCP_SPEC § 13.2; S-533). Native UI and
biometric protected-preference changes are also outside this contract.
