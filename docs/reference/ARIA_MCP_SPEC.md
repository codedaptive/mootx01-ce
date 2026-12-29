---
title: aria-mcp Specification
version: 34.1.0
status: draft
date: 2026-12-28
description: "Behavioral specification for aria-mcp: invariants, conformance requirements, and the contract it guarantees. 2.0.0: consolidated reorganization (adopted from the earlier proposed ARIA specification and interface pair) (return-shape taxonomy, composer invariant, canonical candidate row with fixed columns, runtime-active zero/one/many adornment composition over normalized storage) moot_redistill behavioral contract added to §9. 2.4.0: (S1/S2 row format updated: adornment column retired, firstSentence renamed bestSpan, SSC column becomes sscFacts raw string) §8 composer paragraph updated (active-adornment read replaced with dark-switch notice); §8.3 row format reduced from 7 to 6 fields; adornment surface moved dark. Full history: ARIA_MCP_SPEC_CHANGELOG.md. 3.0.0: removed adornment queryability claims; recorded removal of stored-distillation sweep services and inline hydration contract. 3.1.0: a live sensitivity grant floors filings as well as lifting reads (§ 12.4). 3.2.0: the floor covers every filing verb, with or without a sensitivity argument (§ 12.4). 3.3.0: § 6.6 states estate selection as a launch-time fact and makes --in-memory a transient open in both ports and both binaries (no federation identity, no charter drawers); § 8.3 states the 120 of the subject contract as Unicode scalars. 3.4.0: v2 surface adoption (the v2 catalog is the only projected surface in both ports; the git tag ARIAv1-Terminus marks the last commit carrying the v1 dispatch surface, superseded by its v2 equivalents in ARIA_MCP_INTERFACE.md § 3.9.2. 3.5.0: recorded that ARIA_MCP_INTERFACE.md's tool catalog now documents four previously-undocumented operations) moot_memory_recall_transcript, moot_propose_contradictions, moot_help, and moot_monitoring_set; each operates under this document's existing recall, contradiction, and monitoring contracts and introduces no new behavioral invariant. 3.5.1: front-matter description updated to include the 3.4.0 entry that had been omitted; no contract change. 3.5.2: §12.5 coaching triggers wired to the v2 surface, all six §12.5 triggers are now active on the v2 dispatch path; the v2 envelope gains a hint slot (new contract addition per ARIA_MCP_INTERFACE.md §3.10.2); estate-provisioned coaching_calls and sticky_enabled are applied on the first dispatch call of each session. 3.6.0: moot_reclassify_fdc is a live v2 write path, the stub is replaced with the real classify-and-apply implementation; apply, mode, and limit arguments added; structuredContent.data carries the 18-field report; moot_estate_status data contract gains fdc_recalculation (current/missing/stale); the v1 InterfaceTools dispatch arm for moot_reclassify_fdc is retired. 3.6.1: § 8 distilled recall paragraph extended with the savings behavioral contract; § 8.9 gains distillation in the capability metadata list and two new invariant bullets. 3.6.2: § 8 distilled paragraph adds emitted-rows rule and privacy projection note; § 8.9 invariant bullet corrected: savings counts only emitted rows whose distilled body is present. 3.6.3: § 8 names the row scaffolding excluded from returnedTokens and the Swift row cap as the one cross-port divergence. 4.0.0 (BREAKING): the four work-packet operations are retired from the ARIA surface (§ 12.4's filing-floor rule no longer names moot_file_packet); see ARIA_MCP_INTERFACE.md § Changelog 4.0.0 for the removed operation list. 4.1.0: § 12.4 states the mutation-gate invariant: every memory-naming write verb resolves its target through the read path's sensitivity gate and refuses an above-ceiling target with the absent-id envelope; link gates both endpoints; nothing is written on refusal. 4.2.0: adds the default-off report_withheld global modifier and the conditional meta.withheldBySensitivity count. 4.3.0: adds moot_memory_get depth skim: a 512-byte source-order preview with completeness and budget flags. 4.4.0: § 8.3 states the subject contract as 120 grapheme clusters counted identically in both ports; Swift's String.count and the Rust locus_kit::drawer_store::subject_length helper are the two implementations. 4.5.0: moot_recall_similar joins the recall family as the paraphrase door over the whole-record LSA lane; it operates under the existing recall and sensitivity-ceiling contracts and introduces no new invariant. 5.3.0: § 7.3 one code per refusal situation across the ports; a seed file that fails to decode is the caller's argument problem. 5.17.0: § 6.1 both ports write the same number text in every reply byte, Swift's JSONSerialization form. 5.18.0: combines two development lines' changelogs, one carrying the Core AI and ONNX encoder work. 5.19.0: § 8.5.1 the server recall settings (recall.effort, recall.candidate_pick) and the two operations that show and set them; a set persists and reports the read-back, a value outside the set is an invalid argument, both are mutations. 5.20.0: § 8.5.1 a refused settings file is never rewritten; show reports the persisted value when it differs from the value in force. 5.21.0: § 8.5.1 each server recall setting has a status operation (a pure read, answered on a frozen serve) and a set operation (a mutation, refused on a frozen serve); the combined show-and-set operations are removed. 5.22.0: § 7.3 a frozen serve refuses exactly the mutation inventory refused set, by tool name, never by typed effect; an invalid argument rejected by the shared decoder carries the same message, allowed and correction in both ports, the top-level message being the data message; an unknown tool is Unknown tool: <name> in both ports. 5.23.0: § 7.3 readOnlyHint is true exactly for the frozen read set and false for every tool the mutation inventory refuses; every refused tool is typed write (moot_hunt_contradictions, moot_migration_run, moot_vault_export were read), so the capability digest moves with the inventory; data.path is JSONPath in both ports; an operation's own argument checks carry Swift's wording in both ports. 5.24.0: § 7.3 every caller instant is read against one accept set in both ports; every v2 refusal carries meta (build_id, capability_digest, catalog effect, completeness); the moot_file_memory subject-length refusal is one count-free form in both ports, so no wording exception remains; a nested element's fault names its full path. 5.29.0: § 12.4 an agent's erase never removes a memory that was ever accepted; the refusal is gate_refused naming the owner path, and the accepted reject message no longer offers contest. 5.29.1: the refusal names the owner, not the estate destroy; a gate refusal of an update is gate_refused in both ports. 5.29.2: § 9.2 names every sibling refusal. 5.30.0: the per-fact-kind quality level operations moot_fact_quality_level_status and moot_fact_quality_level_set. 5.21.0: § 8.0.0a moot_recall_shaped room scope (room with wing narrows every path; room without wing is invalid params). 5.22.0: § 7.3 a memory mutation the lifecycle gate refuses for the memory's current state is gate_refused carrying the actionable phrase, both ports, every memory-mutation operation; a committed mutation is never refused because derived state lost a race. 5.23.0: § 4.3 composed recall (moot_recall_composed): operators named per step, no presets; gather never ranks, select never reorders by score, bodies are read once for what is returned, every score column is reported per unit, a missing slot or unknown operator is refused. 5.31.2: combines two development lines (both changelogs kept). 5.31.3: § 8.0.0a states the room read's order, event time, content, then id, in both ports. 5.32.0: moot_estate_status reports where each loaded fact-chain model runs (fact_models), as it does the encoders. 5.34.0: the moot_erase_memory outcome values are tombstoned, tombstoned_partially and nothing_tombstoned; a non-public sibling under exportable-only is skipped and counted; community duplicate resolution runs under the owner's unlock. 5.35.0: community review lists and resolves under the caller's real unlock (the verified session's policy); records outside it are hidden from the session and skipped and counted (skippedCount) by the resolution. 5.36.0: review sessions are kept per caller unlock. 5.36.1: a resolution after an older drawer was raised out of the unlock answers refused (action-refused). 5.37.0: the Community grant authority is the live sensitivity unlock grant; the control endpoints serve on the community daemon; an owner session reviews up to the grant, a restricted exportable-only session never rises above .elevated; stable-provider operations keep the no-grant policy. 5.48.0: one EstateHost per served estate, the default included; the default is caller-owned and a mount is host-owned and closed on stop; no wire argument names a mounted estate (§ 6.6, § 11.7, § 12.3). 5.48.1: a comparison lens resolves its comparison estate only from the estates registered with the dispatcher, so a mounted estate is refused as lens_unavailable (§ 7.3, § 11.7). 5.49.0: the maintenance open that mootx01 upgrade runs reports the grant ids the offline migration chain left unconverted (§ 6.6); no catalog or wire change. 5.50.0: the memory list accepts the exportable selector (§ 3.1), a wire change; the catalog changes and its identity moves to deba9877389a3b615a2e2b3d23c7b020f2b1650ee9508f2a98a333e1a6bb4cbf. 5.51.0: the stable first-party provider has an in-process owner caller, the Swift `FirstPartyInProcessProvider`, which passes the daemon's admission and keeps the no-grant recall policy (§ 6.8, § 12.4, § 13.2); Swift only; no catalog or wire change. 5.52.0: the hosted-estate listing (§ 12.3) is one set in both ports, the default first, and each entry carries a dutyState; an additive wire key, so the catalog is unchanged and its identity stays deba9877389a3b615a2e2b3d23c7b020f2b1650ee9508f2a98a333e1a6bb4cbf. The Swift-only admin listing difference (§ 11.7) and the Rust open defect are removed. 5.52.1: the tabular shapes (§ 8.10) decide per Unicode scalar in Swift, matching Rust byte for byte; no wire or catalog change, catalog identity does not move. 5.54.0: moot_migration_confirm takes an optional winner and, with none, discards the listed disqualified candidates; moot_migration_run marks disqualified branches and never discards them; a refused discard id is the one orchestration refusal that carries CognitionKit's action text and is not retryable (§ 7.3); the catalog changes and its identity moves to 1108f5e64451bba24555d7cca57916867b0c4b3c673e2445f8f9477bd0d95841. 6.2.0: the memory adapter's ports are made the same: an estateID naming another estate is refused (-32602) in both ports; a wrong-typed or null argument is -32602 in the shared decoder shape; a storage failure is an isError result with a fixed text, not -32603 (§ 12.4); text works on Unicode scalars and splits on U+000A; a memory file is never empty, empty create or str_replace content is a runner refusal; no catalog change, catalog identity 1108f5e6 unchanged. 8.0.0: the live reply texts of the 26 ARIA v2 tools named in the Interface are pinned by one shared fixture read by both ports; argument checks report at their decode stage or their runner stage, stated in § 7.3, and a foreign estate_id is lens_unavailable on the 23 lenses of Interface § 8 and invalid_argument on the nine ordinary recalls, moot_memory_search, moot_memory_get and moot_file_memory; the subject contract is counted in grapheme clusters, with the file_memory refusal decode-stage; the composer-invariant grammars and the control lines carry open-defect labels BUG K-162 and K-181 to K-187, with no fix and no removal of specified text; no catalog change, catalog identity 1108f5e6 unchanged. 8.1.0: the ONNX Runtime library path is read from recall_compression.ort_library at estate open, for every ONNX model (§ 8.0.1, § 11.7); no wire or catalog change, catalog identity 1108f5e6 unchanged. 8.2.0: an in-memory estate a Rust host adds with EstateRegistry::register_inmemory_with joins the registry's estate map without lifting the default-estate gate (a direct estate_id naming it is refused, § 7.3); it is reached only as the comparison_estate_id of moot_lens_overlap and moot_lens_divergence and, when it is the only additional estate, as the moot_federated_recall source under a grant it has issued to the default estate; its EstateOpening decides whether it federates and whether its charter drawers are seeded (§ 11.7); the Rust registry's coordinators carry an identity folder, so a federating open of a durable estate no longer fails with IdentityFolderRequired; no wire or catalog change, catalog identity 1108f5e6 unchanged. 8.2.1: § 12.2 states the topology snapshot key rule (uppercase hyphenated estate id, case-sensitive read); documentation only. 8.3.0: reference-expansion limits are host-injectable (Interface § 14.1, § 14.2.1, § 14.4): Swift ToolDispatcher and FirstPartyProviderExecutor take an optional override and the Rust Dispatcher::with_reference_expansion_limits builder sets one; by default each loads the user's settings once at construction; the intent-span recall render output is unchanged; no wire or catalog change, catalog identity 1108f5e6 unchanged. 9.0.1: the Rust governor writes the topology snapshot under the uppercase hyphenated estate id, so the open-defect text in § 12.2 is removed; lowercase rows already written are not re-keyed, and mootx01 upgrade has no re-key step; documentation only, no wire or catalog change, catalog identity 1108f5e6 unchanged. 9.0.2: output instants of the fact, journal and contradiction fields are written as UTC whole seconds, rounded down (YYYY-MM-DDTHH:MM:SSZ), so the Rust fractional millisecond text is removed to match Swift; the rule is stated in § 6.1; stored stamps and the caller accept set are unchanged; catalog identity 1108f5e6 unchanged. 9.0.3: the ordinary fact search and fact timeline are stated as filing-time ascending, oldest first (§ 8.5, § 9.1), and the canonical query branch keeps its own stored-source-ID-then-fact-ID order; the journal tools are stated to read and write this server's own diary under the fixed agent mcp-agent (§ 14.2); documentation only, no wire or catalog change, catalog identity 1108f5e6 unchanged. 9.0.4: moot_propose_contradictions success data is the released catalog shape in both ports (analysis_ref, expires_at, candidates); the Swift results key is removed; expires_at is the hunt's cached expiry in UTC whole seconds and candidates keep request order (§ 9.4); the change is to the Swift success data only, with no input, refusal, catalog, schema or capability digest change; catalog identity 1108f5e6 unchanged. 9.0.5: the Rust port's renderings of a stored Drawer instant (memory get, list and search rows, recall, lens and contradiction rows, anchored fact source fields) read it as milliseconds only, matching the Swift port; a PATCH correction, with no stored record converted, no compatibility handling, no input, catalog or digest change; catalog identity 1108f5e6 unchanged. 9.0.6: wording only; team-role attributions and branch-workflow references are removed from the prose, with no behavior, contract, input, catalog or digest change. 9.0.8: the SQLite open of a serve, of a mount and of register_sqlite runs GeniusLocusKit's estate-format check on an existing non-empty file before geometry normalization, before the store opens and before any migration write (frozen or not), refusing an absent, older or newer format stamp; the refusal writes no stamp, runs no normalization or migration chain and records no parked error, so the estate's contents and stamp are unchanged; § 6.6, § 7.3 and § 11.7 state it; a PATCH correction of the frozen-open wording, with no wire, input, catalog or digest change; catalog identity 1108f5e6 unchanged. 9.0.9: the serve open and the mount open of a SQLite estate refuse a request whose at-rest posture (plaintext or encrypted) contradicts the estate file, before anything is written, with three refusals (§ 6.6, § 7.3, § 11.7); register_sqlite takes no posture and has nothing to compare; a PATCH implementing an existing rule, with no wire, input, catalog or digest change; catalog identity 1108f5e6 unchanged."
spec_type: protocol
authors: MOOTx01 maintainers
relates_to:
  - ../concepts/MOOTX01_AND_ARIA_CANON.md (the definitions this spec projects from)
  - ARIA_MCP_INTERFACE.md (the wire/interface companion)
  - AriaLexiconLib (the grammar this spec projects onto MCP)
  - ../validation/DESIGN_CONSTRAINTS.md (C-1, why the substrate stays model-independent)
---

# aria-mcp Specification: ARIA Behavioral Contract

### Explicit memory-get Skim

`moot_memory_get(depth: "skim")` applies the complete Distiller followed by
source-order `PassageViews.skim` with a fixed 512 UTF-8 byte target, only after
the existing read authorization gates. It does not activate orderReducer,
alter stored content, or change search ranking. The wire carries preview text,
`complete` and `budgetHonored` flags, and a 🌱 savings line; it never
carries the omitted tail or the underlying complete view. An oversized first
dependency group is returned intact and flagged, not silently truncated.
Other depths retain their existing behavior. This explicit memory-get option
does not apply Skim automatically to `moot_recall_distilled`.

This specification defines what ARIA means and which behaviors an ARIA MCP
server guarantees. The companion
[ARIA_MCP_INTERFACE.md](ARIA_MCP_INTERFACE.md) owns the concrete
tool names, arguments, wire schemas, public types, request and response
examples, package map, and conformance commands.

This 2.0.0 revision is the adopted consolidation of the pre-2.0.0
ARIA_MCP_SPEC.md/ARIA_MCP_INTERFACE.md (history preserved in
[ARIA_MCP_SPEC_CHANGELOG.md](ARIA_MCP_SPEC_CHANGELOG.md)) and
[ARIA_VERB_FAMILIES.md](ARIA_VERB_FAMILIES.md); the drafting record lives in
the archived proposed ARIA specification and interface pair.

## Contents

1. [Document authority](#1-document-authority)
2. [Normative conventions](#2-normative-conventions)
3. [ARIA language model](#3-aria-language-model)
4. [Instance and dispatch model](#4-instance-and-dispatch-model)
5. [Release profiles](#5-release-profiles)
6. [Server and transport behavior](#6-server-and-transport-behavior)
7. [Shared tool behavior](#7-shared-tool-behavior)
8. [Recall and result behavior](#8-recall-and-result-behavior)
9. [Knowledge and lifecycle behavior](#9-knowledge-and-lifecycle-behavior)
10. [Session behavior](#10-session-behavior)
11. [Resident lifecycle](#11-resident-lifecycle)
12. [Auxiliary HTTP behavior](#12-auxiliary-http-behavior)
13. [Conformance](#13-conformance)
14. [Design rationale](#14-design-rationale)
15. [Source disposition](#15-source-disposition)
16. [Changelog](#changelog)

## 1. Document authority

### 1.1 Scope

ARIA is the Augmented Recall and Inference Architecture. It is reached through
three consumption surfaces:

1. the `aria-mcp` server;
2. the Native API exposed by the SDK; and
3. the embedded library described by `ARIA.md`.

This document specifies the behavioral contract of the first surface. ARIA is
always the MCP server and never acts as an MCP client.

### 1.2 Division between Spec and Interface

| Question | Owning document |
|---|---|
| What does the operation mean? | Spec |
| Which state transitions and invariants apply? | Spec |
| What must happen on failure or partial success? | Spec |
| Which release profile contains the behavior? | Spec |
| What is the tool, argument, field, or endpoint called? | Interface |
| What is its JSON, text, or public-type shape? | Interface |
| Where is it implemented and how is it tested? | Interface |

Where the two documents appear to disagree, the Spec owns semantics and the
Interface owns representation. A discrepancy is a conformance gap; neither
document silently overrides the other.

### 1.3 Canonical dependencies

- [MOOTX01_AND_ARIA_CANON.md](../concepts/MOOTX01_AND_ARIA_CANON.md) defines MOOTx01, the ARIA grammar,
  instance mode, and API mode.
- [ARIA_LEXICON.md](../concepts/ARIA_LEXICON.md) defines the lexicon and naming discipline.
- [GENIUSLOCUSKIT_SPEC.md](GENIUSLOCUSKIT_SPEC.md) defines the estate verb surface ARIA dispatches to.
- [LOCUSKIT_SPEC.md](LOCUSKIT_SPEC.md) defines drawer, tunnel, KGFact, adjective, lineage, and
  state-transition semantics.
- [NEURONKIT_SPEC.md](NEURONKIT_SPEC.md) defines the analysis and autonomous duties ARIA hosts.
- [MOOT_MGR_SPEC.md](MOOT_MGR_SPEC.md) defines the separate GUI control and monitoring surface.
- [DESIGN_CONSTRAINTS.md](../validation/DESIGN_CONSTRAINTS.md) defines the model-independence
  constraint.

## 2. Normative conventions

The key words **MUST**, **MUST NOT**, **SHOULD**, **SHOULD NOT**, and **MAY**
carry their ordinary standards-document meaning.

The following labels distinguish material that previously appeared in the
same prose register:

- **Normative**: required for conformance.
- **Release profile**: required only in the named release.
- **Rationale**: explanatory and non-normative.
- **Sample**: an illustrative serialization. Literal text is normative only
  when the surrounding section says it is byte-exact.

There is no "known gap" category: this specification leads and code follows.
An observed port or surface that differs from this document is a defect
against it, tracked in the conformance backlog, never documented here as an
alternate contract.

Requirements live in this document or the companion Interface. Changelog
entries explain history; they do not establish requirements by themselves.

## 3. ARIA language model

### 3.1 Grammar

Every ARIA call is one verb applied to one noun, optionally constrained by
adjectives. The vocabulary is fixed at design time.

The nine verbs are:

- caller-driven: `capture`, `recall`, `mutate`, `withdraw`, `expunge`,
  `reanchor`, and `learn`;
- substrate-driven: `propose` and `associate`.

The canonical noun is the drawer. Seven storage shapes are facets or residue
of it: tunnel, KGFact, vector, diary entry, proposal, association, and learned
reference.

The four adjective categories are state, trust, sensitivity, and
exportability. Confirmation is carried as a distinct operational axis on the
external memory surface.

Exportability also works as a list selector. `moot_memory_list` with
`filter: exportable` lists only drawers whose exportability is public, the same
gate the exportable filter applies to memory search. The selector narrows the
listing and does not widen what the caller may see. `moot_memory_get` takes the
same optional `filter: exportable` in both ports: with it, an id whose drawer
is not public answers the same absent-id envelope as an unknown id, so the
reply never shows that a private drawer exists. A session that is already
exportable-only reads the same with or without the filter. Status: not built
in either port yet.

### 3.2 Acceptance matrix

| Noun | Accepted verbs |
|---|---|
| Drawer | capture, reanchor, mutate, withdraw, expunge, recall |
| Tunnel | capture, mutate, withdraw, expunge, recall |
| KGFact | mutate, withdraw, expunge, recall |
| Vector | none; substrate-managed |
| Diary entry | recall |
| Proposal | mutate, withdraw, expunge, recall |
| Association | mutate, expunge, recall |
| Learned reference | learn, mutate, withdraw, expunge, recall |

The acceptance matrix is the internal language contract. A caller does not
discover at runtime whether a verb applies to a noun.

### 3.3 Projection onto MCP

The internal ARIA grammar projects onto MCP primitives:

| MCP primitive | ARIA element | Role |
|---|---|---|
| Tools | Caller-driven verbs | Mutations and queries |
| Resources | Nouns and their facets | Live read surface and subscriptions |
| Prompts | Recall and synthesis recipes | Discoverable parameterized patterns |
| Sampling | BrainKits borrowing the caller model | Model-independent enrichment |
| Elicitation | Human gates | Proposal, promotion, and write-back review |
| Tasks | Long-running calls and recipes | Durable deferred execution |
| Completions | Grammar and reference data | Legal argument completion |
| Notifications and logging | Substrate-driven verbs and audit events | Propose, associate, taxonomy, and audit emission |

`propose` and `associate` MUST NOT appear as caller tools. They are emitted by
the substrate and surface through notifications and audit channels.

### 3.4 External language organization

The AI-client surface uses task-oriented `moot_*` tool names rather than the
internal verb–noun spellings. It is organized into six families, each moving
from broad Tier 1 behavior to narrow Tier 3 behavior:

1. Recall: survey, focus, pinpoint;
2. Capture: intake, filing, assertion;
3. Lifecycle: circulation, belief, disposition;
4. Lenses: climate, frame, anchor;
5. Maintenance: renewal, sweeps, surgery; and
6. Utility: presence, orientation, operations.

The complete name, argument, response, and follow-up catalog lives in the
Interface. Family placement is navigational; it does not create a new noun,
verb, permission, or state transition.

### 3.5 One catalog source

Every tool definition this kit serves comes from one catalog source, in both
ports. The source's location and format are in Interface § 4.4; neither port
keeps a definition table of its own (ADR 0041).

- **The source is the only place a definition is written.** A definition is a
  tool's identity, public name, effect, description, help intents and example,
  input and output schemas, provenance, required capabilities, annotations and
  lane membership. Neither port writes any of these in code. Each port reads its
  lane's generated catalog.
- **Each lane gets its own generated catalog.** The generator makes one catalog
  per lane from the source before the build, and each port compiles it into the
  binary. Nothing assembles, merges or routes catalogs at run time. The lanes
  keep their own contract, catalog, admission and lifecycle. Choosing within a
  lane at serve time is unchanged: an operation that requires a capability the
  serve does not enable (for example `vault`) is left out, as today.
- **Lane membership is a flag, never a default.** Each definition names the
  lanes that serve it, and a definition that names none is a source error. The
  lanes are `mcp` (the MCP tools), `first_party` (the stable first-party
  provider, FIRST_PARTY_PROVIDER_SPEC) and `http` (the public HTTP JSON lane).
  One definition serves several lanes only when they share every part of it.
- **The public HTTP JSON lane takes only read-only definitions.** A definition
  on `http` must be marked read-only, and a read-only definition has effect
  `read`. No definition is on `http` at this version. Its three read endpoints
  (§ 12.1) are not catalog operations and do not change.
- **The read-only mark is the advertised hint.** `tools/list` advertises the
  source's read-only mark as `readOnlyHint`, and its destructive and open-world
  marks as `destructiveHint` and `openWorldHint`. § 7.3's rule still holds:
  `readOnlyHint` is `true` exactly for the mutation inventory's frozen read set,
  and each port's test of that equality stays.
- **The first-party lane carries its contract in the source.** The lane header
  holds the provider name, contract version, ARIA version, ordered capability
  list, and each older admitted tuple with its digest. Changing a first-party
  definition moves the provider's capability digest. A digest is pinned to its
  contract version, so the change also names a new contract version under
  FIRST_PARTY_PROVIDER_SPEC § 4. Admission rules for older tuples are behaviour,
  not definitions, and stay in code.
- **Some tools are not catalog operations.** These are the community and product
  tools a host registers on an authenticated lane, and the opt-in `memory`
  adapter (Interface § 4.1). The source does not hold them.
- **Moving the definitions into the source changed nothing a caller can see.**
  It was a no-op on every lane, and these checks keep it so:
  - the MCP capability digest with the vault capability on equals
    `Registry/aria-v2-selected-release.json`'s `catalogIdentity`. With the
    capability off, the digest equals the value pinned before the move;
  - the first-party provider advertises contract 1.3.0 with its 28 operations
    and the capability digest pinned for that contract;
  - every projected tool's annotations are unchanged;
  - the HTTP JSON routes answer the same;
  - all 32 files in `packages/kits/AriaMcpKit/Tests/Conformance` pass in both
    ports, with none edited;
  - the `tools/list` fixtures in `distribution/plugin/tests/fixtures` are
    unchanged.

  If a check differs, the source or the generator is wrong; the check stays
  as it is.
- **Real changes go through the source.** These include a
  verb added to another lane and MCP 2026-07-28 fields. Each one ships in its
  own release with its own ADR and moves its lane's digest.

## 4. Instance and dispatch model

### 4.1 MOOTx01 instance

A full MOOTx01 instance is GeniusLocusKit plus NeuronKit and CognitionKit.
ARIA addresses the substrate through GeniusLocusKit and MUST NOT bypass it for
writes.

### 4.2 Write path

All writes target GeniusLocusKit. GLK stores content once as a canonical
LocusKit Drawer and advances CorpusKit's derived indexes for the same Drawer
ID through QueueKit over PersistenceKit. ARIA calls only the GLK verb surface;
GLK owns content-source adaptation and coordination.

### 4.3 Recall lenses

Recall is hybrid by default: LocusKit spatial and graph retrieval plus
CorpusKit BM25 and vector retrieval. All lanes return canonical Drawer IDs.

A caller MAY narrow a read to CorpusKit-only or LocusKit-only. A lens narrows
the read over the same drawers; it does not create a second content store or
change the write path.

A read MAY also be scoped by identity: `moot_recall_scoped` names a cue, the
substrate turns the cue's corpus hits, the source memories of the facts the
cue reaches (by fact vector and by fact BM25), the memories that state those
facts, and the tunnel far-ends of the hits and fact sources into an explicit
drawer-id scope (LOCUSKIT_SPEC B-11b), and the question is recalled
inside that scope alone. The scope is discovered by the substrate from the
cue; the caller names no wing, room or id. Passage chunking and the standalone CorpusKit
`Chunk`/`ScoredChunk` compatibility surface remain outside a MOOTx01 instance.

A read MAY also be composed: `moot_recall_composed` names the operator for
each step and has no presets (DECISION_REVISION_TRACE_RECALL, COGNITIONKIT_SPEC
§ 4.9). Gather collects id sets from existing recall doors and from tunnel
walks of named kinds out of anchor memories; the sequence orders the rows the
caller's filter admits and splits them into units; select scores units, keeps
them by threshold, applies explicit revisions and picks; return hydrates the
picked units. The door MUST hold five invariants in both ports: gather never
ranks; select never reorders by a score (a score decides membership only, and
the pick reads the sequence's order); bodies are read once, for what is
returned, within the per-unit budget; every score column read is reported per
unit by name, and a column whose source is absent is reported as absent; and a
configuration missing a required slot (`gather`, `sequence.key`,
`select.pick`), naming an unknown operator, or thresholding a column it does
not request is refused, never defaulted. `end_date` is the as-of bound: rows
after it are never gathered into a unit. Literal arguments and the result shape
are in the Interface (§ 5.2).

### 4.4 API-mode fleet

API mode routes calls across separately configured instances. QueueKit over
PersistenceKit supplies per-database operation and cross-database coherence.
Fleet routing is distinct from the read lenses of one GLK instance.

Direct tool calls address the default estate. Cross-estate reads use the
grant-authorized federation surface; lens comparison tools retain their
explicit comparison-estate argument.

## 5. Release profiles

### 5.1 v1.0: full resident instance

The v1.0 profile includes:

- one full MOOTx01 instance;
- resident loopback HTTP as primary transport;
- stdio as fallback;
- the caller-driven tool surface plus status/orientation;
- GLK-only writes and hybrid recall with optional narrow read lenses;
- the schema-version, local-owner credential, and write-policy seams;
- automated client configuration and resident service registration;
- the autonomic governor and standing-signal scheduler; and
- resources and prompts advertised where supported, with tools as the common
  client denominator.

### 5.2 v1.1: narrow instances and fleet routing

The v1.1 profile adds narrow-instance provisioning, API-mode fleet routing,
remote HTTPS, OAuth/scoped tokens, and the richer resource, subscription,
prompt, and completion surface.

### 5.3 v2 and beyond

v2 adds native clients over the resident daemon. Later profiles MAY add
sampling, elicitation, durable MCP tasks, and remote multi-tenant operation.
Their exact release placement remains non-normative until promoted into a
release profile.

## 6. Server and transport behavior

### 6.1 Transport independence

One dispatcher and one tool router serve both transports. Tool handlers MUST
NOT depend on whether the request arrived by HTTP or stdio. Only JSON-RPC
crosses the protocol wire; diagnostic logging goes to stderr.

The two ports write the same JSON text for a number in every reply byte: the
JSON-RPC frame and the serialized `structuredContent` block. The Swift port is
primary; its `JSONSerialization` text (a double as C `%.17g`) is the form, and
the Rust port writes it too (ARIA_MCP_INTERFACE.md § 2.3). Object key order is
not part of the contract, except in the 200 bodies of the read snapshots (§ 12.5;
ARIA_MCP_INTERFACE.md § 13.1).

A v2 write success reply carries only ids the server minted, values the server
chose or changed on the call, and counts, receipts or computed results. A value
equal to a call argument, or a pure function of one, is never returned, except a
join key a per-item result needs when request order cannot join it. A
value the server defaults is returned only when its argument was omitted. The
envelope is unchanged, and the first-party provider's write replies are the
same. The scored `moot_reclassify_fdc` apply refuses one source id named under
two results (`invalid_scored_selection`), so each row's `id` is its join key and
no per-row source revision digest or result id is returned.

The six output instant fields listed in ARIA_MCP_INTERFACE.md § 2.3 (fact, journal
and contradiction fields) are written by both ports as UTC ISO 8601 at whole-second
precision, `YYYY-MM-DDTHH:MM:SSZ`, with no fraction. A stored millisecond stamp is
rounded down to the second: the fraction is dropped, and a negative stamp rounds
toward the earlier second, so -1 ms renders `1969-12-31T23:59:59Z`. This paragraph
fixes the form of those six fields. Stored millisecond stamps and the accept set for
caller-supplied instants (ARIA_MCP_INTERFACE.md § 16.1) are unchanged.
The stored stamp behind each of those six fields is read as milliseconds only;
no magnitude test selects a seconds reading (changelog 9.0.5). This clause
covers those six fields only.

### 6.2 Resident loopback HTTP

The primary v1.0 server binds to loopback and accepts JSON-RPC 2.0 over HTTP
POST. SSE is the server-to-client streaming channel. The resident owns the
whole vertical and therefore also owns the autonomic governor's tick loop
(NeuronKit `AutonomicGovernor`).

Remote/multi-tenant HTTPS and OAuth are not part of the local v1.0 profile.

The plain-lane boundary: the transport binds `127.0.0.1` only, and its plain
lane has no authenticator. Any local process that can reach the port can call
every tool the estate posture allows. The Host and Origin guards below refuse
requests a browser carries from a non-loopback site; they do not tell one local
process from another. The authenticated first-party lane (§ 6.7, § 6.8) exists
only when the host supplies its authenticator (Swift `FirstPartyAuthServer`);
with none, its paths answer 404. A host that serves the plain lane must not
expose the port beyond loopback.

The server serves through ServingLib (SERVINGLIB_SPEC § 4): the JSON-RPC and MCP
framing, the Host and Origin guards, the gate and its liveness monitor below, and
the first-party lane protocol (§ 6.7, § 6.8) under mootx01's host profile. The
tool router, dispatcher, catalogs and handlers stay in this kit, with the
routing order, the mootx01 profile builder (Swift `ServingProfile.mootx01`,
Rust `mootx01_serving_profile()`) and the real clock the gate's monitor reads
(Swift `SystemServingClock`, Rust `Instant::now`).

Guards and refusals (ARIA_MCP_INTERFACE.md § 2.5):

- The Host guard runs first, then the Origin guard, on every method and on
  both lanes, before any route. A present non-loopback Host is refused 421
  before any body byte is read. After such a 421 with declared body bytes
  unread, the server shuts the write side and drains the body for at most 1 s,
  so the client reads the reply. A leading LF or a trailing CR in Host closes
  the connection with no reply (LoopbackHTTP's refusal), not 421.
- A foreign Origin is refused 403; in Swift that includes the first-party
  lane. In Rust the first-party path answers 404 after both guards.
- The shed 503 and the SSE-capacity 503 are written through ServingLib's
  `shedResponse()` and `capacityResponse()` (Rust `shed_response` and
  `capacity_response`).

The shared `Tests/Conformance/loopback_host_vectors.json` (59 rows) stays in
this kit, and its readers call ServingLib's Host check.

#### Gate liveness

The HTTP request gate (ServingLib's `ConcurrencyGate` in both ports) is full
when it refuses a connection: its depth is at
`maxConcurrent + maxQueued` and the server answers 503. That shed state is the
whole liveness test. A wedged server releases no slot, so a retrying client
drives the depth to capacity, and every later connection is shed.

A liveness monitor (ServingLib's `GateLivenessMonitor`, both ports) watches
the gate's events and nothing else; it has no timer and no thread, and reads
the clock this kit hands it:

- A shed with no stall open opens one at that instant. A shed at or after the
  bound past the stall's start reports the stall, once.
- An admission (the gate accepted a connection, so it is not full) closes the
  stall.
- A completion (a request released its slot, so the gate made progress)
  closes the stall.

The report therefore fires on the first shed at or after the bound, not at the
bound itself, and at most once per stall; a stall closed by an admission or a
completion and opened again by a later shed can be reported again. The report
is the typed failure `GateLivenessFailure`: the bound, how long the gate had
been stalled at the report, and the gate's `maxConcurrent` and `maxQueued`.

The bound is 900 s (`GateLivenessMonitor.defaultBound`, Rust
`GateLivenessMonitor::DEFAULT_BOUND`). The longest legitimate single request is
a model load. A load has no time limit: it ends on its answer or its child's
exit (MODELRUNTIMEKIT_SPEC.md § The model worker program; ADR 0056). A load from
the compiled cache takes seconds (J-v23 on the NPU, 9.7 s); a compile has been
measured at 9,415 s. The bound covers a load from the cache because Rust
serializes tool dispatch behind one dispatcher mutex, so one such call can hold
every completion for its whole length, and a healthy full gate can go that long
without one. A load in a tool call never compiles. Install and upgrade compile
every installed model ahead of use, and a unit whose compiled entry is missing
is compiled ahead, out of any request, while the model runs lower or waits
(MODELRUNTIMEKIT_SPEC.md § The model worker program, Models compile at install,
not on first use). Core AI never recompiles on its own while the entry is in
place, and a purged engine program is cleared and compiled ahead, not loaded
again (MODELRUNTIMEKIT_SPEC.md, When an entry goes missing). So the bound covers
every load a tool call makes.

The report hook runs on the thread that offered the connection to the gate
(the accept thread), after the monitor's lock is released and never while the
gate's lock is held. It MUST NOT block. With no reporter installed nothing is
reported and the gate behaves as it does without a monitor.

The kit never exits on a report. The exit, its exit code and the last-exit
report belong to the host that installs the reporter; the kit sets none of
them. The exit code belongs in the host's SPEC, and this
SPEC names none.

### 6.3 Stdio fallback

The fallback transport uses newline-delimited JSON-RPC over stdin/stdout. It
supports the same dispatcher methods and tool behaviors. It is appropriate for
tests, proof-of-concept use, and migrations. An ephemeral stdio process does
not run the autonomic governor.

### 6.4 Stdio-to-HTTP bridge

The bridge reads one newline-delimited JSON-RPC frame, POSTs it to the resident
daemon, and writes one response frame. It performs transport adaptation only.
Its forwarding core is ServingLib's (SERVINGLIB_SPEC § 4, item 5); `mootx01
proxy` is the command that runs it. It forwards nothing until the responder at
the endpoint passes ServingLib's responder check, a challenge the daemon answers
with a per-launch token only the user can read (SERVINGLIB_SPEC § 4, item 5;
ADR 0266). Every daemon the bridge can target answers it on its loopback lane.

For every inbound request carrying an `id`, the bridge MUST produce exactly
one outbound response. A response it synthesizes carries the request's `id`.
A body it relays, 2xx or not, is exactly one JSON-RPC response object (no
array, no second value) holding no raw CR or LF, and its `id` equals the
request's `id` as a JSON value, type included (`1` is not `"1"`). The bridge
writes it with one trailing LF. A body that fails any of these is not relayed:
the request gets `-32603` `proxy: invalid response frame` (SERVINGLIB_SPEC § 4,
item 5; ADR 0266). It synthesizes JSON-RPC `-32603` for:

- a transport error;
- status 0 or an unreadable HTTP status line;
- a non-2xx response with an empty body;
- a non-2xx response with a non-JSON-RPC body;
- a reply body over 4 MiB (`proxy: response too large`); or
- a body that is not one valid response frame for the request
  (`proxy: invalid response frame`).

Nothing is ever relayed for a notification, whatever the status or the body,
and notifications produce no reply on any failure path. The bridge is stateless
per frame. If session headers are added later, restart recovery MUST be added
at the same time.

The bridge caps each frame and its accumulation buffer at 4 MiB and permits at
most 16 forwarded frames in flight. Oversized frames are dropped and logged;
the seventeenth concurrent frame waits rather than being dropped. A daemon
reply is a frame under the same 4 MiB cap: the transport stops reading at one
byte over it.
Status: not built in either port; the bridge relays the body as sent and
compares no `id`.

### 6.5 Installation and client connection

`mootx01 install` performs guarded configuration merges, preserves existing
client entries, registers the resident service, and requests required client
restarts. Manual stdio configuration remains the fallback. Remote custom
connectors belong to the v1.1 profile.

### 6.6 Estate selection and the in-memory posture

Estate selection is a launch-time fact, never a wire argument: no MCP client
can name an estate, and no environment value names one either. A server
process resolves exactly one estate from the estate catalog before it accepts
a frame: the active record by default, a registered record by name with
`--db <name>`, or, with `--db <dir>/<name>`, the registered record whose
directory that path names (the canonical paths match) and otherwise a
transient record attached at `<dir>/<name>/` for this process only. A path is
checked against the registered records first, so naming a registered estate's
directory never attaches a transient record over it.

The RECORD decides the posture, and the posture decides three things
together: whether the open establishes the estate's Ed25519 federation
identity, whether its identity key store is the platform Keychain (Swift) or
a key file in the identity folder under the product configuration directory
(Rust), or an in-memory one, and whether the seven default wings and their
charter hint drawers are seeded. A registered record takes all three; a
transient record takes none of them and holds exactly what was imported into
it.

`--in-memory` selects the in-memory backend and is always served as a
transient estate, whatever the record it resolved. The catalog is still
opened and the record still resolved first, so a `--db` that names no estate
is refused before the backend is chosen, but nothing that would outlive the
process is established: no federation identity, and no charter drawers in the
candidate pool. This is one rule across `aria-mcp` and `mootx01 serve`, in
both ports. A measurement run over an in-memory estate therefore sees the
pool it imported and nothing the server added.

Mounted estates (§ 11.7) are launch-time facts as well. The host application
resolves each mounted estate from the estate catalog and passes it to the
resident serve beside the selected estate. No wire argument names a mounted
estate: a call whose `estate_id` names one is refused as an unknown estate.

The maintenance open that `mootx01 upgrade` runs is a host operation, not a
serve. It never seeds the default wings or minters. The Rust entry point
`new_sqlite_for_maintenance_with_report_at` (Interface § 14.2.1) opens at the caller's instant, in epoch
milliseconds, reads no clock of its own, and wires semantic recall at that instant; GeniusLocusKit's deferred
room-rollup recovery runs then too when the estate's `merkle_rollup_pending` meta is `1`
(Interface § 14.2.1). A serve open never runs that recovery before it listens: the serve answers at once and
GeniusLocusKit runs the recovery as a background duty (GENIUSLOCUSKIT_SPEC § Calm scheduling, Root rebuild at a
serve open). Before it opens the store, the Rust maintenance open identifies the file as an estate, and writes nothing to
the estate file or its `-wal` until it has. A zero-length main file is refused before any key is written, as is a
zero-length main file beside a `-wal` that is not empty. A plaintext file is identified at once. For a ciphertext
file it first restores the install key through PersistenceKit's `restore_estate_install_key`, from the opening's
backup or else the platform default backup, which writes only key custody (`db.key` and its backup record). It then
admits the file again under the loaded key and identifies it read-only. A file that is not an estate is refused with
its contents unchanged; at most a `db.key` that opens it is left behind. The Swift port has no maintenance open of
its own here (the Swift upgrade runs GeniusLocusKit's migration catalog). Status: the identify-first open is not built; the Rust
maintenance open opens the store directly under the plaintext configuration. PersistenceKit's
`restore_estate_install_key` is on develop; the AriaMcpKit change that builds this open on it is not (ADR 0323). The maintenance open converts nothing: it runs no migration chain, and an estate that is not at
the current format is refused and keeps its stamp. The report it returns is always the empty default. Conversion
is GeniusLocusKit's upgrade routine, run by `mootx01 upgrade`. The
serve, mount and one-shot dream opens of a SQLite estate refuse a request whose at-rest posture
contradicts the estate file, except in the encryption-pending state (§ 7.3). The serve and mount opens refuse a
format stamp that is not the current one, in the Rust port (§ 7.3). At-rest posture here means
whether the estate file is encrypted. It is not the estate posture of the
paragraphs above.

### 6.7 Authentication profile

The v1.0 local-owner profile centralizes credential and write-policy checks at
one boundary. The v1.1 profile replaces the trivial local credential seam with
owner identity, scoped tokens, and OAuth where required.

### 6.8 In-process first-party entry

The stable first-party provider has a second caller that crosses no transport:
the process that owns the estate. In the iOS and iPadOS app that
process is the app itself, which holds its estate through MootBridge and runs no
daemon. The Swift `FirstPartyInProcessProvider` serves that caller. It is
first-party by construction, not by credential, since only code that already
holds the open estate session can construct it.

Its calls pass the same admission as the authenticated first-party endpoint:
name membership, then the compatibility tuple, then each older admitted tuple
held to its own argument grammar, then the recall-policy narrowing. Recall is
bounded by the same no-grant authority, so the owner context starts at the
`.noGrant` policy and the owner's sensitivity unlock grant does not lift the
stable provider's operations (§ 12.4). The owner context is minted once per
instance, and no parameter chooses or widens the recall policy.

The entry is not an MCP tool: it adds nothing to `tools/list`, and it does not
move the selected catalog, the capability digest or the provider's contract
version.

The owner context reviews tunnels as the trusted user at the no-grant policy (§ 12.5).

The behavior is specified in FIRST_PARTY_PROVIDER_SPEC.md § 2.1 and the symbols
in FIRST_PARTY_PROVIDER_INTERFACE.md § 2 ("In-process owner entry (Swift)"). The
entry is Swift only; the parity statement is in § 13.2.

## 7. Shared tool behavior

### 7.1 Common arguments

The Interface defines the exact schemas. Behavior shared across the surface:

- `estate_id` (a UUID) may name the served estate where the tool accepts it;
  it never selects another estate (§ 6.6), and naming any other estate is
  refused;
- `teachme: true` returns a guide before any runner or estate access (open
  defect, both ports: no selected operation declares or intercepts it;
  Interface §3.2, §17);
- `mode` declares an advisory session bundle; and
- infrastructure fields such as lattice anchor plumbing, embedding model,
  capture channel, and actor identity remain server-owned unless an interface
  section explicitly exposes a subject-matter field.

LocusKit and GeniusLocusKit id-column lookups use LocusKit's shared id lookup
in both ports (`LocusID.spellings` / `LocusID.key`, `StoragePredicate.idEq` /
`idIn`; Rust `locus_kit::id_binding`; LOCUSKIT_SPEC § ID binding). A UUID
reference matches either port's stored spelling; a non-UUID text id matches
only the text as given. This includes mutation targets, tunnel endpoints,
fact sources and successor drawers, and ids used to join lens rows. A lower
mutation receives the id text of the admitted drawer exactly as stored, and
new tunnel endpoints and fact-source references carry that stored text. No
lookup rewrites stored ids. Wire UUIDs remain canonical lowercase. Native
integrations use LocusKit's lookup directly; AriaMcpKit exposes no separate
spelling helper (Interface § 15).

`moot_lens_successors` resolves the caller's anchor through the shared estate
read and passes the found drawer's stored id text unchanged to the existing
CognitionKit recipe. A missing drawer retains the recipe's canonical caller-text
anchor; it is not a storage failure. A failure of this anchor-identity read is
`lens_unavailable`, "The requested lens operation is unavailable in the selected
estate.", `retryable: false`, in both ports. Argument validation and estate
admission retain their existing paths; only this new read uses that failure
conversion. Ranking, traversal counts and limits remain the recipe's.

### 7.2 Omit-to-default

Optional primitive arguments use omit-to-default semantics. A caller requesting
the default omits the key. A present JSON `null` is invalid unless the
individual schema explicitly assigns it meaning.

### 7.3 Failure representation

Malformed JSON-RPC, unknown methods, invalid parameters, and unresolved routing
are protocol errors. Once a valid tool call reaches a runner, expected substrate
refusals and unexpected runner failures return an MCP tool result with
`isError: true`, preserving the call ID and error text for the client. Unexpected
runner failures are also logged to stderr.

"Invalid parameters" are what the shared argument decoder rejects: a missing or
null argument, a wrong type, a malformed value, and a conflicting selection. A
check a runner makes after decode is a refusal, not a protocol error: an unknown
preset or composition, an unavailable estate, and an empty cue are `isError`
results with the code `invalid_argument`, retryable false, in both ports. A
foreign `estate_id`, one that names another estate, is refused with
the text "The requested estate is not available to this caller.", retryable
false, in both ports. Its code is `lens_unavailable` on each of the 23 lenses of
Interface § 8, and `invalid_argument` on each of the nine ordinary recalls
(`moot_recall_precise`, `moot_recall_temporal`, `moot_recall_connected`,
`moot_recall_shaped`, including its explicit-signal form, `moot_recall_scoped`,
`moot_recall_composed`, `moot_recall_distilled`, `moot_recall_vague`,
`moot_recall_walk`), and on `moot_memory_search`, `moot_memory_get`,
`moot_file_memory`, `moot_memory_list`, `moot_hunt_contradictions`,
`moot_propose_contradictions` and the seven memory-mutation verbs
(`moot_update_memory`, `moot_withdraw_memory`, `moot_erase_memory`,
`moot_confirm_memory`, `moot_move_memory`, `moot_link_memories`,
`moot_review_tunnel`). On `moot_file_memory`, `moot_memory_get` and
`moot_memory_search` the check runs before any other refusal the runner makes,
the not-found refusal for a memory above the sensitivity ceiling included. On
`moot_memory_list` and `moot_hunt_contradictions` it runs first after decode; on
`moot_propose_contradictions` it runs before the analysis-reference lookup
(Interface § 9.2). On the seven memory-mutation verbs it runs first after
decode, before every other refusal the runner makes, the user-only `accept`,
`confirm` and activation refusals and `memory_not_found` included (Interface
§ 7). Interface § 16.1 and the operation Errors entries name the
stage of each refusal. The shared argument-error fixture
(`Tests/Conformance/aria_v2_argument_error_parity.json`) pins decode-stage
errors, and the shared refusal fixture
(`Tests/Conformance/aria_v2_refusal_meta_parity.json`) pins runner-stage
refusals for the recall verbs and the memory tools, and it pins the
foreign-estate refusals of the memory verbs (`moot_file_memory`, `moot_memory_get`,
`moot_memory_search`, `moot_memory_list`, `moot_hunt_contradictions`,
`moot_propose_contradictions`), the nine ordinary recalls,
the 23 lenses and the seven memory-mutation verbs (Interface § 7).

An operational refusal names ONE code per situation, and both ports emit the
same code and message for the same situation: a typed orchestration lower
failure is `orchestration_unavailable`; a lower read failure on any of the nine
ordinary recalls, a failed read of the rows the recall displays included, is
`recall_unavailable` with the message "The requested recall or lens operation
is unavailable in the selected estate.", retryable false, never an empty
success, and an argument fault is never reported as it (an unknown
`composition` on `moot_recall_precise` is refused before any estate read); a memory mutation the estate will not
apply is `mutation_unavailable`, except that a mutation the lifecycle gate
refuses for the memory's current state is `gate_refused` carrying the
actionable phrase (for example "reject failed: cannot reject an active memory;
contest or withdraw it first"), on every memory-mutation operation; a mutation
that committed is never refused because its derived state (container
centroids) lost a race with a concurrent fold; a comparison lens whose comparison estate is
not a second estate the caller can read (including the serving estate itself)
is `lens_unavailable`, and the comparison estate resolves only from the
estates registered with the dispatcher, so a mounted estate (§ 11.7) is refused
like an unregistered one; a data-mobility failure is `mobility_unavailable`. The
one exception to the fixed-message rule is the caller's own input: a
`moot_json_import` seed file that fails to decode is `invalid_argument`
carrying the bridge's message, which names the first offending element,
because it is the caller's file to fix. A path that does not resolve is not
in that class and keeps the availability refusal, so neither paths nor
estate contents can be read out of a refusal. A third exception is the discard
side of `moot_migration_confirm`: when CognitionKit refuses a branch id the
caller listed to discard (`discard unknown branch <id>`, `discard branch <id>
that is not disqualified`, or `discard branch <id> in terminal status <status>`),
the refusal is `orchestration_unavailable` carrying that action text as its
message with `retryable: false`, because the same call cannot succeed and the
text names only ids the caller supplied and their status. Nothing is promoted or
discarded. A winner that is unknown, disqualified or terminal keeps the fixed
message with `retryable: true`. `moot_migration_run` only marks disqualified
branches; it never discards one, so a disqualified candidate stays Active until a
discard-only confirmation (no winner named) releases it. The last exception is a
storage failure of the estate itself that names no path, id or row: write
contention, a transaction conflict or an exhausted connection pool, is
`storage_busy` (retryable) with the fixed text "The estate's storage is busy.";
an unavailable backend is `storage_unavailable` (not retryable) with the fixed
text "The estate's storage is unavailable.", so a caller can tell a busy estate
from an unavailable one. Neither reply carries any detail of the failure. A
missing row, a duplicate key, a malformed query or any other storage failure
keeps `mobility_unavailable`. The cause of every data-mobility refusal is
written to the server's stderr as `[aria-mcp] <tool> refused: <cause>`; the
envelope keeps its fixed message.

A quiesced or draining estate is refused the same way in both ports. A
connection or fact read or write answers `operation_failed` with AriaMcpKit's
own text, "the addressed estate (<uuid>) is quiesced and not accepting new
work; drain and close it before reuse", never GeniusLocusKit's description or
a debug form. A lens read answers `lens_unavailable`, as the other lens reads
do. `GET /api/lattice` treats it as a read failure: 503 with
`{"error":"lattice read failed","degraded":true}`, and both ports read the
lattice snapshot through the GeniusLocusKit coordinator, never the drawer store
directly (ADR 0252). Status: on develop the Rust lattice snapshot reads the
drawer store and answers 200, and the Rust connection and fact refusals carry
the debug form.

An invalid argument the shared decoder rejects (an unknown key, a missing or
null required value, a wrong JSON type, a malformed UUID, arguments that are
not an object) MUST carry the same top-level message, data message, `allowed`
and `correction` in both ports, the top-level message being the data message
(Interface §16.1). This covers string, boolean, integer and UUID arguments. An
operation's own checks (an array, an element, a range, a closed set, a mutually
exclusive pair) MUST carry the reference port's (Swift's) message, `allowed`,
`correction` and path in both ports, checked in the same order (the recall and
lens per-key type loop and `moot_memory_search` `formula_params`, whose Swift
order is undefined, excepted); no wording exception remains (the
`moot_file_memory` subject-length refusal is the count-free form in both
ports). A path to a member the caller named MUST NOT be parsed as path
syntax, a fault inside a nested element (a `moot_migration_run` entry or
plan) MUST name its full path, and a caller value quoted in a message MUST be
capped (Interface §16.1).

A verdict refused because the caller is not the trusted user (Security
repair contract, "Trusted review attribution and authorized aggregates": a
non-user accept of any memory on `moot_update_memory`, a non-user confirm of a
proposal on `moot_update_memory` or `moot_confirm_memory`, and a non-user
accept of a tunnel on `moot_review_tunnel`) is one of an operation's own
checks; a first-party call under a restrictive policy is refused
`recall_policy_restricted` first (§ 12.5), and the user-only refusal applies at
no-grant: both ports carry the reference port's (Swift's) refusal, its message
and `data.path`, on every lane that serves the operation. It sets no
`correction`; only the tunnel accept refusal sets `allowed`, to `endorse` and
`reject`, the verdicts the caller may still give. The reward trace follows where each
check runs, in both ports: a refused accept is refused before the memory is
resolved and records no dereference; a refused confirm of a readable proposal
is refused after it is resolved and, like `gate_refused`, records the
dereference; an absent or above-ceiling id records none. A dereference verb
marks the recall traces of each memory it names, in both ports and on every
lane that serves the verb: `moot_memory_get`, and the accept, confirm, withdraw
and move mutations (`moot_update_memory`, `moot_confirm_memory`,
`moot_withdraw_memory`, `moot_move_memory`). `moot_erase_memory`,
`moot_link_memories` and `moot_review_tunnel` record no dereference. A frozen
posture writes no reward mark (Interface § 12.2).

Every caller-supplied instant MUST be read against the one accept set in
Interface §16.1 (fixed-width `YYYY-MM-DDTHH:MM:SS`, a real calendar day and
clock time, an optional fraction where the argument allows one, then `Z` or
an offset, which is applied), in both ports, and every other spelling MUST be
refused rather than read leniently. A date that would file or filter on an
instant the caller did not write is refused. Journal and fact dates and the
`moot_recall_temporal` window refuse fractional seconds. A declared argument
key MUST match on its UTF-8 bytes, so a canonically equivalent spelling is
an unknown key in both ports. A shared fixture of accepted and refused spellings is
asserted by both ports.

Every v2 refusal MUST carry `structuredContent.meta` with `build_id`,
`capability_digest`, `effect` (the tool's catalog effect) and `completeness`
(`incomplete`), in both ports, the frozen refusal included (Interface §16.1).
`data.path` is JSONPath in both ports (`$.key`, `$` for the arguments object;
Interface §16.1). An unknown tool name is the protocol error
`Unknown tool: <name>` in both ports.

A frozen serve MUST refuse exactly the tools in the mutation inventory's
refused set (additive writes, mutations, and erasure), by tool name, and no
other tool. The gate reads the inventory, never the operation's typed effect.
A test in each port asserts the observed refused set equals the inventory's
(Interface §12.2). The refusal is one gate per port, applied by every lane
that serves these tools, the public dispatcher and the first-party provider
alike; a refused call writes nothing (Interface §12.2, §14.1).

The catalog follows the same inventory. A tool's `readOnlyHint` annotation is
`true` exactly when the tool is in the frozen read set and `false` for every
tool the inventory refuses, so a client that auto-approves read-only tools
prompts for every tool that writes, mutates, or erases. The catalog effect
(and so `meta.effect`) of every refused tool is `write`, so the capability
digest, which hashes the effect, changes when the inventory does. A test in
each port asserts both equalities (Interface §12.2).

The frozen posture MUST NOT write to the estate, on any backend or transport:
no rows, no tables, no schema, no seed data (charter drawers, encoder
registrations, manifest defaults), and no audit rows. Refusing the mutating
tools is one part of that; the open is the other, and a frozen open that
cannot read the estate without writing it MUST be refused before anything
touches the estate:

- A frozen serve over HTTP is refused at startup, before the estate opens, in
  every host (`aria-mcp`, `mootx01 serve` and the resident daemon
  `mootx01-daemon`), because the resident daemon runs background workers that
  write. A frozen estate is served over stdio.
- A frozen PostgreSQL open is refused before the store is built, so before
  any connection writes the schema or manifest, in both ports. Rust refuses
  it in either entry point (the served estate and an additional registered
  one), so both Rust hosts refuse it. Swift `aria-mcp` refuses it before the
  PostgreSQL storage is built; Swift `mootx01 serve` builds only in-memory or
  SQLite storage and never opens a PostgreSQL estate. One database holds one
  estate, and an open reopens it, but the open writes before it serves (the
  schema, any missing manifest default, the recall migrations, the default
  encoder and the charter wings) and none of those writes is skipped under the
  frozen posture, so an existing PostgreSQL estate is not opened read-only.
  The host prints this line to stderr and exits with status 1, the same bytes
  in both ports:

  `ARIA_MCP fatal: frozen PostgreSQL open refused: a frozen serve never writes, and this open writes the estate's schema, manifest defaults and recall migrations before it serves`

  The line does not carry the connection string (Interface §2.8).
- A PostgreSQL open error from the Rust host never carries the connection string or any form of its password: as written, percent-decoded or percent-encoded, whether the password is URL userinfo, a URL query `password`, or a key=value `password`. The message identifies the server by its host, or by `configured` when the string is not a `postgres://` or `postgresql://` URL, names more than one `@`, or has no readable host (Interface §2.8). The redaction function is PersistenceKit's (PERSISTENCEKIT_SPEC, the connection-string redaction bullet): AriaMcpKit calls it and keeps no copy. The served hosts' error lines, in both ports, pass through the same function with the estate's connection string.
- The Rust PostgreSQL opens (the serve open, the mount open and
  `register_postgres`), after the frozen refusal and before the store is built,
  classify the database on the same connection string. A
  database with no user table in any schema (PersistenceKit
  `database_has_user_tables`, which skips the system schemas) is a new estate and
  is created through GeniusLocusKit's `create_current_layout`. A database that
  holds a user table in any schema but no PersistenceKit
  estate ledger is not an estate and is refused before anything is written. A
  classification failure is the open's error under the prefix `aria-mcp: cannot
  open PostgreSQL estate at <redacted server>:`, with no connection string or
  password, like every PostgreSQL open error. An initialized database with no
  format stamp is refused at classification (below) (Interface
  § 2.8). An initialized database whose estate stamp is older or newer than the
  current one is refused at classification, before anything is written; the
  serve never migrates it (an older estate goes through `mootx01 upgrade`). The
  Swift PostgreSQL open (AriaMcpKit's shared open) classifies and refuses the
  same way, so both ports refuse an older or newer stamp at the same point.
  Status: the Swift PostgreSQL open is not on develop yet.
- A frozen SQLite open of an estate whose database file does not exist, or is
  zero bytes, is refused before the file is created, in either entry point, and
  the serve open creates no estate directory, so a refused open leaves nothing
  behind. That includes a zero-byte file with a `-wal` sibling and an absent
  file whose directory does not exist; the refusal comes before the file
  classification below. A frozen open of an existing SQLite estate whose format stamp is the
  current one admits it, once the at-rest posture check below passes, with the
  frozen policy and skips the geometry normalization rewrite and charter seeding;
  the serve open does not refresh the estate manifest (`estate.json`), which is
  left as found.
- The Rust SQLite opens that serve or mount an estate (the serve open,
  the mount open and `new_sqlite`) run GeniusLocusKit's format check, frozen or not,
  before geometry normalization, before the store opens and before any migration
  write. Outside the frozen posture the open creates a missing parent directory;
  then the file is classified, before anything else writes, by GeniusLocusKit's
  `sqlite_file` classifier. A path where nothing is, or a
  zero-length regular file with no non-empty `-wal` or `-journal` sibling, is a
  new estate: it is created through GeniusLocusKit's creation entry
  `create_current_layout`, stamped current, not through the migration chain (the
  serve and mount opens also provision the default encoder), unless the at-rest
  posture check below refuses it, and under the frozen posture it is refused as
  above. If another writer stamps the database between the classification and the
  creation, the creation is refused with GeniusLocusKit's text `estate format
  <found> is already stamped; only a new database takes the current layout`,
  inside the open's wiring error. The classifier refuses, before anything is
  written, a symbolic link (whatever it points at), a directory, any other
  non-regular file, and a new estate at a path whose parent directory cannot be
  created or resolved, which includes a bare relative file name such as `estate.sqlite`, whose
  parent is the empty path (pass
  `./estate.sqlite` or an absolute path); the refusal is the open's error text
  with the classifier's reason (Interface § 2.8). A non-empty regular file is an
  existing estate, and so, outside the frozen posture, is a zero-length file with
  a non-empty `-wal` or `-journal` sibling; an existing estate must carry a
  `glk_estate_format` stamp equal to the current format. A file with a schema
  ledger and no stamp is refused with the migration chain's no-format-stamp
  text; a file with no ledger is refused as not an estate, or as predating the
  ledger when it has `_storagekit_audit`; a file with an older stamp is refused
  as needing a migration to the current format, with the text `estate format
  <found> requires migration to <current>; run mootx01 upgrade with the estate
  stopped`; a file with a newer stamp is refused as
  a format this runtime does not read. The refusal is the open's error text
  (Interface § 2.8). A refused open runs no stamp write, no geometry
  normalization, no migration chain and no parked-error write, so the
  estate's contents and its stamp are unchanged. The check opens a storage on the
  file and closes it; when a writer that exited uncleanly left committed frames in
  the `-wal` file, SQLite may checkpoint them on that close. That is engine
  behaviour, not a conversion. On the default estate's open the
  refusal stops a serve with a non-zero exit. On a mount's open it fails that
  open, and the serve skips the mount and goes on (§ 11.7).
  A SQLite open that must load an estate's install key does so through the
  opening's `install_key_backup`, or the platform default when it is `None`.
  Tests always pass a backup inside their own scratch folder.
- The at-rest posture check. The Rust serve open, mount open and one-shot dream
  open of a SQLite estate compare the at-rest posture the request declares, plaintext or
  encrypted, with the estate file before anything else in the open, frozen or
  not. The check reads the file's header with no connection and no write, and
  classes the file as absent or zero bytes, plaintext SQLite, or ciphertext
  (encrypted, or not a database). It also notes whether anything is at the
  sibling install key path, `db.key`. The check runs before the directory is
  created, before the frozen refusal of an absent file, before the format check,
  before the store opens and before any write to
  `estate.json`. A plaintext request is admitted on an absent, zero-byte or
  plaintext SQLite file, whether or not a key is beside it. An encrypted request
  is admitted on a ciphertext file, on an absent or zero-byte file, and on a
  plaintext SQLite file with a key beside it, which is the encryption-pending
  state. An `off` request is admitted on any file, and its store refuses a file
  that is not plaintext. In the encryption-pending state the estate opens as
  plaintext, the host prints its encryption-pending notice, and no open changes
  the encryption `estate.json` declares. Outside the frozen posture, an encrypted
  request on an absent or zero-byte file with no `db.key` creates the key and then
  a file keyed with it, and a plaintext request on an absent or zero-byte file
  with `db.key` beside it creates a plaintext file with encryption off and leaves
  the key untouched. A refusal writes nothing and carries one of two refusal texts
  (Interface § 2.8): a plaintext request on a ciphertext file, or an encrypted
  request on a plaintext SQLite file with no key beside it. A readable
  `estate.json` declaration that contradicts the file is also refused.
  A posture refusal wins over the format-stamp refusal above. A file that
  contradicts the request and also has no stamp, or an older one, is refused for
  its posture. The posture check is a header read with no connection and no
  write, and a caller whose request is refused for contradicting the file must
  learn that its request was wrong rather than be sent to `mootx01 upgrade`.
  An open never writes an existing estate's `estate.json`. Only the serve open
  writes one, for a database it has just created that has none, outside the frozen
  posture, recording the posture the store opened with. In the encryption-pending
  state it writes nothing: `estate.json`, present or absent, is left as it is,
  whatever the request declares (ADR 0307). The serve and mount opens rerun the posture check after
  the store has opened, frozen or not. A mismatch, such as a concurrent
  `mootx01 upgrade`, returns the matching refusal, leaves `estate.json`
  unwritten, and on a mount closes the open again;
  the files that open created stay, an open defect (§ 11.7).
  Rust only in this revision; the Swift opens are the host's (Interface § 17).
- The maintenance open (§ 6.6) is not a serve open and converts nothing. Under
  the frozen posture it runs the format check above; outside it, the estate
  coordinator's current-format requirement refuses an estate that is not current.
- No open creates a layout for an initialized estate with no stamp: an
  initialized estate that carries no `glk_estate_format` stamp is refused with
  `estate is initialized but carries no format stamp; run mootx01 upgrade with
  the estate stopped`. A new estate is laid
  out only by `create_current_layout`. The Rust SQLite serve, mount and
  `new_sqlite` opens refuse a non-empty file with a schema
  ledger and no stamp at the format check first, with the same reason under the
  `aria-mcp: cannot open SQLite estate at "<path>":` prefix.

### 7.4 Tool-family progression

The six-family taxonomy is a progressive-discourse aid:

- Recall moves from candidate discovery to a hydrated address.
- Capture moves from bulk intake to a single assertion.
- Lifecycle moves from reversible circulation to terminal disposition.
- Lenses move from estate-wide climate to one-memory analysis.
- Maintenance moves from repeatable renewal to one promoted migration.
- Utility moves from presence to one operational thread.

The Interface lists every tool exactly once in this taxonomy and records
cross-family follow-ups without duplicating ownership.

## 8. Recall and result behavior

The Interface owns every literal grammar and Sample; this section owns the
semantics and invariants.

**Composer invariant.** Every payload this section defines is emitted by
one shared result composer per return shape. Tools and recipes supply
typed result data (rows, capability signals, surface extensions) and
never rendered text; the composer is the only code path that renders the
text payload and builds `structuredContent`, so text/structured parity
holds by construction and a new retrieval technique cannot emit an
off-contract payload.

**Open defects, both ports.** The grammars above are not yet
written as live text in full, and the control-line defect at § 8.4 is narrower
than the whole family. Each is the contract and is labelled in Interface § 17.
The S1
grammar carries `BUG K-181`; the S2 and S3 grammars carry `BUG K-182`; the S4
grammar, with its cap line and fact coaching, carries `BUG K-183`; the S5
grammar, with its connection coaching, carries `BUG K-184`; the control lines
of § 8.4 carry `BUG K-185`; the synthesis document (Interface § 11.4) carries
`BUG K-186`; and the S6 tabular grammar of § 8.10 carries `BUG K-162`. The
shared composer that writes them is the 1.2 target. Nothing is removed from
the specification to match the code.

**Serialized-payload invariant (5.4.0).** Every v2 result whose envelope
carries `structuredContent` also carries, as the LAST `content` text block,
the serialized JSON of that `structuredContent` (sorted keys, forward slashes
unescaped, identical bytes in both ports). `content[0]` keeps the compact
line, the hint line and the coaching block. The block is appended by the
final egress transform (position 40, after `report_withheld`) so it reflects
every redaction applied before it, and it is appended to refusals as well.
This is the MCP tools specification's own rule ("a tool that returns
structured content SHOULD also return the serialized JSON in a TextContent
block") and it is load-bearing: a client that feeds the model only the text
blocks (Claude Desktop) otherwise receives a one-line completion sentence
and none of the data.

The composer assembles result rows from live storage. Schema 19 has no
adornment tables or drawer adornment column.
The composer never hard-codes Apple, Candle, a port, or a fixed number of
output columns.

### 8.0 Independent stored-signal selection

`moot_recall_shaped` accepts its existing preset request or an explicit typed
`signal` with `mode: only`. Source readers include estate RI profiles, scoped LSA and
registered Arctic, advertised through `moot_list_recipes` and `moot_estate_status`; capability discovery reads metadata
without inference or loading a new package. Syntactically valid future selectors
remain unsupported rather than aliases for a working provider.

Reject signal plus preset/near, mode without signal, missing/invalid mode,
malformed scope and unknown signal fields before inference. Resolve supported
selection through CognitionKit and GLK. Server-owned authorization and request
filters admit sources before candidate top-k, and current-source projection gates
the emitted rows again. The provider's current basis coverage also precedes the
candidate cap. A hidden scope must not become an existence oracle.

The selected result has `resultKind: sources`, `items` and `readReceipt`.
`items` use the existing authorized candidate projection; do not serialize GLK's
raw body objects around ARIA's privacy/result composer. For a readable selected
source, `bestSpan` carries its full verbatim source content after that privacy
projection, without the legacy preview truncation. Restricted, secret,
unknown-provenance or unavailable content remains withheld under the existing
projection rules. This selected evidence requirement does not change legacy
preview behavior. The compact text is `Returned N selected signal result(s).`,
where N is the number of actually emitted items, including zero; it must not
describe an empty or unavailable read as completed retrieval.

The receipt records the
actual selected producer, basis generation, representation, coverage, budget,
availability and no fallback. The existing shared composer and final serialized
structured-content block requirements still apply. Ordinary preset output is
unchanged. No selected request silently becomes balanced, lexical or another
provider's recall.

Unavailable results and bounded/incomplete coverage remain visible; a nonempty
list is not a whole-estate indexing-completion claim. A missing provider is a
successful result with its missing-availability receipt and zero items. A lower
read failure instead returns the `recall_unavailable` refusal with
`retryable: false`; it is not an empty successful receipt or a transport-internal
error exposed to the caller. Literal input and output
fields are specified in the Interface. Swift/Rust dispatch/schema and source-
admission conformance are required separately from this contract revision.

### 8.0.0a Room scope on shaped recall

`moot_recall_shaped` accepts an optional `room`, a room name inside `wing`.
With it, the recall's filter is the caller's filter AND the wing AND the room,
on every path of the tool, and the withheld count is taken over the same frame;
every lane reads the same place, and a drawer outside the room is never
returned. A room name alone names no single place, since room names repeat
across wings, so `room` without `wing` is refused as invalid params, as is an
empty `room`. `room_id`, the `topic_routed` preset's room UUID, is unchanged.
The room's drawers are read in the room read's order, event time, then content,
then id, in both ports (LOCUSKIT_SPEC 3.21.0); content compares by its UTF-8
bytes and ids case-insensitively, so a store holding both ports' spellings reads
in the same order in either port.

### 8.0.1 Explicit lexicon expansion and learned recall payloads

`moot_recall_shaped` accepts `expand: "lexicon"` with a UUID `wing_id` on its
existing preset path. GLK `expandWingLexiconQuery` /
`expand_wing_lexicon_query` bounds expansion to eight terms and 256 UTF-8 bytes
before the normal ShapedRecall call. It cannot accompany an independent signal
selector. Omitted expansion preserves the original query and preset behavior.
This callable expansion does not introduce `routed`, `topic_routed` or
`lexicon_expanded` named presets. Room-topic/container and lexicon-term result
rendering through the public source composer remains outside this promotion.

`moot_recall_distilled` accepts deterministic, learned-preferred or learned-required
compression and a per-source budget. CognitionKit `DistilledRecall` retains the
authorized retrieval order and compresses only the response payload. The serving
process supplies the opt-in scorer; caller arguments never carry model paths.
Preferred compression defaults to exact complete-source fallback; bounded
fallback is explicit. Required compression refuses an unavailable provider.
Receipts preserve attribution and source spans, report actual strategy and budget
status, and are emitted only for source bodies surviving the ordinary privacy
projection. Deterministic requests preserve their existing result contract.

The ONNX Runtime library for these scorers is named by `recall_compression.ort_library`
in the process configuration. That value names the process's ONNX Runtime library for
every ONNX model: the CorpusKit span and cross encoders and the LLMLingua-2 compressor,
not only recall compression. When a profile is selected, its `ort_library` applies.
Otherwise, including when no profile is selected or the selected profile is unusable,
the block's value applies. Recall compression falls back to the `ORT_DYLIB_PATH`
environment variable when no value is named. The serve records the value before it
opens the served estate, on both transports, and the one-shot dream runner records it
before it opens its estate: when an ONNX span encoder is provisioned, the open builds
it, which loads the library. The estate host records it again at launch, after the
estate opened and before the learned scorers are activated (§ 11.7). Absent or
unreadable settings, or a missing or non-string value, configure nothing and fail
nothing. The setting is process configuration; a caller argument never carries it.


### 8.1 Default containment

Ordinary memory recall applies the default state, trust, and sensitivity
containment gates while leaving confirmation unconstrained. Fresh unconfirmed
captures are therefore recallable unless the caller requests a stricter
confirmation filter.

Exact-ID retrieval applies the same containment gate as search. A drawer that
exists but fails the gate is reported identically to an absent drawer so the
exact-ID path does not become an existence oracle.

### 8.2 Return-shape taxonomy

The read surface produces distinct semantic shapes, each with its own header
grammar so a consumer always knows which contract it is reading:

| Shape | Meaning | Score column | Members |
|---|---|---|---|
| S1 ranked memory candidates | rank-ordered pick surface | mandatory | memory search; precise, shaped, vague (both tiers), connected, distilled, temporal, and walk recall; the synthesis candidate section; federated sections |
| S2 unranked memory rows | enumeration or exact-address resolution | absent | memory list; batch memory get |
| S3 hydration | one full record, body-returning | n/a | single-id memory get at full depth |
| S4 fact rows | knowledge-graph triples | absent (ordinary path: filing time, oldest first; canonical query branch: its own order, § 9.1) | fact search; fact timeline |
| S5 graph-edge rows | tunnel edges with hydratable far endpoints | absent | connection search/map/proposals |
| S6 tabular rows | user-owned dataset data | n/a (caller-ordered) | dataset query/stats |
| S7 analytical findings | lens and workflow reports | n/a | lenses; contradiction hunter |

Order MUST NOT be readable as rank on an unranked surface: S2/S4/S5 headers
name their ordering (listing/filing/request order) and never use the S1
header. Scores are mandatory on S1 as rank transparency: the consumer must
always see how strongly the ordering separated.

### 8.3 Canonical candidate row

Every S1 surface uses one shared renderer. Each memory occupies one line of
exactly six fields separated by ` · `, in this order:

1. drawer UUID;
2. subject;
3. bestSpan: on a span row, the content's own text over the top SpanRerankHit's word
   range, after the privacy projection, capped at 60 words (a withheld body carries
   none); on a row with no span hit, the first body sentence, capped at 120 grapheme
   clusters (ARIA_MCP_INTERFACE §11.1 rule 3);
4. sscFacts: the drawer's stored Semantic Search Candle string (e.g. `kind: hobby, entity: painting`);
   `-` when the drawer has none, and withheld (`-`) for a restricted or secret drawer; a drawer
   whose provenance sensitivity raw is undeclared (not 0, 16, 32 or 48) reads as secret by
   LocusKit's fail-closed decode (LOCUSKIT_SPEC, "The provenance sensitivity's fail-closed
   decode") and is withheld the same way;
5. event time in ISO-8601 form; and
6. final relevance score to four decimal places.

The subject a filing verb accepts is 1 to 120 grapheme clusters after
whitespace trimming. The filing verbs are `moot_file_memory`, `moot_file_fact`
and the `set_subject` argument of `moot_update_memory`; each trims the value
first, then applies the bound. Both ports count the same unit on the same input, so a producer and a
receiver always agree: Swift counts clusters through `String.count` and Rust counts
them through `locus_kit::drawer_store::subject_length`, the two implementations
of that one rule.

The column count is FIXED: an absent optional value (bestSpan byte-identical
to subject; no sscFacts) renders as `-` occupying its whole column, so every
position means one thing for every reader. Adornment data is absent from
rows, full hydration and structured results. The header is:

```text
found N candidate memories, one per line
```

(singular: `found 1 candidate memory, one per line`). Scaffold labels and
internal lane/provenance diagnostics do not appear inside the row or
anywhere in the payload. Body-returning hydration tiers are outside this row
contract. Value normalization, escaping, truncation, and the S2 variant of
this row are Interface-owned.

**Sample**

```text
found 2 candidate memories, one per line
30B1B3B0-945D-4C07-AE57-53D9FFC9B543 · Entelo follow-up decided at TechFest · user: I'll definitely look into Entelo further. · kind: decision, entity: Entelo · 2026-01-01T00:07:52Z · 0.5687
E70A5761-152D-4ABB-B16A-964B06A09404 · AI recruitment tool exploration for company · user: I'm looking to explore AI-powered recruitment tools for my company. · kind: plan, entity: recruitment tools · 2026-01-01T00:07:48Z · 0.5562
```

### 8.4 Control lines

After the rows, an S1 payload MAY carry capability control lines: each
deviation-only, at most one per capability, fixed grammar (Interface-owned):

- **discrimination**: rendered only at low/medium separation; absence means
  high separation or a single result;
- **temporal**: the window/date-seeking narration of temporal recall;
- **walk**: stage and early-stop state of walk recall;
- **degradation** (`retrieval: degraded) one or more ranking stages
  unavailable`, emitted when the dense lane did not contribute for a reason
  other than an empty query OR any pipeline stage was skipped; at most once
  per reply.

Connected recall carries NO text control line: per-result graph provenance is
structured data (§ 8.9). Detailed stage names and lane vocabulary are
log-side, never payload-side. When multiple trailing lines coexist their
total order is absolute: discrimination, then the tool-specific narration
(temporal or walk), then degradation, then the non-determinate-tie
disclosure, then any coaching hint: the tie and hint lines are separate
ruled mechanisms and otherwise unchanged.

Open defect, `BUG K-185`, both ports: no live reply writes the `temporal:`
line, and the `walk:`, `note:` and `hint:` lines are not verified as live.
`moot_memory_search` writes the discrimination low and medium lines and the
`retrieval: degraded` line in both ports; their text matches Interface § 11.3.
The Interface § 11.3 grammar is the contract for the rest.

The sensitivity advisory is NOT part of any recall payload: it lives in the
search/get tool descriptions and the estate-status orientation surface
(§ 10.1). Its presence remains independent of estate contents. Open defect,
`BUG K-187`, both ports: no surface carries the advisory. The sensitivity-advisory
feature that fixes it is separate and is not built by this change. The `moot_memory_search` and
`moot_memory_get` descriptions in `tools/list` carry none, and neither the
`moot_estate_status` body nor its orientation guide renders it (Interface
§11.12, §17).

### 8.5 Ranking, limits, and ordering

When a scored lane provides real relevance evidence, fusion MAY weight it.
When the scored lane is absent or bitmap-only, ordering is lexical-dominant
and recency is only a tie-break. A zero-term-match row admitted by another
lane MUST NOT outrank a term-matching row. Precision, preset, temporal, and
graph steering are SCORING changes, never shape changes: every S1 surface
renders identically, so door and preset arms compare cleanly.

The search `limit` is a relevance boundary rather than an unconditional exact
row count. Equal-scored rows at the boundary follow the tie-group contract in
the Interface. A non-determinate tie emits the specified disclosure message.

Unranked ordering is fixed per surface: memory list renders newest event
first at whole milliseconds, ties by memory_id ascending; batch get renders
request order with exactly one line per requested id in its
request position (a request that names one UUID twice, in any spelling, is
refused `invalid_argument` before anything is read; gated or absent ids
render not-found lines); ordinary fact search and fact timeline render
filing-time order, oldest first; the canonical query branch (§ 9.1) keeps
the order of its own query page, not filing time.

#### 8.5.1 Server recall settings

The cross-encoder re-ranker's depth and candidate pick are server settings
(GENIUSLOCUSKIT_SPEC § Recall settings): `recall.effort` (low, medium, high,
ultra; unset is low) and `recall.candidate_pick` (score, legacy; unset is
score). No recall operation takes them as an argument; every recall on the
server runs under the values in force when it starts. Each setting has a
status operation and a set operation, on the monitoring pattern
(`moot_monitoring_status` / `moot_monitoring_set`):
`moot_recall_effort_status` / `moot_recall_effort_set` and
`moot_recall_candidate_pick_status` / `moot_recall_candidate_pick_set`.

A status operation takes no argument (any argument is an invalid argument)
and MUST report the value in force and its origin (`setting` or `default`),
and what the served estate's preferences table holds (`persisted`) when that
differs from the value in force, since a command may have changed the row
since the server started. It is a pure read: it changes neither the table nor
the server, a frozen serve answers it, and the installer's tiered default
allows it.

A set operation takes its one value as a required argument. It MUST persist
the value to the served estate's preferences table (GENIUSLOCUSKIT_SPEC
§ Estate preferences table) and the running server together and MUST report
the value read back from the table, never the requested value, with the same
`persisted` rule; a value outside the set (or a missing one) is an invalid
argument naming the allowed values, a server with no installed estate refuses
with `recall_settings_unavailable`, and a write refused while the other row is
refused, or one the table could not store, with `recall_settings_unwritten`,
nothing written and the recovery naming the status operation. A set is a
mutation: a frozen serve refuses it (the `mootx01 recall-effort` /
`candidate-pick` commands set the row before a frozen serve starts) and the
installer's tiered default asks.

#### 8.5.2 The Jev judge setting (5.27.0, 5.28.0)

The optional cloud fact judge (FACTEXTRACTIONKIT_SPEC § Jev judge) is read and
stopped through two operations shaped like the recall settings, over the
served estate's `fact_judge_jev.switch` and `fact_judge_jev.key` preferences
rows (GENIUSLOCUSKIT_SPEC § Estate preferences table). It is not an ARIA verb
modifier: no recall or capture argument carries it.

Setting the key and turning the judge on are CLI-only (`mootx01 jev-judge`,
INSTALLER_INTERFACE; 5.28.0). A key passed to an MCP tool would
sit in the AI client's transcript, and text that reaches the model could
otherwise turn egress on. So the MCP surface can only stop egress, and no
operation in the catalog takes a key-shaped argument (a string-typed input
property named `key`, `api_key`, `apikey`, `secret`, `token`, `password`,
`credential`, `access_token` or `auth_token`, or ending in `_key`, `_token`,
`_secret` or `_password`); both ports test this over the whole catalog.

- `moot_jev_judge_status` takes no argument (any argument is an invalid
  argument) and MUST report the switch in force (`on` / `off`), its origin
  (`setting`, `default` or `refused`) and whether a key is set (`key_set`),
  and MUST NOT report the key. It is a pure read in the frozen read set.
- `moot_jev_judge_set` takes `judge` (`off` only) and `clear_key` (boolean),
  naming at least one of turning the judge off and clearing the key.
  `judge: on` is an invalid argument naming the command to run instead; a
  `key` argument is an unknown argument whose error never echoes it. It MUST
  write the rows and report the setting read back, with the status's data. A
  write the table could not store is the operational refusal
  `jev_judge_unwritten` (recovery: the status operation). It is a mutation: a
  frozen serve refuses it and the installer's tiered default asks.

Off by default: nothing leaves the machine until a key is set and the switch
is on. No envelope, refusal or text carries the key. Turning the judge off or
clearing the key stops it at once in a running server; turning it on (on the
CLI) takes effect when the server next builds its fact extractor (at its
start, or when fact extraction is turned on). Each write of the switch or the
key row is audited (GENIUSLOCUSKIT_SPEC § Estate preferences table).

#### 8.5.3 The fact quality level setting (5.30.0)

Each fact kind (a finder template) has a quality level, a Jev confidence level
in {95, 90, 85, 80, 75}, 90 by default, read and set through two operations
shaped like the recall settings, over the served estate's
`fact_extraction.level.<kind>` preferences rows (GENIUSLOCUSKIT_SPEC § Estate
preferences table). The finder package's level map turns a kind's level into
its accept rule (FACTEXTRACTIONKIT_SPEC § Finder router, Quality levels). It is
not an ARIA verb modifier: no recall or capture argument carries it.

- `moot_fact_quality_level_status` takes no argument (any argument is an
  invalid argument) and MUST report every fact kind, in kind order, with its
  level and origin: `setting` (the row names a level), `default` (no row; the
  level is 90) or `refused` (the row names no level; the level shown is 90 and
  fact extraction stays off until the row is set again). It is a pure read in
  the frozen read set.
- `moot_fact_quality_level_set` takes `kind` and `level`, both required
  strings: `kind` one of the fact kinds (`FactQualityLevelSetting.kinds`, the
  shipped router's 39 templates), `level` one of `"95"`, `"90"`, `"85"`,
  `"80"`, `"75"`; any other value (an integer level included) is an invalid
  argument naming the allowed values, checked `kind` first, and nothing is
  written. It MUST write the row and report that kind read back, with the
  status's data shape. A write the table could not store is the operational
  refusal `fact_quality_level_unwritten` (recovery: the status operation). It
  is a mutation: a frozen serve refuses it (`mootx01 preference set
  fact_extraction.level.<kind> <level>` sets the row before a frozen serve
  starts) and the installer's tiered default asks.

A level takes effect when the server next builds its fact extractor (at its
start, or when fact extraction is turned on), as the other fact chain rows do.

With no fact-extraction package installed, the runtime starts and dreams
without a failure. While the estate's `fact_extraction` preference is off,
neither port prints the no-extractor notice below; a line that names a failed
preference read or a rejected worker configuration still prints. While it is
on, each build of the
fact extractor that finds none prints one notice that no extractor is available,
so signal 14 is inactive: the resident's build at start, its rebuild when fact
extraction is turned on or signal 14 is registered again, and the one build of
each dream run and each drain; the fact-extraction duty cycle prints none.
A rebuild that finds no extractor also stops the fact-extraction duty: the
extractor an earlier build activated is detached, and no batch runs until a
later build finds one.

At start each estate host reads the estate's `fact_extraction` preference once
and reports it on stderr in both ports. A preference that reads off prints
`AriaResident: fact extraction off`. A read that fails prints
`AriaResident: fact extraction master read failed (<reason>); fact extraction off`,
and the host treats the preference as off. A preference that reads on prints no
line of its own. The standing-signals registration line then ends with
`factExtraction=<on|off> extractor=<built|none>`: `on` when the start read the
preference as on, and `built` when the start built an extractor (Swift: the
extractor factory returned one; Rust: the fact-extraction cycle was built).

### 8.6 Progressive disclosure

The read surface is a four-rung ladder, cheapest to dearest; each rung's
output makes the next rung optional:

1. the S1 row (pick evidence);
2. the control lines (escalate, re-query, or stop: without another call);
3. the batch winnow (S2 shallow depths: judge a shortlist without bodies);
4. hydration (S3 full record: terminal).

S3 hydration returns the full record for the selected row. The adornment block
is absent (schema 19 removed the adornment tables); no adornment projection
occurs at any depth.

Distilled recall serves rung 3 in-line: each row is followed by its distilled
text as an unlabeled indented continuation, a body substitute cheaper than
hydration. Distillation is computed inline at read time via ContextDistiller;
every `depth:distilled` response carries a rendered representation with no
stored-distillate prerequisite. Memory-get uses the v23-attributed converter
(`intent-span-v23-attributed@intent-span-v23.2-attributed-prose`) in both ports
and in Swift's retained older dispatch path; a 512-scalar prefix is not a
distillate. Authorization precedes rendering. Its `distilled` field at full
depth uses the same converter. GLK hydration and explicit Skim retain their
separate CompleteFormV6 converter. No acknowledgment ceremony precedes any
result: behavior notices live in tool descriptions, never in payloads.

For `moot_recall_distilled`, both ports forward the constructing surface's resolved
reference-expansion limits (settings-built or injected) and its existing request
instant to CognitionKit. Swift's `AriaV2GeniusLocusRecallLensAuthority` requires
`referenceExpansionLimits:` after `now:` on its public initializer and passes both
values to `DistilledRecall.Input`. Rust supplies the instant and limits as runner
arguments. The authority does not reload settings or read a new clock (Interface
§ 14). The intent-span converter does not read the bounds, so changing them does
not alter the deterministic distilled reply.

The operation also reports savings. The figure covers the rows actually emitted in the response, after the row cap and the privacy projection; a row whose body is withheld (restricted or secret provenance, or an unavailable drawer) contributes to neither `originalTokens` nor `returnedTokens`. Original cost is the full original bodies (`content`) of the emitted rows carrying a distilled body; returned cost is the distilled bodies as sent (the `distilled` strings only; the row scaffolding `id`, `subject`, `bestSpan`, `sscFacts`, `eventTime`, `score`, `room`, `representation` and the `capabilities` object are common to both sides and excluded from both). The two ports compute identical figures over identical emitted row sets; the Swift row cap of 50 rows, which the Rust distilled projection does not share, is the one condition under which the sets differ. Both are measured with the same estimator across both ports; the estimator is named in the response. Numbers are estimates, marked as such (`estimated: true`). Growth is reported as an increase, never as a negative saving. No instruction to the AI to advertise or sum savings appears in any payload. Skim (`PassageViews.skim`) is a separate ContextDistillLib API that `moot_recall_distilled` does not apply today; the contract defines the `skim` field now so schema consumers need not change when skim is wired, and the field is absent until then.

Vague recall renders both of its tiers in the canonical grammar under headers
naming the tier (summaries, then hydrated originals), so the AI knows a
summary row hydrates to a summary.

### 8.7 Grounded synthesis

An optional synthesis query deterministically extracts distinctive terms,
drops stopwords and short non-numeric fragments, lowercases and deduplicates
them, and caps the cue at twelve terms. The terms form an OR predicate that is
AND-composed with an optional filter and, when the caller names one, a wing
scope: like every recall operation, synthesis defaults to the whole estate and
narrows its candidate pool to the named wing when `wing` is present. If every
query token drops, the call fails rather than silently becoming a whole-estate
synthesis. Omitted query means a whole-estate digest.

The candidate pool is the union of a lexical lane and a genuinely scored lane.
The caller's limit is applied after ranking.

The reply is: header; the cue line carrying the NORMALIZED extracted terms
(absent in the whole-estate form: grounded and whole-estate digests MUST be
distinguishable from the text alone); a composed summary paragraph in plain
prose with no label; then the canonical candidate section. Term-frequency
patterns, constant success rates, and template recommendations are not part
of the payload.

Synthesis assembles its candidate section from live storage. No adornment
projection occurs in
current production builds.

### 8.8 Answer shaping and front-door selection

Search supports rows-only, always-answer, and confidence-gated automatic
response shaping. An explicit per-call answer setting overrides any sticky
Recall-mode default.

Scoring selection follows this precedence:

```text
explicit door > explicit scoring > provisioned DoorManifest > matrixAware
```

Unknown door or scoring values fail closed. Provisioned tuning affects the
default without changing the behavior of an unprovisioned estate.

### 8.9 Structured results: the second return shape

Every S1 surface declares the shared output schema and returns
`structuredContent` alongside the text block: a common base row (id, subject,
bestSpan, sscFacts, event time, score, room) with surface-specific extensions
(graph provenance on connected recall; distillate and representation on
distilled recall; tier on vague recall; estate identity on federated results;
content at the memory-get depths) and top-level capability metadata mirroring
the control lines. `moot_recall_distilled` additionally carries a required
`distillation` capability object (returnedTokens, originalTokens, savedTokens,
savedPercent, estimated, estimator, optional skim, display) computed from the
returned matches. The adornment fields (`adornment`, `adornments`) are absent
in schema 19 estates; the surface is dark behind `MOOTX01_MINERS` (open
defect: neither port reads a `MOOTX01_MINERS` switch). The
Interface owns the schemas.

Invariants:

- one structured entry per rendered text row, same order, same cap;
- an optional field is ABSENT from the structured row when its text column
  renders the placeholder: never null, never empty-string;
- redaction parity: a structured field MUST NOT reveal content the text
  withheld; not-found rows appear in neither representation;
- score is absent on unranked surfaces;
- consumption rule: machine extraction, deterministic identity matching, and
  scorer ingestion MUST use `structuredContent`; AI answer consumption and
  experiments whose independent variable is the presentation shape MAY
  consume the text payload. The text remains byte-pinned as the AI surface
  and the audit fallback;
- the `distillation` savings block is present on every `moot_recall_distilled`
  result and absent on every other operation's result;
- savings counts only the rows emitted in that response whose distilled body is present; withheld or unavailable rows contribute to neither side.

### 8.10 Fact, edge, and tabular shapes

Facts render as their own canonical row (proposition first, then grounding
and filing time), fixed columns, with the source drawer making every
memory-derived fact hydratable; the timeline variant leads with filing time
and lifecycle. Graph edges render the edge identity followed by the far
endpoint's pick fields, unranked. Tabular data renders in its own S6 grammar
(dataset identity and result arithmetic, column names once, typed value
rows in caller order) and NEVER borrows the memory row; user-owned tabular
values are quoted and split per Unicode scalar, and both ports write the
same bytes. A vault CSV round-trip is lossless only for a value with no line
break (LF or CR) and no leading or trailing Unicode White_Space: the CSV
reader splits lines before it parses quotes, and it trims each field on read.
A total-match count that would require a separate full scan is optional,
never silently paid. All literal grammars are Interface-owned.

**Numeric operands and numeric text.** A dataset predicate operand that is an
integer is admitted as an exact Int64 and reaches the lower kit unchanged,
including values above 2^53 and values at the Int64 boundary. It is not
converted through a double, saturated or narrowed on the way. A double operand
stays a float. The lower kit owns the comparison and the column affinity: this
layer does not decide how an admitted integer compares with a FLOAT column, and
it does not claim that storage keeps the admitted type once affinity has
applied.

For a FLOAT-hinted column, a numeric string is read as a float when its parse
is finite. When the parse is nonfinite (NaN, an infinity, or a value that
overflows the double range), the original text is kept as text. For an
unhinted value, the integer parse is tried first, then a finite float parse,
and otherwise the original text is kept as text. CSV column inference types a
column FLOAT only when every nonempty sampled value parses finite, with the
integer parse tried first. Null, missing and empty values keep their existing
meaning. An INT-hinted double converts to Int64 only when it is an exact
integral value in the range [-2^63, 2^63); the upper bound is exclusive, so
2^63 remains a float and is not saturated to the Int64 maximum.

"Original text" is the text of the parsed input cell as the reader delivers
it; for CSV the reader has already trimmed the field. This rule adds no
spelling to the numeric string grammar. A JSON number in a request is still
read as Interface § 2.3 defines, and float output in dataset rows keeps the
Interface § 11.9 text.

Open defect, `BUG K-162`, both ports: no live dataset reply renders the S6
grammar. Both ports write the JSON data object the Interface states for
`moot_dataset_query` and `moot_dataset_stats`, and the stats reply does not yet
carry the mean and stddev the Interface promises. The S6 grammar and that
promise stay the contract until the 1.2 composer renders them.

### 8.11 Empty results

An empty result renders the surface's zero-count header plus at most one
actionable hint. Hints are contents-independent and never imply that gated
records exist. Diagnostics never render on an empty result.

## 9. Knowledge and lifecycle behavior

### 9.1 KGFact

A KGFact stores a subject–predicate–object triple, a server-assigned ID,
optional source Drawer ID, adjective/operational/provenance bitmaps, and an
immutable server-assigned filing time. Filing time records when the fact was
stored, not when it became true in the world.

The model has no `valid_from` or `valid_to` window. A fact remains active until
retired, which moves it to withdrawn state. Retiring is idempotent: retiring a
fact the caller can see that is already retired, by any path, succeeds, reports
the fact's lifecycle and writes nothing. Only a fact that is missing or above the
caller's ceiling is refused, so the answer never shows the state of a fact the
caller cannot see. A freestanding agent assertion may
omit source Drawer ID; a fact derived from a memory supplies it for provenance.

On the ordinary path, fact timeline returns active and retired facts in
filing-time order, oldest first, and fact search returns active facts in the
same oldest-first filing order; a result limit keeps the first rows in that
order. Fact timeline labels lifecycle from the canonical state cluster rather
than a raw-value boundary.

**Review (contract 2.0.0 C17).** Every machine-extracted fact is provisional
until the user accepts or declines it; a manually filed fact, and every fact
stored before review existed, is accepted. The judge only scores: the fact's
confidence is the judge's, and the estate's confidence floor (set from the
moot command line, default 0) drops a fact below it when it would be stored,
so such a fact is never shown for review. Every fact row reports
`provisional`; fact search filters by review state the way memory search
filters by confirmation; `moot_review_fact` accepts (the provisional state
clears, the fact stays in recall) or declines (the fact retires through the
retire path with the decline recorded). Only a provisional fact can be
reviewed. Estate status reports the floor.

**Canonical query branch.** Supplying a canonical selector to
`moot_fact_search` or `moot_fact_timeline` invokes GLK `queryFacts` / `query_facts`
with a `FactQuery` and returns a `FactQueryPage`. The rows of that page keep
the query's own order, which is stored source ID then fact ID (LocusKit spec),
and do not follow the ordinary filing-time order above. Existing omitted-selector
behavior remains intact. Canonical catalog/shape/predicate, assertion, polarity,
modality and source-state filters select accepted facts; source context and
original evidence accompany each row. The defaults select asserted, positive,
factual or quoted facts from current sources. Explicit superseded-source reads
retain history and visible successor context without asserting current truth.
Filing timestamps remain filing timestamps, not inferred world-validity windows.

An opaque cursor binds the query filters and snapshot. `enumerationComplete`
means accepted-fact pagination is exhausted; requested-scope extraction
`coverage` independently reports whether sources/shapes have been processed.
Empty results do not establish complete extraction. Access, current source
visibility and fact acceptance gates apply to rows, evidence and coverage.
Birthday and employment questions are client interpretations of structured
predicates, not an embedded answer-model claim.

### 9.2 Partial erasure

The tombstone (`moot_erase_memory`; MOOT has no erase, it tombstones and
redacts) walks the target lineage. It follows Bob's sensitivity rule, stated
in LOCUSKIT_SPEC B-8c (5.33.0): a record above the caller's unlock is skipped
and the number skipped is reported back, never a not-found refusal. The target
is resolved by identity alone (an absent id is still `memory_not_found`) and
the caller's unlock goes down to the storage tombstone, which reads each
record's tier, read up, inside its transaction. An exportable-only caller's
posture goes down with it (5.34.0): a target that is not public is absent to
it (`memory_not_found`), and a lineage sibling that is not public is skipped
and counted in `meta.skippedNotExportable`, never named. The Rust port has no
exportable-only setting, so its count is always 0. If the substrate refuses
siblings within the unlock (ever accepted, an id that is not a UUID, or refused
by its gate on a corrupt row), those siblings remain readable and retain their
derived material. The result MUST distinguish full from partial tombstoning,
list the refused sibling IDs, and report `meta.tombstonedCount`,
`meta.skippedAboveUnlock` and `meta.skippedNotExportable`; a skipped record is
never named. The `outcome` is a closed vocabulary (5.34.0): `tombstoned` when
the target and every sibling within reach were tombstoned,
`tombstoned_partially` when the target was tombstoned but a sibling was refused
or skipped, and `nothing_tombstoned` when the target itself was skipped (zero
tombstoned). The reply text says "tombstoned", never "erased". Partial
completion is a successful tool result with a partial outcome, not a fabricated
full success.

### 9.3 Tunnel review ladder

Only proposed tunnels are reviewable.

Connection proposals (`moot_connection_proposals`, both ports) is the read
that finds them. It lists every proposed, untombstoned tunnel in the estate,
of every kind, under the visibility rule of the connection reads: a tunnel
above the caller's sensitivity ceiling, or with an endpoint memory above it,
is left out, and no count of the rows left out is reported. Rows are ordered
by tunnel id, and the limit applies after filtering. It is a pure read in the
frozen read set. Reviewing several proposals is one review call per tunnel;
there is no batch review operation.

- User accept activates the edge.
- A non-user accept is invalid; a model verdict never activates an edge.
- User reject withdraws the proposal durably.
- Model reject records an objection; without an endorsement the proposal may
  withdraw, while an endorsed proposal remains proposed and contested.
- Endorse records a vote without changing lifecycle.

Reviewer identity and tier are recorded in the review ledger.

### 9.4 Contradiction behavior

The contradiction hunter performs bounded candidate generation followed by a
typed conflict screen. Strong findings persist as proposed `contradicts`
tunnels; borderline pairs return for caller adjudication and do not persist.

Deduplication considers existing contradiction tunnels in every lifecycle,
including withdrawn edges. A rejected pair is not automatically re-proposed.

Single-tier contradiction searches are read-only. Dreaming and the resident
contradiction scout share the same core pass and deduplication contract.

A contradiction proposal (`moot_propose_contradictions`) resolves only the
candidates of one analysis reference. Its result reports the expiry the hunt
gave that analysis: the expiry is carried from the analysis cache, and a later
proposal does not restate it with a fresh lifetime. Candidates are answered in
the order the caller named them, each with a `created`, `existing` or `settled`
outcome. The form of the instant is stated in ARIA_MCP_INTERFACE.md § 2.3.

### 9.5 Distillation tool retirement

`moot_distill` and `moot_redistill` are retired. Distillation is now inline:
every `depth:distilled` recall hydrates each result via `ContextDistiller` at
read time. Callers that previously used `moot_distill` or `moot_redistill`
to pre-populate the distilled tier should migrate to `moot_recall_distilled`,
which hydrates on demand. A call to either retired verb returns a
`methodNotFound` error. The stored-representation sweep services are removed.
The current inline contract is recorded in
[the retirement ledger](../decisions/DECISION_RETIRED_TECHNIQUES_LEDGER.md).

## 10. Session behavior

### 10.1 Orientation

Every estate-status response includes a static protocol block after estate
statistics. It is independent of estate contents and requires no estate work.
The Interface owns the literal block and the live tool counts. Open defect,
both ports: the block is defined but no status reply appends it (Interface
§12.1, §17).

`moot_estate_map` counts, per wing and room, the same drawers as
`moot_estate_status`'s `memory_count`: untombstoned, bulk-exportable and in
Cluster A (states 0-3), in both ports.

Status with `teachme: true` returns the full tiered orientation guide (open
defect: see § 10.2). The
guide's counts MUST be computed from the tool projection rather than maintained
as independent prose constants.

### 10.2 Teachme

Every tool accepts `teachme: true`. Dispatch intercepts it before federation,
recipe, lens, vault, interface, or runner routing. It returns a successful
static usage guide without touching an estate.

Open defect, both ports: no selected operation declares `teachme`, no
dispatch step intercepts it, and no static guide exists, so a call that
carries it is refused as an undeclared key (Interface §3.2, §15.3, §17).

### 10.3 Coaching hints

After a successful runner result, deterministic coaching MAY append one `hint:`
line. Hints never attach to an error result and do not alter the semantic
outcome. When several triggers match, the first trigger in the Interface table
wins.

### 10.4 Modes

Modes are advisory bundles and MUST NOT disable tools. Five modes are defined:
Recall, Filing, Lenses, Vault, and Curator.

Unknown mode names or variants fail open: the call proceeds and receives a
hint. An unrecognized declaration does not replace recognized sticky state.

Recall variants set the default search answer mode:

| Declaration | Default answer mode |
|---|---|
| `Recall=Auto` | automatic confidence gate |
| `Recall=Rows` | rows only |
| `Recall=Answer` | always compose an answer |

An explicit call argument wins over sticky state. A bare `Recall` declaration
clears the variant. Sticky persistence and coaching cadence are estate
preferences applied once per session; malformed or absent preference data
falls back to defaults.

HTTP mode state is process-scoped until a client-scoped session map is defined.
That fact is a session model, not a separate mode semantic.

## 11. Resident lifecycle

### 11.1 Governor tick loop ownership

The resident HTTP process owns the only clock-reading loop, the autonomic
governor's tick loop (NeuronKit `AutonomicGovernor`). Each tick reads
`now` once and injects it into deterministic dreaming, maintenance, standing
signals, topology, and encode-drain duties. Individual daemons do not read the
clock. Stdio does not run this loop.

### 11.2 Standing signals

Default standing signals are registered once during resident bootstrap. The
scheduler is created on first registration. Without a scheduler, signal ticks
skip benignly while the server continues serving.

The scheduler emits propose, associate, and diagnostic events. Recall-cache
producers are governor duties rather than scheduler emissions.

### 11.3 Graph and preference producers

On their cadences, the governor:

- reads the estate structure graph, computes NeuronKit eigenvalue centrality,
  and registers the graph cache; and
- reads retained recall outcomes, fits NeuronKit preference strengths, and
  registers the preference store.

Both duties receive injected time and register empty/all-zero products for
empty inputs.

On a quiesced or draining estate the governor's graph tick is refused at its
GeniusLocusKit `topologyChangeSignature` gate read: it runs no handler,
stamps no cadence, records no change mark, and runs on a later tick once the
estate is live (NEURONKIT_SPEC § Governor duties). The resident's maintenance
sources read through GeniusLocusKit and get the same `estateQuiesced`
refusal; a refused maintenance pass writes nothing and runs again on its next
cadence. `moot_reindex` on a quiesced estate answers the quiesced refusal of
§ 7.3, and an import's background tail ends with `completed` false and its
failure on stderr. Both ports.

### 11.4 Pool reduction and live table swap

The governor reduces accumulated novel-token submissions into the writable
word-class artifact. An empty pool is a no-op. A non-empty reduction swaps the
running word-class table at the safe point so the tagger observes the update
without restart.

### 11.5 Encode drain

Regular captures enqueue encode work. The background drain ingests the work
into BM25 and vector indexes. The queue absorbs bursts and out-of-order arrival;
restart and stdio-exit behavior preserve pending work through the lease-aware
drain lifecycle.

### 11.6 Telemetry

Telemetry is wired through the configured stats store and remains off by
default. The resident polls the live monitoring flag and drives the reporting
gate without restart. When monitoring is off, report calls are no-ops. Store
wiring and monitoring consent are separate conditions.

On every serve path a Host 421 refusal counts once in the 4xx and RPC counters, as every other non-202 response does; a GET of /api/events that asks for an event stream (Accept: text/event-stream or stream=1) counts in neither.

A stats-store read that fails does not vanish. Both ports:

- A stats store that opens but whose monitoring flag cannot then be read is not
  wired. The resident logs the failure and runs with telemetry off: no observer
  is installed and the governor's topology duty gets no store, as when the store
  fails to open.
- A stats-store read that the governor's topology duty or `moot_monitoring_status`
  depends on keeps its stated fallback, and the failure is logged to stderr. A
  topology snapshot or fingerprint that cannot be read is treated as absent, so
  the topology is recomputed; a monitoring gate that cannot be read is open, so
  the topology duty runs; a monitoring flag that `moot_monitoring_status` cannot
  read reports monitoring as unavailable, never as off.

### 11.7 Estate hosts and mounts

One `EstateHost` runs everything a served estate does besides answering calls:
its autonomic governor and standing signals, its duty workers, its
derived-accelerator (matrix) refresh, and its per-estate resident wiring (duty
limits, progress observers, and topology closures over the shared stats store).
The default estate of a resident serve has one host, and so does each estate
mounted beside it. Both use one code path. They differ only in ownership:

- `caller` (the default estate). The app that opened the estate keeps it. Stop
  never closes the estate, the host writes no pid marker, and the stop report
  says `closed: false`.
- `host` (a mount). The host owns the estate for its lifetime. Start writes the
  estate's pid marker, at the path and with the exact contents the caller chose.
  Stop closes the estate and removes the marker.

Process-wide state stays outside every host: the recall settings, the encoder
settings, the model directory resolver, runtime accounting, the Intellectus
install, the stats store, the server metrics, the monitoring gate, the vault
resident service, and the HTTP transport. A host installing any of these would
replace the state of every other estate in the process.

**ONNX Runtime library.** The ONNX Runtime library is process-wide, so no host owns
it. The serve (Rust `run_mounted`, stdio and HTTP alike) calls
`configure_onnx_runtime_from_settings` with the default estate's settings directory
before it opens the default estate, because when an ONNX span encoder is provisioned,
the open builds it, which loads the library. Mounts open after that call. The stdio
serve starts no estate host, so this is its only call. The one-shot dream runner makes
the same call before it opens its estate. At launch, after its estate opened, each
estate host calls it again with its own settings directory, before it activates the
learned scorers. The call records the `recall_compression.ort_library` value (§ 8.0.1)
as the path the library loads from. It loads nothing. A repeated call replaces the
recorded path, and once a runtime is loaded the path no longer changes. The function
is Rust only (Interface § 14.2.1).

**One-shot dream run.** The one-shot dream run (`run_one_dreaming_cycle_with_after_open`)
takes the caller's after-open step and runs it once, after a successful open and before the
first REM cycle; it never runs when the estate file is absent or the open fails. Before the
open, the Rust run applies the at-rest posture check of § 7.3 to the encryption
configuration its caller passes, and the store opens with that configuration; a refusal
is an open failure. The run ends
with an error when its estate does not open, when the after-open step fails (`AfterOpen`,
carrying its error text, with no REM step run), when its estate is no longer open at any stage (GeniusLocusKit's
`EstateNotOpen`), when the fact-extraction preference read fails, when GeniusLocusKit's
HLC refuses a duty stamp (the lattice score, fact extraction or the duty pass), when the
lattice scorer fails to activate, or when its lattice-score duty fails. Every other duty
error and fact-extraction error is logged, and the run goes on. Its REM-ALPHA
cycle reads the recall traces of one dreaming tick: from `now`, floored to its
millisecond, less the dreaming policy's tick interval (`tick_interval_ms`), to
`now` (Rust `alpha_window_since`).

**Start.** Start runs once. A second start while running does nothing, and a
start after stop is refused. A `host` writes its marker first, so a failed
write leaves nothing running. The host then installs its wiring, registers the
standing signals, and starts the governor and the workers.

**Stop.** Stop is idempotent. The first call does the work; a concurrent or
later call returns the same report. A stop before any start also ends the host,
so a later start is refused. Stop runs in this order:

1. Latch the worker stop signal and request the governor's stop together. No
   loop begins another claim, and every sleeping worker wakes.
2. Join every worker, then the governor. A claim in progress finishes first.
3. A `host` closes its estate. This runs only after every worker has ended, so
   no claim runs against a closed estate.
4. Join the stragglers that resolve only after the close, which is the
   derived-accelerator refresh. Both ports join them only when step 3 ended the
   estate, by closing it or by finding it already not open. Otherwise (a
   `caller` stop, or a `host` whose close failed) they are left to finish on
   their own, and the refresh they wait on keeps running. A Rust `host` also
   clears its per-estate recall-compression scorer here.
5. A `host` that wrote its marker removes it, but only when the close succeeded
   or the estate was already not open. A failed close keeps the marker, because
   the estate is still open.

The stop report counts the workers joined (the governor is not counted) and the
workers still live at step 3, which is zero after a clean join. It records
whether this stop closed the estate, and the close error text when a close was
tried and failed. `closed` is `false` with no error when the estate was already
not open: nothing was closed and nothing failed.

**Workers.** Each worker checks the stop signal at the top of every iteration,
between claims, and then sleeps through an interruptible wait. Stop ends only
the sleep. A claim in progress, one bounded duty batch, is never cancelled:
stop returns after it completes, and no later claim starts. A worker holds the
coordinator lock only around a claim or a row write. A Rust host stopped or
dropped on a thread that holds the coordinator lock deadlocks, because stop
takes that lock to close the estate. A Rust host dropped while running stops and
joins its threads, except while the thread is unwinding from a panic; then it
only latches the stop. A worker also ends by itself, with no log line, when its
estate is no longer open (GeniusLocusKit's `EstateNotOpen`): a closed estate is
not a failed duty and is not retried.

**Duty schedule.** Each duty worker sleeps one period between claims. One pure
schedule per port gives the period of every duty kind (Swift `DutySchedule`,
Rust `estate_host::duty_schedule::DutySchedule`), each period at least 1 s:

- fact extraction runs on its configured cadence,
  `duties.fact_extraction_cadence_seconds` (host config `duty_cadence_secs`,
  Swift `dutyCadenceSeconds`, the whole seconds of `ResidentConfig.factExtractionCadenceSeconds`).
  The same cadence is signal 14's interval: Rust registers signal 14 at
  `duty_cadence_secs` (at least 1), and Swift at the host config's
  `factExtractionCadenceSeconds`, which `runResidentDaemon` sets from the same
  `ResidentConfig` value;
- span encode, facts backfill and the basis retrain run on the fast period, the
  span-encode signal's default cadence (`fast_cadence_secs`, Swift
  `fastCadenceSeconds`);
- subject backfill, lattice score, wing lexicon, room topics, chest re-bin and
  root rebuild run on the host config's slow period (`slow_duty_secs`, Swift
  `slowDutySeconds`), 300 s in the product;
- the anomaly sweep runs every `anomaly_sweep_secs` (Swift
  `anomalySweepSeconds`), 86,400 s in the product.

A claim that is stood down (the idle start or the calm back-off) while its job
stays queued shortens the worker's next wait to the smaller of its period and
600 s, and keeps that wait until the job runs; the worker then goes back to its
period. Every duty worker does this, in both ports, so a slow-period duty that
was stood down is not left waiting a whole period. Status: not built in either
port; the change follows the duty-phases set.

**Foreground gate.** Every client `tools/call` holds GeniusLocusKit's
foreground gate for the whole call, on the open lane, the authenticated lane and
the first-party HTTP dispatch: Rust `Dispatcher::route` and
`route_authenticated`, Swift `ARIA_MCPDispatcher.handle` and the first-party
HTTP dispatch. A `tools/call` of `moot_dream` or `moot_reindex` takes no
ticket, since each is a duty run a client asked for, so neither waits on itself,
and no other method takes one. The call leaves the gate with
the wall-clock instant at its end (Rust the ticket's `leave`, Swift
`ForegroundGate.leave(now:)`), not the dispatch clock. Rust leaves the gate at
the wall instant through a drop guard, so a panicking call records its leave as
Swift's `defer` does on throw and cancel. Swift's `handle` holds
the gate of its tooling's kit only, and the first-party HTTP dispatch holds the
gate of the server's estate kit. The Swift manager lane holds the estate's gate
that `managerLane(_:foregroundGate:)` hands it, so the mootx01 daemon's lane,
built from a dispatcher with no tooling, holds it too. A Rust manager session
answers through `route_authenticated` and holds the gate.

In Rust a duty drain claims its batch under the coordinator lock, runs the batch
with the lock released, handing it the gate, and commits under the lock again
(`drain_duty_split`). The resident drain workers (span encode, subject
backfill, lattice score, wing lexicon, room topics, chest re-bin, facts
backfill, basis retrain, root rebuild and the anomaly sweep) drain this way, and
so do the one-shot dream's lattice batch and its duty pass, so neither holds the
lock across a payment. The Rust fact-extraction cycle enqueues its duty and
then, when the gate is busy, returns before any claim. The anomaly sweep
enqueues its duty and drains it this way: `claim_duty` settles without a claim
while the gate is busy, within 30 seconds of a foreground call, or in calm
back-off. In Swift
the duty workers drain through GeniusLocusKit's `drainDuty`.

**Duty lines.** A resident duty line
(`AriaResident duty <kind>: <paid> paid, <refused> refused, <skipped> skipped, <remaining> remaining`)
reports what the pass paid and the debt the duty still owes. When the payable
debt is less than the owed debt the line adds `, lane off: <reason>` when the
duty carries a stop reason, or `, <payable> payable` otherwise; the text is the
same in both ports. A worker prints its line only on its first report, on a report that made
progress, or when its remaining debt changed (Swift `dutyLineDue`, Rust
`duty_line_due`).

**Root-rebuild worker.** The root-rebuild worker is a resident duty worker,
beside the other duty workers and under the same duty gate. It runs on the slow
period (`slow_duty_secs`, Swift `slowDutySeconds`), not the fast one, and each
pass enqueues the duty before it claims it. It has debt only while
the estate's `merkle_rollup_pending` meta reads `1`, as an open finds it after
a process stopped in the middle of an encode burst. A serve open with the meta
at `1` does not rebuild the roots itself and does not wait for this worker:
the rebuild runs in the background while the serve answers calls. The worker
gives way to the foreground gate. The gate is read once, before the full root
recompute starts; a busy gate makes the pass stand down unpaid, and the debt
stays. A pass that a room rollup overlapped, or that ran while a rollup was
still pending, leaves the meta at `1`. In Rust the coordinator lock is held
only around the claim and the commit, and the recompute runs outside it; in
Swift the worker drains through GeniusLocusKit's `drainDuty`, as the other
duty workers do. The worker ends quietly when its estate is no longer open.

**Contradiction scout window.** Each fire of the contradiction scout asks the
hunt for the drawers filed since its previous fire. When it has no previous
fire, as after a restart, it asks for the last GeniusLocusKit hunt lookback
instead (`ContradictionScoutSignal.huntLookbackSeconds`, Rust
`HUNT_LOOKBACK_SECONDS`), which is one scout cadence, 86,400 s. The previous
fire time is kept in memory only: each fire records its own instant as the
next fire's bound.

**Refusals.** Mounts open one by one, each with its own checks.
A refusal that describes the serve's configuration refuses every mount at once
and stops the serve before any host starts:

- the serve posture is frozen. A frozen serve never writes, and each host's
  workers write;
- the Swift composition cannot read the posture (community-only mode has no tool
  dispatcher). Mounts fail closed;
- the Rust serve runs on stdio. Stdio starts no hosts.

Swift refuses the frozen and the unreadable posture by throwing from
`runResidentDaemon` before any host starts; the host app opened the default
estate and every mount before the call. The caller decides the exit status and
still owns the estates it opened, because the refusal closes nothing. Rust prints one line that starts
`<banner> fatal: ` and exits with status 1 before any estate opens; the frozen
HTTP serve is refused the same way. The default estate must open: when its open
fails, Rust prints the open error and exits with status 1 before any mount
opens.

**Skipped mounts.** A refusal that concerns one mount skips that mount. The
serve reports it with one line on stderr and goes on: the skip closes no other
mount, does not close or block the default estate, does not stop the mounts
after it, and does not change the process exit. A mount is skipped when:

- its estate UUID is the default's or an earlier mount's. Two hosts on one
  estate would run two governors over the same rows, and stopping one would
  close the other's estate, so the repeat gets no host;
- in Rust, its SQLite directory, compared after symlinks are resolved, is the
  default's or an earlier mount's;
- in Rust, its SQLite database file (`estate.sqlite`) is the default's or an
  earlier mount's file by identity: the same canonical path or, on Unix, the
  same device and inode, a match on either counting, so a symlinked or
  hard-linked `estate.sqlite` in another directory is caught. On Windows the
  comparison is the canonical path only, so a hard link there is not caught by
  this check. A file that does not exist yet has no identity, so this check
  does not skip its mount and the open decides;
- in Rust, its estate fails to open. For a SQLite estate this includes the
  at-rest posture refusals, the file classifier's refusals and the format-stamp
  refusal of § 7.3; it also covers a frozen first run, the manifest check before
  the open (below), the store, admission, wiring and manifest refresh, an
  unreachable PostgreSQL server and a PostgreSQL database that is not an estate.

Rust checks the mounts in the order given, each in this order: the directory,
then the database file, both before that mount opens, so a mount refused by
either is never opened; then the open. A repeated estate UUID in a different
file is known only inside the open: the coordinator refuses the repeat at
admission ("estate <uuid> is already served; an estate is served once"), so no
handle is shared, and that refusal is the open's error. Swift skips a mount
whose estate is the default's or an earlier mount's before it builds any host,
and does not close the skipped handle, because it is shared with the estate it
repeats. The Swift opens of mounts are the host app's.

A Rust SQLite mount whose `estate.json` the manifest refresh would refuse is
refused before its open writes anything. After the at-rest posture check
and before the open creates the estate directory, the database or an identity
key, `open_mount` runs a read-only check that applies the refresh's own manifest
rule, branch for branch (`require_refreshable_manifest`): under the frozen
posture nothing is checked, because the refresh does not read the manifest
there; in the encryption-pending state with no readable declaration it is read through
GeniusLocusKit's `EstateOpenPosture::manifest_encryption_of`; otherwise a present
`estate.json` is read through GeniusLocusKit's `EstateCatalog::read_manifest`,
and an absent one is a first run and passes. A refused mount, such as one whose
manifest names another estate, is skipped with the refresh's own refusal text
(ARIA_MCP_INTERFACE.md § 2.8), and nothing in its directory is created or
changed. An absent database remains a legitimate first run: a mount open that
succeeds creates it (§ 7.3). The default estate's open runs no such check (a
failed default still exits 1). Swift opens no mount in this kit.

Open defect, Rust: a mount open that fails after the store is created can leave
files. A failure in the store open, the estate-UUID read-back, coordinator
admission (which on a federating open can mint an identity key), the semantic
wiring, or the manifest refresh's posture recheck or its write closes the
estate again, but what the open created stays, the estate directory
`sqlite_estate_path` creates among it. The contract is that a skipped mount
writes nothing. Removing files after the failure does not meet it: a file
absent before the open is no proof that the open created it, so a removal could
delete another writer's file. The K-742 `sqlite_file` classifier runs before
anything is written (§ 7.3), but it decides only what kind of file the path is,
not whether the open will be admitted. The fix is GeniusLocusKit's check-only
open (request glk-duplicate-id-before-open), which knows every refusal before
anything is written. ARIA_MCP_INTERFACE.md § 17
records it.

Open defect, Rust: a mount refused at admission for a repeated estate UUID is
not left untouched. Its `estate.sqlite` bytes change inside `open_mount` before
the coordinator refuses it (the format check's connection setting up WAL, the
store's schema write turn and the manifest defaults, in PersistenceKit and
LocusKit, ordered by GeniusLocusKit). In the copied-default fixture, no other
file in its directory is added or changed. The contract is that a refused
duplicate writes nothing. Status: open (G2).
The closure chain, none of it published yet: PersistenceKit's open-classification
race (pk-open-classify-race), then LocusKit's attach-only construction, then
GeniusLocusKit's read-only estate-id read before any connection opens
(glk-duplicate-id-before-open), then routing the kit's and the CLI's admission
through that read. The gate that holds the requirement,
`a_refused_duplicate_mount_leaves_its_files_unchanged`
(`rust/tests/serve_mount_skip_tests/repeated_default.rs`), is ignored until the chain lands; it
is not weakened.
ARIA_MCP_INTERFACE.md § 17 records it.

A skipped mount gets no host, writes no pid marker, has no encoder placement
line, and is not listed by `GET /api/admin/estates` (§ 12.3). The skip line
starts with the literal `mootx01 serve: ` in both ports, whatever the host's
banner, because `mootx01 serve` is the only host that passes mounts. It
names the mount, gives the reason, and says how to stop asking for it. A mount
recorded in the estate catalog is named by its recorded name and the line ends
with the command that unmounts it; a mount given on the command line is named
by its `--mount` argument, with any connection-string password replaced by
`***`, and the line ends by telling the operator to remove that `--mount` from
the command; a mount recorded in the catalog's mount list and also named by
`--mount` on the same command line is named by its recorded name, as recorded,
and the line ends with both: the command that unmounts it and the `--mount`
argument to remove, that argument redacted the same way. Wherever the line
shows a `--mount` argument it shows it as `#<position> <masked argument>`,
the 1-based position of that `--mount` among the command line's `--mount`
arguments, which the host supplies with the provenance and the kit does not
validate; two arguments can mask to the same text, and the position says which
one to remove (the first-marker over-masking is accepted as the safe side).
So a command-line mount given second reads
``mootx01 serve: mount '#2 host=***' skipped: <message>; remove `--mount #2 host=***` from the command.``,
and a recorded mount `delta` also given fourth reads
``mootx01 serve: mount 'delta' skipped: <message>; run `mootx01 db unmount delta` and remove `--mount #4 host=***` from the command.``
(ARIA_MCP_INTERFACE.md § 2.8). The redaction is one rule in both ports: find the earliest `=` or
`://` in the text; with neither, the text is unchanged, so a plain catalog name
is shown as given; otherwise the text is kept up to and including that marker
and `***` is appended in place of everything after it, always, even when
nothing follows the marker. Nothing after the first `=` or `://` survives, and
that is the guarantee: a libpq connection string carries a password only after
one of the two markers (a keyword value after its `=`, or URL userinfo or query
after the `://`), so no fragment of a password survives, whatever its quoting,
escaping or percent-encoding. Over-masking is accepted: `host=h password=x` is
named `host=***`, `postgres://u:pw@h/db` is named `postgres://***`, and
`/tmp/password=secret` is named `/tmp/password=***` (ARIA_MCP_INTERFACE.md
§ 2.8). The host passes where each mount came from. An orphaned mount
(MOOTX01_CLI_SPEC § 5.20) never reaches the kit: the host refuses it with the
orphan guard's text, because `db unmount` cannot clear it. A Swift
mount given with no provenance is named by its estate UUID and the line carries
no action. The line is written to stderr and the skip is also handed to a
platform-log reporter once per skipped mount, never for a fatal refusal: Rust
calls the process-wide reporter the host installs (none by default) with a
`MountSkipReport` (the line unchanged, the mount's estate UUID when the skip
knows it, its marker path, and a `MountSkipReason`), so the host's exit can
remove markers only for mounts the runtime opened; Swift calls the
`mountSkipReporter` given to `runResidentDaemon` with the line unchanged. The
kit redacts no paths in the line; a reporter that writes a platform log applies
its own path redaction. Rust installs none by default, and a consuming host MUST
install a Warning-level reporter that does so, keeping the report's line and
marker private or redacted (its reason and estate UUID name no path and no
mount); no host is assumed to have installed one.
When Swift is given no reporter, the kit writes the line to the unified log at
warning level, with the mount and its action marked private and the skip
reason marked public, so the unified log shows the mount and its action as
`<private>` unless private-data logging is enabled; the kit redacts no path
itself. A Swift host that wants its own path handling passes its own
Warning-level reporter. The texts are in ARIA_MCP_INTERFACE.md § 2.8.

**Start failure.** A start that throws has already stopped the host. A `host`
closes its estate, a marker written so far is removed, and whatever the start
began is stopped, so nothing is left running. A later start is refused, with the
refusal a stopped host gives. Neither port stops the serve for it: the Swift
`runResidentDaemon` and the Rust `run_mounted` each log one line on stderr that
names the estate, and serve without that host. The configuration refusals
above, and a default estate whose open fails, are the composition errors that
stop a serve before any host starts.

**Mounted estates are not addressable.** A mounted estate is not entered in the
dispatcher's estate map (Swift `ToolDispatcher.estates`, Rust `EstateRegistry`
extras). A call whose `estate_id` names one is refused with the refusal for an
unknown estate: "The requested estate is not available to this caller." The same
holds for the `comparison_estate_id` of `moot_lens_overlap` and
`moot_lens_divergence`: it resolves only from the estates registered with the
dispatcher, so a mounted estate is refused as `lens_unavailable`, exactly like an
unregistered one, in both ports. Registration does not make an estate addressable
through `estate_id` either: a registered estate that is not the default is refused there
like any foreign estate (§ 7.3). An in-memory estate that a Rust host adds with
`EstateRegistry::register_inmemory_with` (Interface § 14.2.1) is entered in `extras` and
in the shared coordinator, and the selected surface reaches it in two roles only: as the
`comparison_estate_id` of the two comparison lenses, and, when it is the only estate in
`extras`, as the source `moot_federated_recall` reads for the default estate under an
active grant it has issued to the default estate. Both roles read `extras`, so in Rust a
mounted estate takes neither. The `EstateOpening` the added estate is given decides
whether it federates, and so whether it can issue that grant, and whether its charter
drawers are seeded. ARIA is unchanged.

**Accelerator refresh.** Both ports launch the derived-accelerator rebuild in
the background for every host of the built-in HTTP serve, the default included.
A Swift caller-supplied serve rebuilds its default estate itself. Status: this
is in AriaMcpKit's change, not yet on develop; until then Swift launches the
rebuild only for a `host`.

**Port differences.** These are the differences the code has today.

- Visibility. Swift exports `EstatePIDMarker`, `EstateMount`, `MountProvenance`,
  `EstateHostOwnership` and `EstateHostStopReport`, and the `now:`,
  `connectionSecret:`, `mounts:` and `mountSkipReporter:` parameters of
  `runResidentDaemon`; the host, its config and its stop signal are internal.
  The launch instant reaches each host as `launchNow` in Swift and as
  `EstateHostConfig.launch_now_ms` in Rust, given to `run`, `run_mounted` and
  `run_mounted_with` as `now_ms`. Rust exports `EstateHost`,
  `EstateHostConfig`, `GovernorPoolPaths`, the mount types (`EstateMountSpec`,
  `MountProvenance`), `install_mount_skip_reporter`, its `MountSkipReport` and
  `MountSkipReason`, and `redact_connection_password`. The
  signatures are in ARIA_MCP_INTERFACE.md § 14.2.1.
- Skip report. Swift's `mountSkipReporter:` takes the line (`String`); its
  internal `MountSkip` always carries `estateUUID`, because Swift's mounts
  arrive open, and its `MountSkipReason` is `defaultEstate` or `repeatsMount`.
  Rust's `MountSkipReason` names Rust's skip causes (`ServedDirectory`,
  `ServedFile`, `OpenFailed`), and its `estate_uuid` is `None` for an open
  failure.
- Roster hand-off. Swift's `runResidentDaemon` hands its `serve` closure the host
  roster (default host first, then the mounts it did not skip, in order), so a resident that
  serves through its own transport lists the hosts the daemon is starting or has
  started; a host still starting reads `starting`. Rust has no
  `serve` closure.
- Marker write. Swift writes the marker atomically. Rust writes it with a plain
  write.
- Default host transport. Swift's default host does not declare the resident
  serve transport; the app that opened the default estate does. Rust's host
  declares it on start, for the default as well as for each mount.
- Preference reconciliation. Swift runs it as a worker loop. Rust runs it as a
  governor before-tick hook.
- Scorer activation. Rust activates the per-estate recall-compression and
  lattice scorers on start. Swift's host has no equivalent step.
- Shutdown order. Swift stops the mounts concurrently and then the default.
  Rust stops the hosts one at a time in reverse start order, so the default
  stops last.
- Governor pool override. Swift's override is two optional locations, and nil
  skips the pool reduce. Rust's is two paths, and under the override the
  topology and pool-reduce cadences are NeuronKit's defaults (see
  `GovernorPoolPaths`, ARIA_MCP_INTERFACE.md § 14.2.1), so a Rust test points the
  pool at a scratch directory rather than skipping it.

## 12. Auxiliary HTTP behavior

### 12.1 Read-only endpoints

The loopback HTTP transport exposes graph, lattice, and hosted-estate reads.
They share the transport Origin guard and are routed before the POST-only MCP
guard. Unknown GET paths return the Interface-defined 404 response.

No drawer body, KGFact text, or diary text crosses these endpoints. Graph emits
identifiers and derived topology; lattice emits classification codes and
counts; hosted-estate output emits identity and backend metadata.

### 12.2 Graph snapshot

Graph reads serve a materialized topology snapshot written by the governor.
Before the first snapshot, the response explicitly reports pending structure
with empty collections; there is no inline recomputation fallback.

The snapshot and its topology-input fingerprint are stored and read under the
estate id in uppercase hyphenated form: the canonical `UUID.uuidString` text,
for example `6BA7B810-9DAD-11D1-80B4-00C04FD430C8`. The contract is that both
ports write and read under that key. `GET /api/graph` reads the default estate's
snapshot under it. The store compares the key case-sensitively, so a row stored
under any other case is not read, and the reply is the pending-structure reply
above.

Both governors write and load the snapshot and its fingerprint under that uppercase
key; the Rust governor once wrote the lowercase estate id, and no longer does. A row
a Rust host wrote under the lowercase estate id before that fix is not read and is
not re-keyed: there is no `mootx01 upgrade` re-key step, because the uppercase write where the data
enters is the whole remedy. Such a row holds a recomputed snapshot; the next snapshot
is written under the uppercase key with no previous persisted snapshot to fold
against, so the map re-folds once. No read checks both cases.

Topology math runs over live entities, while tombstoned entities may remain in
the playback payload with explicit tombstone timestamps. The governor skips
expensive recomputation when its topology-input fingerprint is unchanged.

The monitoring gate is checked before estate reads. Failure to read the
monitoring flag fails open for the duty so a transient stats-store error does
not silently freeze topology.

### 12.3 Lattice and estate lists

Lattice addresses are sorted by count descending and code ascending. Empty
estate and read failure remain distinguishable. The hosted-estate list
(`GET /api/admin/estates`) holds the default estate first, then the estates
registered with the dispatcher and the estates in this serve's host roster,
deduplicated by UUID and sorted ascending by UUID text. No other estate is
listed, in either port. Each entry carries the estate's name, kind, backend and
mount state, and a duty state: `notStarted`, `starting`, `running` or `stopped`
for an estate a host of this serve serves, `unhosted` otherwise (the vocabulary
and the state machine are in ARIA_MCP_INTERFACE.md § 14.2.1). An estate that is
no longer open stays listed, with backend and mount state both `closed`. A serve
without a host roster marks every entry `unhosted`. A mount the serve skipped
(§ 11.7) has no host and is not listed.

The authenticated first-party lane serves the same listing as the lane method
`mootx01/host/hosted-estates` (FIRST_PARTY_PROVIDER_SPEC § 2). Both paths build
the listing with one function, so the entries, their order and their vocabulary
cannot diverge between the two. The public builders of § 12.5 return the same
listing.

### 12.4 Sensitivity grant control

Loopback-only control endpoints grant restricted or secret visibility and
revoke all grants. They share the Origin guard and are absent from stdio.

Restricted grants expire at the next local midnight; secret grants expire
thirty minutes after issue. Locking is always permitted because it only reduces
access. The Interface owns the request and response bodies and CLI aliases.

The endpoints act on the serving process's one grant ledger: in a full-mode
serve the ledger recall reads, and on the community daemon (5.37.0) the ledger
its Community grant authority reads, so `mootx01 unlock` and `mootx01 lock`
reach the community daemon too. That authority hands each verified Community
call the live grant: `.secret` or `.restricted` while
one is live, `.elevated` with none, read at the call so the first call after
expiry is back at `.elevated`. The owner's unrestricted session takes it. A
restricted exportable-only (LAN) session takes the lower of its own `.elevated`
cap and the grant, so no grant lifts it. A manager session (§ 12.5) also
takes the lower of its own `.elevated` cap and the grant, so no grant lifts it
either. The stable first-party provider's
operations are not lifted: they keep the no-grant policy, because the
provider closes aggregate reads, tunnel review and memory accept and confirm
(`recall_policy_restricted`) under any wider policy. The in-process owner entry (§ 6.8) keeps the same no-grant policy
for those operations. The endpoint's only check is a fresh
proof timestamp over loopback behind the Origin guard; a grant reaches only
callers that already hold a verified first-party session.

Every read served under a live grant writes one read-under-grant audit row for
each restricted or secret drawer it serves, before that drawer enters the
reply. That is `moot_memory_search` and `moot_memory_get`, and equally every
recall (transcript and similar recall among them), every lens, the knowledge
journal and the data-mobility reads, in both ports. A drawer whose row cannot be
written is not served, whatever the cause, a drawer id the audit writer refuses
included (GENIUSLOCUSKIT_SPEC B-8a): the reply is the one the same read gives
with that drawer gated, and the server writes one stderr line naming the
estate, the drawer id and the grant id, with no content.

Transcript recall looks up each match's drawer by id, in every spelling of the
id, with no sensitivity, state or liveness filter, so a restricted or secret
drawer that exists is always found. A match whose drawer lookup fails counts as
a drawer whose row cannot be written, and is not served. A match whose id finds
no drawer has no drawer to audit and is served unaudited, in both ports, as a
canonical fact with no source drawer is.

A read serves a drawer when the drawer, or a row built from it, enters the
reply. `moot_recall_similar` reads only bulk-exportable drawers, so it never
serves a restricted or secret drawer and writes no row. An operation whose
reply carries no drawer is not a read in this sense and writes no row:
- The derived-signal pass of `moot_reindex` and of the imports. It takes only
  live drawers at `elevated` or below, in both ports and whatever grant is
  live, because every derived signal is built from that cohort
  (GENIUSLOCUSKIT_SPEC, Wing lexicon reads). Its receipt names wings and
  rooms, never a drawer.
- `moot_retire_fact` and `moot_review_fact`, whose replies are `{}`.

`moot_memory_get` audits its drawers in request order, the order its reply
renders (§ 8.5). A single id whose row cannot be written answers not found, as
it does with no grant.

The ranked reads refill their reply by rerunning: `moot_memory_search`,
`moot_memory_recall_transcript` and the canonical fact query. Each rerun is the
same read without every drawer whose row could not be written; the canonical
fact query audits each fact's source drawer and reruns without every source
that failed. A read reruns at most three times and audits no drawer twice. If
a rerun fails, or the third rerun still holds a drawer whose row could not be
written, the reply is the last audited result with every such drawer removed.
A rerun's error is not returned, the stderr lines are still written, and a
failed rerun adds one more line, `[aria-mcp] sensitivity read-under-grant
rerun failed: estate=<estate> grant=<grant or none>`, with no error text. Only
in those two cases can a ranked read's reply hold fewer rows than the gated
read would; no error, marker or count ever names a removed drawer. The other
reads do not rerun: they take rows or drawers in order until the limit counts
served ones, so the next candidate takes a hidden drawer's place. When the
search composes an answer, the answer reads only drawers at `elevated` or below
and the restricted or secret drawers whose audit passed.

**Status.** In progress (ADR 0007). Today the lenses write no
read-under-grant row, and GeniusLocusKit's writer skips a drawer id that is
not a UUID without an error, so AriaMcpKit leaves such a drawer out as a row
it could not write.

The sensitivity advisory does not render in recall payloads (§ 8.4). It lives
in the search/get tool descriptions and the estate-status orientation surface,
where every client encounters it at discovery or orientation (open defect:
no surface carries it, neither the search and get descriptions nor the
estate-status body and orientation guide, § 8.4). Advisory
presence depends only on grant state, never on whether sensitive rows exist;
conditioning it on contents would disclose the protected population.

A live grant lifts reads and never changes the tier of a filing. Every
new record, filed or imported, is `normal` unless it is flagged: a flag is an
explicit sensitivity in the call, or an imported item's own sensitivity label.
No filing verb, importer, adapter or intent reads the grant ledger to choose a
tier. `moot_file_memory` files an omitted sensitivity at `normal` and an
explicit tier as given, with or without a live grant. It answers
`filed memory <uuid>` on one line, grant or not; its data names the tier filed
and the event time only when the caller omitted them. The opt-in `memory`
adapter's contract carries no sensitivity argument: `create` files `normal`,
and `str_replace`, `insert` and `rename` keep the source drawer's tier. A
drawer filed restricted or secret is read back only through the gate that
lifts for a matching grant. Existing records keep their tiers. The Interface
owns the argument, reply and error text.

The `memory` adapter reads under a fixed no-grant posture, whatever grant is
live. It sees a drawer in its wing only when the drawer is not tombstoned, its
raw lifecycle state is 0 to 3 (active 0, pending 1, contested 2, accepted 3),
and its adjective sensitivity is `normal` or `elevated`. Every other drawer is
hidden from `view`, from the existence checks of the writes, and from the
directory listings: a superseded drawer (16), every other lifecycle state, and a
`restricted` or `secret` drawer. A hidden drawer answers as an absent path, so
the adapter never reveals a record it cannot show. A drawer the adapter filed
restricted or secret under a grant is read back only through a grant-aware
operation such as `moot_memory_get`. The adapter is a runner in the sense of
§ 7.3: every refusal it makes once a call reaches it returns `isError: true`
with its text. Invalid parameters are protocol errors instead (`-32602`, § 7.3):
a path that fails the path guard, an argument present with the wrong JSON type
(`null` included, § 7.2), and an `estateID` argument that names another estate (§ 7.1),
which the adapter resolves once per call through the resolver every direct tool
shares. A storage failure while it reads the wing, files or withdraws is an
unexpected runner failure under § 7.3: an `isError: true` result with a fixed
text, the underlying error written to stderr and not into the reply, so the
ports' replies are identical. A memory file is never empty: a
`create` with empty `file_text`, or a `str_replace` whose result is empty, is a
runner refusal (`isError: true`, nothing written), checked at the same point as
the size cap, so the storage refusal of empty content is never reached from the
adapter. Every text operation works on Unicode scalars,
byte for byte in UTF-8, with no normalization, and splits lines on U+000A
exactly. Both ports. The Interface (§ 4.2) owns the per-command arguments, the
refusal and storage-failure texts, the path rule and its error objects, the
wrong-type rule, the check order, the text rule, the insert rule, the size cap,
the empty-content refusal and the `view_range` rule.

The same ceiling gates every write that names a memory. A mutation verb
(`moot_update_memory` in all its mutations, `moot_withdraw_memory`,
`moot_confirm_memory`, `moot_move_memory`, `moot_link_memories`,
`moot_review_tunnel`) resolves its target through the read path's gate: a
target above the caller's ceiling is refused with the same envelope the read
path returns for an absent id, so a caller holding only an identifier cannot
distinguish restricted from nonexistent, and no row, edge or tunnel is written
on a refused call. The tombstone (`moot_erase_memory`) does not: it skips and
counts a target above the caller's unlock (§ 9.2, LOCUSKIT_SPEC B-8c, 5.33.0).
Reporting the count tells a caller who already holds an id and confirms the
tombstone that the record exists above its unlock (skipped 1) where an absent
id returns `memory_not_found`; an unconfirmed call is refused while its
arguments decode, before any lookup, so it tells nothing. The count is
reported by design, and no skipped record is named. `moot_link_memories`
gates both endpoints. `moot_review_tunnel` resolves every non-nil endpoint
through the shared id lookup; a missing endpoint, an unreadable endpoint or
one outside the caller's visibility is `mutation_unavailable`, with the same
fixed message and `retryable: false` in every case, and the tunnel is unchanged.
It never skips an unresolved endpoint. A `correct_sensitivity` mutation may raise the tier of
a row the caller can read; it cannot lower a tier the caller cannot read,
because it cannot reach the row at all. Both ports refuse identically.

An accepted memory is audit-grade, and an agent cannot erase it (5.29.0;
LOCUSKIT_SPEC § S-3 protects the row). `moot_erase_memory` with
`confirmation: true` refuses a memory that was ever accepted, whatever state it
has moved to since: contesting, superseding or withdrawing it first does not
open the tombstone. The storage tombstone checks the caller's unlock before S-3,
so the refusal reveals nothing about a row the caller cannot read. It is a stated reason, not an
outage: code `gate_refused`, not retryable, and its message names the owner
path by who must act, never by how: the agent is told only the estate owner
can remove the memory and not to act for them. No row-level erase exists
outside the agent surface, so the estate owner removes such a memory only with
its whole estate (moot-mgr's estate destroy); an agent running as the owner's
user can usually reach that control, which is why the message does not name
it.
A lineage member that was ever accepted is kept and reported as a refused
sibling (§ 9.2's partial erasure). The same rule holds for every route into
the erase: community duplicate resolution keeps such a drawer and reports
`partiallyApplied` with the kept ids when it erased another older drawer, or
`refused` (`ever-accepted`) when it erased none. The review reads and
tombstones under the caller's real unlock (5.35.0, LOCUSKIT_SPEC B-8c): the
verified first-party session's recall policy restricted by the daemon's
Community grant authority, never a request argument (a restricted LAN session
is exportable-only at `.elevated`). The Community grant authority is the live
sensitivity unlock grant (5.37.0, above): the owner
reviews up to it and at `.elevated` without it, and a restricted session stays
at `.elevated` whatever the grant. The session lists
only drawers within that unlock, so a drawer the caller cannot read is never
offered; the resolution passes the unlock to the storage tombstone, so a
lineage sibling outside it is skipped and counted in `skippedCount`, never
named, and makes the outcome `partiallyApplied`. The review session read reports `skippedCount` beside `session`: the number of active records the caller's unlock hides from it, counted, never named (LOCUSKIT_SPEC § B-8c); 0 when none. An older drawer raised out of
the unlock after the session leaves the filtered set, which changes the session
and group ids, so the call answers `refused` (`action-refused`); only a write
that commits between the drawer read and the tombstone's transaction makes the
store skip an older drawer, counted the same way, and a resolution that tombstoned nothing because every older drawer was
skipped is `refused` (`above-unlock`). A store failure is `failed`
(`unexpected-failure`). Review sessions are kept per caller unlock (5.36.0):
the dashboard, the session, apply, reverse, resolve and complete see only
sessions built under the caller's unlock, so callers at different unlocks
never block, read or complete each other's sessions. `keptMemoryIDs` keeps naming a kept older
drawer the session showed: the session showed it as a duplicate to archive,
and only the list says it was kept. GeniusLocusKit hands the
refusal to both surfaces as a type (`VerbError.everAcceptedRefused`), so
neither reads its text (5.31.0). A reject of an accepted memory points to supersede or withdraw, never to
contest, because contest no longer leads to an erase; it reaches a v2 caller as
`gate_refused` in both ports. The Interface owns the text, which both ports
return byte-identically.

### 12.5 Manager lane surfaces

moot-mgr reaches each daemon over its own password-guarded loopback port, the
manager lane (MOOT_MGR_SPEC § 17.1). The daemon (mootx01) owns that
port: its bind, its password and verifier, and the record that publishes it.
This kit does not serve the port. It supplies three pieces the daemon builds it
from. The Interface owns their signatures and wire shapes
(ARIA_MCP_INTERFACE § 13.4).

**The manager session.** The lane's calls run as a manager session, a third
kind of first-party session beside the owner's session and the exportable-only
LAN session. The daemon gets a dispatcher for it from the
first-party dispatcher, with a capability that only the daemon's first-party
authenticator issues: once per authenticator, and only when its installation
root reads. That dispatcher serves `ping`, the Community calls and
the stable provider's calls through the same admission and recall authorities
as the first-party lane, so both apps get one behaviour. It does
not serve the first-party tool handler or the application service.

- The session starts at the no-grant policy: `.elevated`, any exportability.
  No parameter names a policy, and no caller can mint the session above it.
- Each call narrows the session's policy by the authority's policy. The
  sensitivity is the lower of the two, and the call is exportable-only if
  either side is. Narrowing can only lower the policy.
- **An unlock grant does not lift the session.** Whatever
  `mootx01 unlock private|secret` grant is live, the session reads at
  `.elevated`. An authority at `.normal` lowers it to `.normal`. On such a
  narrowed call the session makes none of the user's decisions: tunnel review,
  memory accept and confirm are refused with `recall_policy_restricted`.
- Unlike the LAN session, the manager session keeps any exportability unless
  the authority asks for exportable-only.
- The owner's session and the LAN session narrow as before.

**Who acts as the user.** The owner's in-process session,
a manager session and an authenticated first-party lane session that is not
restricted to exportable recall act as the trusted user on `moot_review_tunnel`,
on `moot_update_memory` with `mutation` `accept` or `confirm`, and on
`moot_confirm_memory`, only on a call whose recall policy is no-grant. Under any
other policy those three calls are refused with `recall_policy_restricted` before
the operation reads or writes, in both ports, so the LAN session, restricted to
exportable recall, gets that refusal for all three. On review, Accept activates the link, and Reject and
Endorse are recorded under the user. Only the trusted user may accept a memory,
or confirm a proposed memory (one that is pending, or whose trust is proposed
and that is not accepted). An accept by any other caller is refused before any
read. A confirm of a proposal by any other caller is refused after the
sensitivity ceiling gate, so an absent memory and one above the ceiling are
both still not found. Every other tool keeps the session's first-party
identity. A link a first-party session makes and a memory or fact it files
record the provider name `FirstPartyProvider` as their adder, and a fact it
retires or reviews records it as the audit writer, in both ports; the
session's caller id is never recorded. Trust follows
how the session was minted, never an argument. A session restricted to
exportable recall (the LAN session) cannot accept a memory, confirm a proposal
or accept a tunnel; over the LAN lane it also cannot review, since the allowlist
omits `moot_review_tunnel`. Plain-lane and stdio callers keep their agent identity: where they
serve these tools, their tunnel Accept, their memory accept and their confirm of
a readable proposal are refused as user-only (§7.3). No server identity, caller
id, argument or other string makes a caller the trusted user. The trusted user
is a typed identity, carried only by a session at no-grant that is minted as
one of the sessions named above. A plain-lane host whose server identity is
spelled `user` is an agent caller: its accept, confirm and activation are
refused, and its tunnel reject is an objection. The audit spelling `user` is
shared with that host's audit rows.

**The read builders.** Three public builders return what the existing reads
serve, for the same state:

- the `GET /api/lattice` reply (§ 12.3), status and body;
- the `GET /api/admin/estates` reply (§ 12.3), status and body;
- the listing the lane method `mootx01/host/hosted-estates` returns (§ 12.3).

The routes and the lane method call these builders, so the bytes they serve
are unchanged. The builders take a kit and estates directly. They are free of
transport and auth: they read no request, check no credential and know no
port. The daemon serves them on the manager lane. 4242's
`GET /api/lattice` and `GET /api/admin/estates` stay as they are, open and
read-only. Whether they close is a later spec change, and it
needs no change to the builders. A community-only composition has no tooling,
so those two routes still answer `not_found` there; the builders do not
depend on tooling. Each of the two routes, when it reads an estate, is a
foreground call (GENIUSLOCUSKIT_SPEC § Calm scheduling): in both ports it holds
the `ForegroundGate` around the estate read, after the empty-roster 404 check,
so a 404 holds nothing. The daemon reaches the gate only through AriaMcpKit's
public gate call (Swift `holdingForegroundGate`, Rust
`dispatcher.foreground_gate()`), never GeniusLocusKit's `ForegroundGate`
directly.

The dispatcher exposes the estate's foreground gate (Swift
`ARIA_MCPDispatcher.foregroundGate`, Rust `Dispatcher::foreground_gate()`),
the same gate the kit holds, so a host program's own client lanes take
tickets on it. Every Rust dispatcher holds its registry coordinator's gate; a
Swift dispatcher built for community tools only has none (`nil`).

**The setup-window method.** The owner opens a one-time manager
setup window from the signed app. The authenticated first-party lane answers
one more lane method for it, `mootx01/manager/open-setup-window`, beside
`mootx01/host/hosted-estates`. It opens the window and returns the setup code,
which the app shows. moot-mgr's first connect presents that code with the new
password.

- The lane admits the call under the same MAC, replay and descriptor rules as
  every lane call. A restricted (exportable-only) session cannot call it, and
  the plain lane does not answer it.
- The daemon supplies the window through a seam (`ManagerSetupWindowOpener`).
  Window state, single use, expiry and the verifier are the daemon's. A serve
  with no seam does not answer the method.
- The code is never logged or echoed. A failure to open the window returns a
  fixed message that carries neither the code nor the error.
- It is not an MCP tool. It adds nothing to `tools/list`, and it moves neither
  the provider roster, the selected catalog nor the capability digest.

**Rust.** The Rust daemon's manager lane is settled with the Rust lane
(MOOT_MGR_SPEC § 17). AriaMcpKit's side of it is
`Dispatcher::handle_authenticated` with the manager session, which answers
`ping`, the Community calls and the stable provider's calls at the no-grant
policy; mootx01's Rust manager lane calls it
(MOOTX01_CLI_SPEC § 5.23). The dispatcher `run_mounted_with` hands the host also carries the
lattice snapshot, the admin-estates snapshot and the hosted-estates listing as
Rust-only host seams, and the open lane serves its two read routes from
the same seams, so the host serves the same bytes. Both ports write the 200
bodies with sorted object keys and `/` unescaped; Rust writes estate UUIDs in
lowercase (ARIA_MCP_INTERFACE § 13.1).

## 13. Conformance

### 13.1 Release-scoped conformance

Conformance is measured against one named release profile. A port need not
implement later-profile primitives to conform to an earlier profile.

### 13.2 Sources of proof

Conformance consists of:

1. grammar and acceptance-matrix agreement;
2. generated/discoverable tool-schema agreement;
3. behavior and failure-path tests;
4. byte-exact fixtures where the Interface declares literal output; and
5. Swift/Rust parity tests for shared behavior.

The in-process first-party entry (§ 6.8) is outside item 5. It is Swift only,
and it has no Rust counterpart: the Rust port hosts no first-party server and
no authenticated first-party wire. ServingLib's own tests verify the shared
first-party wire vectors, and AriaMcpKit's Rust test
`authenticated_initialize_includes_discovery_without_wire_capability`
(`rust/tests/first_party_provider_tests/contract.rs`) shows at run time that
the Rust port advertises no first-party wire. It is not shared behavior, so it
is not a Swift/Rust parity item.

The community-tool hook is a parity item. The Rust port has the twin of the
Swift `CommunityToolHandler` and its recall policy (AriaMcpKit
`rust/src/community_handler/`). Its dispatcher lists and dispatches community
tools only on an authenticated lane, as Swift does, and never on the public
lane (ARIA_MCP_INTERFACE § 14.1).

The stable first-party provider is a parity item too. Rust serves it only on
the manager lane, through the authenticated entry with the manager session at
the no-grant policy: the same 28-operation catalog, capability digest,
discovery record, admitted tuples (1.3.0 current; 1.2.0, 1.1.0 and 1.0.0 each
held to its own argument grammar) and admission order as Swift, and the same
no-grant recall that a live unlock grant does not lift (§ 12.4). On Rust the
manager session is the only producer of a provider call context. This is the
manager lane both ports have, authenticated the same way in both, not a
separate Rust auth path, so the Swift-only rule for the authenticated
first-party wire (below) does not reach it. The Rust provider tests
are AriaMcpKit `rust/tests/first_party_provider_tests.rs` and
`rust/src/first_party_provider_tests.rs`. mootx01's Rust manager lane is the
only Rust lane that calls the authenticated entry, so the Rust community
handler and provider are reachable from that lane only.

The first-party host call `mootx01/host/hosted-estates` (§ 12.3;
ARIA_MCP_INTERFACE § 13.3) is not exempt from item 5 the way the in-process
entry is, because it returns the shared hosted-estate listing. This lane method
is Swift only because the authenticated first-party wire is Swift only: the
Rust port hosts no first-party server. On Rust the manager lane's
hosted-estate listing is `GET /api/admin/estates` (MOOT_MGR_SPEC § 17.1),
served by mootx01's manager lane. That is
the declared shape of the surface, not a parity gap and not a defect in the Rust
listing (ARIA_MCP_INTERFACE § 17).

The Interface lists the current test entry points and generated surface census.

### 13.3 Conformance backlog

This specification leads; deviations are code defects against it, not
documented variants. The known deviations at adoption time, retrieval
renderers missing score columns with content-alphabetical ordering (precise,
connected, temporal recall), fact search surfacing internal provenance, the
synthesize scaffold fields, and the structured-result field gap, are
enumerated with their target shapes in this document and are resolved by the
conformance pass that brings both ports to it. The adornment-column and
distilled-recall-gate deviations were resolved in schema 19.
Generated projection remains the census source for tool counts; port
metadata differences where backing stores carry different information are
recorded per surface in the Interface.

## 14. Design rationale

### 14.1 Ping rather than reconnect

The server opens an estate at startup and holds it for the process lifetime.
There is no network connection between ARIA and the local estate to reconnect.
`moot_estate_ping` therefore resolves the open handle in constant time and
reports server identity/build serial. Restarting the server is the remedy for
an estate that was not opened at startup.

### 14.2 Journal field name

Journal capture uses `entry`, not `content`, because it writes the
`DiaryEntry.entry` field rather than a Drawer body.

The journal tools (`moot_write_journal`, `moot_read_journal`) act on this
server's own diary under the fixed agent identity `mcp-agent`, in both ports.
No input selects another agent, and the read returns only entries filed under
that identity. The tools are not an all-agent read, and they do not isolate
the diary by client.

### 14.3 Fact-search query

Fact search accepts one optional query spanning subject, predicate, and object.
The shape matches an AI caller's typical entity or relationship cue; a
developer-facing field-decomposed query belongs to a different interface.

### 14.4 One canonical candidate renderer

Discovery surfaces return operational addresses rather than hauling complete
bodies. One shared row keeps results comparable, hydratable, and token-bounded.

## 15. Source disposition

Transition record of the 2.0.0 consolidation (where pre-2.0.0 material
now lives):

| Source material | Destination |
|---|---|
| ARIA language, projection, instances, profiles | Spec §§3–5 |
| Transport, bridge, install, authentication behavior | Spec §6; Interface §§2–3 |
| AI-client tool taxonomy | Interface §§4–10 |
| Verb families and follow-up affordances | Interface §§5–10 |
| Recall/result invariants | Spec §8; wire forms in Interface §11 |
| Lifecycle, facts, contradictions | Spec §9; tool schemas in Interface |
| Teachme, coaching, and modes | Spec §10; types/wire forms in Interface §12 |
| Governor and telemetry | Spec §11; public types/package map in Interface |
| Auxiliary HTTP behavior | Spec §12; request/response schemas in Interface §13 |
| Public Swift/Rust types and package layout | Interface §§14–15 |
| Test commands and fixtures | Interface §16 |
| Legacy changelogs | Retained unchanged in source documents; current requirements integrated above |

## Event-time window

`start_date` and `end_date` are per-call global modifiers, stripped by the chain registry before strict argument decoding
and absent from every operation input schema. They bound the EVENT time of
the rows an operation may return; they are never a score term, a lane, a
candidate supply or a tie-break. Every row-returning operation (search, the
recall verbs, transcript recall, the list verb, fact search and fact
timeline, and the partial-cue, precedence, successors, moment,
free-association and constellation lenses) applies the window before the
rows it returns are chosen: through the frame where the operation fetches by
frame, at hydration where a graph walk has no frame, and by narrowing the
lens's own window where it has one. A canonical fact query carries the
window into the LocusKit query, so it is applied before paging. A malformed or inverted bound is an
`invalid_argument` refusal on those operations, never a silently open
window. Operations that return no rows for the AI to pick from ignore both.
Both ports agree row for row on the same fixture.

## Sensitivity-withheld reporting

`report_withheld` is a per-call global modifier, stripped by the chain registry
before strict argument decoding and absent from every operation input schema.
Only boolean `true` enables it; omitted, false, and other values leave it off.
Successful precise, shaped, vague, connected, distilled, federated and transcript
recall, and partial-cue, keystones and trust-synthesis lenses conditionally add
integer `meta.withheldBySensitivity`. When off, the key is absent and rows and
ordering are unchanged. Refusals and unrelated operations do not disclose a count.

LocusKit counts primary candidates excluded only by its default adjective-
sensitivity ceiling while all other frame predicates admit. Explicit sensitivity
filters yield zero. Vague counts hop-1 candidates; federated counts only the
grant-authorized source population. Keystones counts only ranked topK endpoint
drawers rejected at hydration by that ceiling, not all graph endpoints. Later
provenance projection and tunnel counts are separate. The default Rust partial-cue
frame remains its current frame; this modifier does not change frame admission.

Transcript recall supplies the caller's explicit sensitivity ceiling in both
ports (default elevated, or the live grant ceiling). Rust now matches Swift's
existing caller-frame construction; the state default remains CurrentlyBelieve.
Its sensitivity-default-only count is therefore zero, including when restricted
candidates exist. This correction is separate from the partial-cue frame unit.

The optional meta field uses existing additional-properties permissions; catalog
schemas, release artifacts and the pinned capability digest are unchanged. Global
modifier help is documented once and pinned byte-identically in both ports.

## Security repair contract

### Trusted review attribution and authorized aggregates

A caller cannot select a tunnel reviewer identity through tool arguments.
Review attribution is trusted-context derived, and acceptance requires trusted
user identity. Rejected estate/sensitivity admission cannot reward a memory.
Memory answer citations are derived only after provenance admission. Lens
counts and conflicting fact groups use the admissible population; hidden
values cannot influence public contradiction totals. Reclassification applies
the active sensitivity ceiling before either reporting or changing rows.

## Matrix refresh execution

The temporal-causality cycle requests/coalesces GLK refresh work and returns
promptly. Acceptance is not completion. The hourly cadence is unchanged.
Startup, standing signals and dream share one GLK refresh owner per estate.

Explicit dream may await the required refresh outside request-critical
coordination; queued work cannot be reported as a completed rebuild. Foreground
requests are not serialized behind full matrix computation. ARIA implements
neither matrix SQL nor legacy conversion/compaction inside recall or governor
ticks. Idle execution is not proof that migration and reclamation are complete.

### Explicit dream reward window

`moot_dream` runs one REM-ALPHA cycle with the dreaming daemon's own reward
window, in both ports: the recall traces whose `recalledAt` lies in
`[now - tickIntervalMs, now]`, both bounds inclusive, at the full millisecond
of the admitted `now` (NEURONKIT `DreamingPolicy.tickIntervalMs`, default
300 000 ms, the policy of a fresh in-memory policy store). Swift reads it
through `DreamingDaemon.triggerDreamingCycle(now:sessionID:)`; Rust builds the same
bounds in the millisecond form `recalledAt` is stored in (LOCUSKIT_SPEC I-7).
A trace recalled earlier in the same second as `now` is inside the window.
The surface mints one session id per `moot_dream` call, at admission, as a
lowercase hyphenated UUID (36 characters; Rust mints it with
`Uuid::new_v4().hyphenated()`, the same form as Swift), and passes it to the daemon, which
writes it into the cycle's start and end markers; no id is minted per tick or
per kind.
The v2 dream runs no REM-THETA, BETA or OMEGA cycle.
The result reports the pairs the cycle sent to the dream sink
(`dreamedTunnelPairs`), and its `proposalsEmitted` is always empty, since
REM-ALPHA files no proposals.

## Search row excerpts

A `moot_memory_search` row's `excerpt` is the passage of the record that
matched the query, not the record's head: the 512-scalar window around the
anchor whose following window holds the most distinct query terms (ASCII-
lowercased alphanumeric runs of three or more scalars; earliest anchor on
ties), led by "…" when it does not start at the head, so the row stays within
the compact form. A `near` request, or a record holding no query term, keeps
the head. The rendering follows ranking and changes no order or score.
Conformance: `AriaV2MatchingExcerptTests` (Swift) and
`render::tests::matching_excerpt_windows_on_the_matched_passage` (Rust) pin
the same fixture on both ports.

## Import tails and the basis retrain

`moot_json_import`, `moot_palace_import` and the vault import encode every
imported drawer to full coverage in the background and return; they never
retrain the embedding basis on their own. Each import replies once its
drawers' encode jobs are queued, before any encoding; the gated encode
workers pay them in the background (GENIUSLOCUSKIT_SPEC § Calm scheduling),
and their progress shows in the encode lane of `moot_drain_status`. What follows depends on the
serving transport: the resident daemon queues the retrain-basis duty for its
own worker at the end of the import when no foreground call holds the gate
(GENIUSLOCUSKIT_SPEC § Calm scheduling). While one does, the request queues
nothing, and the resident's own duty cadence queues the retrain once the corpus
owes one (CORPUSKIT_SPEC B-25); the import's growth counts toward it.
`moot_rebuild_status` reads `running` with `progress` while the worker pays it.
A stdio serve queues nothing, because it is stateless and does only what it is
asked. On a stdio serve the
caller retrains through `mootx01 drain`, which asks the corpus whether a
retrain is owed (CORPUSKIT_SPEC B-25) and pays it, or through
`moot_reindex`, which always ends a large backfill with the retrain. Both
ports, same rule (GENIUSLOCUSKIT_SPEC 4.19.0).

An estate-scope `moot_reindex` starts the encode-missing sweep first and
runs the derived-signal rebuild beside it: the sweep's first pass is on the
encode queue before the rebuild begins, so a resumed estate (rows complete,
encode short) does not wait for the lexicon pass to start encoding. The
rebuild skips every wing whose lexicon is current (GENIUSLOCUSKIT_SPEC § Import
derived-signal tail). A wing-scope `moot_reindex` rebuilds derived signals only
and starts no sweep. Both ports.

On a small delta the encode-missing sweep does not retrain: it awaits the
encode drain barrier, which publishes the resident vector index. Each wait
that ends in a drain timeout is retried, because a drain timeout is not an
outage (CORPUSKIT_SPEC § 6; a long reindex can hold the drain, B-31); any
other error ends the sweep at once, and once the estate has dropped its
ingest queue (it closed), the wait returns at its next window. The
`moot_reindex` and import-tail sweeps run detached and wait with no budget;
a caller that waits inline (`mootx01 drain`) passes one, and a spent budget
returns the last drain timeout. Both ports.

While wing LSA is switched off (`GeniusLocusKit.wingLSAEnabled`, Rust
`WING_LSA_ENABLED`; GENIUSLOCUSKIT_SPEC § Wing LSA switch) `moot_reindex` builds
no wing LSA: `lanes: "all"` runs the lexicon pass alone, and `lanes: "dense"`,
which is the wing LSA lane, has nothing to build and returns a completed
receipt that touches no wing. Every maintenance receipt carries
`lsa_lane: "disabled"` while the switch is off, so a caller reads that no wing
LSA was built rather than inferring it from empty lists. The kit's
`rebuildDerivedSignals` still accepts the `lsa` lane when a caller names it.
Both ports.

The derived-signal tail of `moot_json_import` and `moot_palace_import`
(GENIUSLOCUSKIT_SPEC § Import derived-signal tail) runs after the rows are
written, so it never turns the call into a refusal: the import returns its
counts and, when asked, its id map. A touched wing whose LSA build or lexicon
is refused (the 2,000,000-cell LSA matrix budget, the 4,096-source lexicon
budget) or fails is listed in `maintenance.owed_signals` with its lane and
cause, and `maintenance.completed` is false; the signal stays owed to its duty.
A tail that cannot run at all returns the same receipt with `completed: false`,
nothing rebuilt and `maintenance.failure` carrying the cause. The fact-vector
pass of a `moot_palace_import` runs in the background after the reply. A
failed pass is written to stderr and leaves the reply unchanged: the receipt
stands, `maintenance.completed` and `maintenance.failure` describe the
derived-signal tail alone, and the facts the pass did not pay stay owed. Each owed signal
and each failure is also written to the server's stderr. Both ports.
