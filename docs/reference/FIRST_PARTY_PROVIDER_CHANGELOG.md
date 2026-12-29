# FIRST_PARTY_PROVIDER changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from FIRST_PARTY_PROVIDER_INTERFACE.md on 2026-11-13

### 1.10.0 -- 2026-10-19

Added the host call `mootx01/host/hosted-estates` to § 2 as a lane method
outside the provider catalog (ruling R-124). Its result is the admin estate
listing, built by the same function as `GET /api/admin/estates`. The catalog,
the 26 names, the discovery record, the capability digest and contract version
1.2.0 are unchanged. Swift only because the first-party entry is Swift only
(ARIA_MCP_SPEC § 13.2; ruling R-130); that is not a parity gap.

### 1.9.0 -- 2026-10-19

The SPEC and INTERFACE now carry one shared version, 1.9.0, per ruling R-2. No contract change.

### 1.8.0 -- 2026-10-18

- Added the Swift `FirstPartyInProcessProvider` entry (ruling R-44), recorded in
  § 2 under "In-process owner entry (Swift)": the transport-free caller of the
  stable provider for the process that owns the estate, with `discovery`,
  `compatibility` (the three-key tuple), `init(estateSession:)` and
  `callTool(name:arguments:compatibility:)`. It runs the authenticated
  `tools/call` admission: name membership, the compatibility tuple, each older
  admitted tuple held to its own argument grammar, and the no-grant recall
  authority. Its refusals are listed.
- The § 2 narrowing note names the in-process owner call as a second caller under
  the same stable-provider authority.
- No operation, schema, discovery record, capability digest or contract version
  changes (the contract stays at 1.2.0).

### 1.7.0 -- 2026-10-18

- Contract 1.2.0. `moot_memory_list` accepts `filter: exportable` beside
  `missing_subject`. The value is a selector that lists only public drawers, the
  same gate the memory search filter applies; rows keep the unfiltered shape.
- The discovery record and its digest move to contract 1.2.0; the digest is
  7c463881e3522eb5c6a5f9265b94508def5585c5b3060a092e95bc083ef06e06. The 1.0.0 and 1.1.0 tuples stay admitted for their original
  grammars. A 1.1.0 call that sends `filter: exportable` is refused with
  `invalid_argument` and the message `filter 'exportable' requires
  FirstPartyProvider 1.2.0`.
- The Community grant authority references in § 2 name changelog entries, so
  they no longer read as contract versions.

### 1.6.0 -- 2026-10-13

- The dispatcher's default Community grant authority reads the live
  sensitivity unlock grant in its own ledger, the one the control endpoints write, so the community daemon's owner
  session reviews up to the grant and back at `.elevated` when it expires. `restricted(by:)` caps a restricted
  session at the lower of its own and the authority's sensitivity. The community-only initializer gains
  `communityRecallPolicyAuthority:` (nil = the unlock-grant default); stable-provider calls keep the no-grant
  `firstPartyRecallPolicyAuthority` default, so the grant does not reach them.

### 1.5.1 -- 2026-10-13

Changelog wording: process references removed. No contract change.

### 1.5.0 -- 2026-10-13

- `CommunityToolHandler.dispatch` gains `recallPolicy:`, the caller's real
  unlock (the verified context's policy restricted by the grant authority), so the Community review reads and
  tombstones under it. Every conformer migrated.

### 1.4.0 -- 2026-10-05

- A first-party refusal carries `meta` (`build_id` = contract version, `capability_digest`, the descriptor's `effect`, `completeness` `incomplete`), as every v2 refusal does.

### 1.3.0 -- 2026-10-05

- `data.path` on a first-party argument refusal is JSONPath (`$.mutation`), the form the v2 lane writes; the example is updated.

### 1.2.0 -- 2026-09-14

- First-party argument refusals carry `data.code`, `data.path`, `data.message`, and where a finite value set exists `data.allowed` and `data.correction`, identical in shape to the v2 lane. Previously the lane returned a bare message.

### 1.1.0 -- 2026-09-11

Kept the roster at 26 operations; added stable `source_id_exact` and
`subject_exact` fact inventory fields plus the exportable-only filter for
memory search and precise recall. Added the native mutation spellings as
deterministic provider-boundary aliases, including room-only move semantics
that retain the stored wing. Pinned the new digest and the constrained 1.0
compatibility path.

### 1.0.3 -- 2026-09-10

Removed unimplemented `moot_recall_precise` answer/explain modifiers from the
stable schema. `moot_lens_keystones.keystoneOnly` is implemented as a real
post-filter; stable callers use boolean/integer values while the public v2
adapter retains its documented string forms.

### 1.0.2 -- 2026-09-10

Pinned authenticated discovery at `result.serverInfo.first_party_provider` and
required the matching three-field compatibility record on every stable call.
Community and ordinary public MCP calls retain their existing grammar.

### 1.0.1 -- 2026-09-10

Corrected the result nesting, named the endpoint, and described the full
26-operation stable peer rather than a two-operation example.

### 1.0.0 -- 2026-09-10

Established the executable first-party catalog, discovery grammar, fixed
operation schemas, ARIA v2 envelope rule, and shared Swift/Rust vector.

## Earlier entries, moved from FIRST_PARTY_PROVIDER_SPEC.md on 2026-11-13

### 1.10.0 -- 2026-10-19

Added the lane method `mootx01/host/hosted-estates` to § 2 as a non-operation
host call (ruling R-124). It returns the admin estate listing on the
authenticated lane. It is not a provider operation: the 26-operation roster,
the discovery record, the capability digest and contract version 1.2.0 are
unchanged. Swift only because the first-party entry is Swift only
(ARIA_MCP_SPEC § 13.2; ruling R-130); that is not a parity gap.

### 1.9.0 -- 2026-10-19

The SPEC and INTERFACE now carry one shared version, 1.9.0, per ruling R-2. No contract change.

### 1.5.0 -- 2026-10-18

Added § 2.1, the in-process owner entry (ruling R-44): the Swift
`FirstPartyInProcessProvider` lets the process that owns the estate call the
stable provider without a transport. § 2 now admits that entry beside the
authenticated lane. Its calls pass the same admission as the authenticated
endpoint, with each older admitted tuple held to its own argument grammar, under
the same no-grant recall authority. The contract stays at 1.2.0: no operation,
schema, discovery record or capability digest changes.

### 1.4.0 -- 2026-10-18

Contract 1.2.0, a minor change under §4. `moot_memory_list` accepts
`filter: exportable` beside `missing_subject`, a selector that lists only public
drawers. The exact 1.1.0 compatibility tuple is admitted beside 1.0.0 for its
original grammar, and a 1.1.0 call that sends the new value is refused.
Initialization advertises the 1.2.0 discovery record and digest. The Community
grant authority references in §5 now name changelog entries.

### 1.3.0 -- 2026-10-13

The Community grant authority reads the live sensitivity unlock
grant, so an owner session's Community calls read up to it and drop back to `.elevated` when it expires or is locked;
the provider's own operations keep the no-grant policy. The session's own policy and the authority's merge so that a
restricted exportable-only session takes the lower sensitivity of the two and never rises above `.elevated`.

### 1.2.1 -- 2026-10-13

Changelog wording: process references removed. No contract change.

### 1.2.0 -- 2026-10-13

The authenticated endpoint hands each Community call the caller's real
unlock (the verified context's recall policy restricted by the grant authority), as it does a provider call.

### 1.1.0 -- 2026-09-11

Retained the 26-operation roster while adding exact source/subject fact
inventory and caller-requested exportable narrowing for memory search and
precise recall. Added deterministic provider-boundary acceptance of the native
mutation grammar, including stored-wing retention for room-only moves. The
provider intersects the new recall request with its server-owned policy and
retains 1.0 admission for the original grammar.

### 1.0.1 -- 2026-09-10

Corrected the changelog to describe the complete 26-operation stable peer and
named the existing authenticated endpoint.

### 1.0.0 -- 2026-09-10

Established the fixed 26-operation `FirstPartyProvider` peer, independent
version discovery, digest rule, authority boundary, and compatibility policy.

## 1.11.0 -- 2026-11-13

- 2026-11-13 — provider-1-3-docs (S-515 item 4, S-519): the first-party provider contract is 1.3.0, with moot_review_fact, moot_connection_proposals and the fact-search review-state filter; the discovery digest is 071b40ea.

## 1.12.0 -- 2026-11-14

- 2026-11-14 — mgr-spec-17-1-settled (S-522, S-527): MOOT_MGR_SPEC section 17.1 states that moot-mgr proves the password and the daemon proves its verifier (SCRAM-SHA-256), and the first-party provider documents state the four admitted tuples for the manager session.

## 1.12.1 -- 2026-11-17

- 2026-11-16 — fpp-hosted-estates-notification (S-563, S-595): FIRST_PARTY_PROVIDER_INTERFACE now states that a `mootx01/host/hosted-estates` call with no `id` is a notification, answered by a sealed empty HTTP 204, and that a restricted (exportable-only) session's -32601 applies to a call with an `id`. Documentation of the Swift lane's behaviour as landed; no behaviour change.

## 1.13.0 -- 2026-11-19

- 2026-11-18 — fpp-trusted-user-spec (S-619, S-642, S-643): FIRST_PARTY_PROVIDER_SPEC and its public twin say which first-party sessions act as the trusted user (the owner's in-process session, a manager session, and an unrestricted authenticated lane session), that trust follows from who minted the session and from a later restriction to exportable recall, never from an argument, and that only the trusted user may accept a proposed connection or accept or confirm a proposed memory (S-642, S-643). The landed code does not yet refuse memory accept and confirm from other callers; that is the AriaMcpKit fix-forward (Perkins F2), recorded as a security finding, not a hold on this spec.

## 1.14.0 -- 2026-11-22

- 2026-11-18 — rust-half-docs (S-529, S-533, S-538, S-547, S-549, R-364): the Rust half of moot-mgr closes its daemon gap lines in the design documents.
- 2026-11-20 — rust-half-docs (R-364, R-369 item 3, S-529, S-533, S-538, S-539, S-563; Kong rust-half-docs#1): the spec set states the Rust half as built: the Rust community half and manager lane (MOOTX01_CLI_SPEC §5.18 and §5.23, D-23), the Rust resident vault sync (VAULTKIT_SPEC), the stable first-party provider and community hook on the manager lane (ARIA_MCP_SPEC §12.5, §13), the Rust manager-lane client (MOOT_MGR_SPEC §14, §17) and the Rust default host (§5.23: the dispatcher always holds its default estate). Open: the LAN paragraph's ledger-count sentence is a comment finding for orc (rust-half-docs#1).

## 1.15.0 -- 2026-11-28

- rpmnktwrnlpxxyztlkvquopoutsnnsky: orc: R-370 in ARIA_MCP_SPEC (a v2 write reply carries only what the server minted, chose or changed; moot_file_memory answers one line; the scored reclassify apply refuses a duplicate source id); the manager lane takes a capability only the first-party authenticator issues (ARIA_MCP_SPEC, FIRST_PARTY_PROVIDER_INTERFACE, MOOTX01_CLI_SPEC); MOOTX01_CLI_SPEC: interrupted transfer jobs, dream refusals exit 1 in both ports while any other Rust fact-extraction error is logged and the run goes on, the Swift no-stamp serve text and re-anchored ServeCommand cites; MOOT_MGR_SPEC daemon gaps; the embedded installer bundle regenerated for the AriaMcpKit selected release; every public twin regenerated on the set's merge
- vtukzulpxukrlszxnmtrozvluuxlswom: SPEC lines for the CloudKit delete parity, the first-party frozen gate and reward marks, and a failed duty done reply; public twins regenerated

## 1.14.1 -- 2026-12-09

- wqnrtpxkllzlxwnoknyoqlqvzkopqvtz: orc: GENIUSLOCUSKIT_SPEC states GLK batch 3 as landed: the deferral pair and the Rust paged fact-vector steps refuse a stale handle with estateNotOpen before any depth or page is touched; the duty census, its writes and the retrain refuse a closed or mid-close handle and nothing is inherited on reopen; sensitivity writers check the registry first in both ports; lattice apply on a closed handle throws estateNotOpen; a drain cut short by a close. Public twin regenerated. Doc-Level: minor

## 1.15.1 -- 2026-12-14

- rulvnlwrtysuunwzrszlspwmlqysvyzz: orc: M8 lattice spec text, jin.toml drops MOOT_LATTICE_FP32_COREAI_ASSET and adds the four ServingLib checks, ADR 0040 plugin-repo policy files, M6 one catalog source spec (ADR 0041), the Rust ONNX standalone Arctic selector spec (ADR 0042), and SERVINGLIB_SPEC for the Swift package (sections 3, 4, 5, 7, 11)
- ostvqqzxrntnkptvwvlykvnmuxuxrouu: land ostvqqzxrntnkptvwvlykvnmuxuxrouu (orc)
