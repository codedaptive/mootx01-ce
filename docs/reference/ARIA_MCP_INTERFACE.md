---
title: aria-mcp Interface
version: 34.1.0
status: draft
date: 2026-12-28
description: "Public API surface for aria-mcp in both the Swift and Rust ports. 2.0.0: consolidated reorganization (adopted from the earlier proposed ARIA specification and interface pair): full result-format grammar catalog with Samples, structured base-row-plus-extensions schemas, zero/one/many active-adornment composition and structured minter provenance. Full history: ARIA_MCP_INTERFACE_CHANGELOG.md. 2.3.0: per-operation entry template across the six-family catalog. 2.11.0: subject-length contract violations on moot_file_memory and moot_update_memory (setSubject) now return isError:true results rather than JSON-RPC errors. 2.12.0: moot_memory_search reply parity across the ports (Rust honours explain, its structured rows carry the Swift field set. 2.13.0: moot_file_fact oversize subject now returns isError:true with the contract message) S1/S2 row schema updated: firstSentence→bestSpan, ssc object→sscFacts string, adornment column retired; moot_distill and moot_redistill retired. 2.15.0: dark mint tools and MOOTX01_MINT_TOOLS removed; adornment_miner status lines gone; Rust tools/list drops moot_distill/moot_redistill. 2.16.0: moot_estate_status drops the index_composition_policy line, both ports. 3.0.0: removed stored adornment projections and the contentFallback representation; recorded the removed force-redistill service. 3.1.0: moot_memory_search answer block parity, the Rust reply renders confidence:, citations: (five ids) and signals: in the Swift shape. 3.2.0: the signals: line reads the span rerank stage (lane_agreement = lexical-versus-span order agreement, dense_spread = span cosine spread) and the discrimination cap fires only when no span rerank stage is registered on the estate. 3.3.0: moot_packet_get and moot_packet_lineage read through the same containment gate as moot_memory_get (state, wing, room, sensitivity ceiling lifted only by a live grant, provenance Restricted/Secret drop) and take an optional wing argument. 3.4.0: moot_file_memory files at the live sensitivity grant ceiling, both ports: an omitted sensitivity takes the grant's tier, a lower explicit tier returns isError:true naming the ceiling, and the reply adds a sensitivity: line while a grant is live. 3.5.0: the same ceiling on moot_file_packet (new optional sensitivity argument, Swift) and on the memory adapter's create, str_replace and insert (no argument, both ports). 3.6.0: the discrimination cap reads the span rerank stage alone; the whole-record dense lane and its presets compile only under the WholeRecordDense trait. 3.7.0: the moot_recall_shaped roster under the dark switches (DenseFamilies 37 names, LSA 39, product build 26) and the byte-identical whole-record vacuum line printed by mootx01 upgrade in both ports. 3.8.0: §2.8 records the aria-mcp command line in both ports, the accepted forms, the four refusals, exit 1 on a usage error, --help, and the rule that --in-memory resolves its catalog record first and then serves it transient; the 120 of the subject contract is stated as Unicode scalars. 3.9.0: §2.8 corrects --in-memory: the estate starts empty (record resolved for validation only, content NOT loaded); table row and explanatory text updated. 3.9.1: ARIAServerConstants (in AriaMCPWire) added to §14.3 (the single stored declaration of noSubjectMarker, so consumer targets that link only AriaMCPWire have an interface reference) the v2 catalog is now the only published surface (git tag ARIAv1-Terminus marks the last commit before the v1 surface was removed); moot_federated_search renamed moot_federated_recall, moot_run_migration renamed moot_migration_run, moot_confirm_migration renamed moot_migration_confirm; moot_recollect removed (§16.3 retired-names list); dispatchableUnadvertisedTools removed from the frozen-posture read-set description (§12.2). 3.10.0: the catalog gains four previously-undocumented entries (moot_memory_recall_transcript, moot_propose_contradictions, moot_help, and moot_monitoring_set) each added under its family/tier with the standard per-operation template. 3.10.1: front-matter description updated to include the 3.9.1 and 3.9.2 entries that had been omitted; no contract change. 3.10.2: §12.5 coaching triggers wired to the v2 surface, AriaV2Coach/v2::coach implements all six triggers; the v2 envelope gains a new hint slot (structuredContent['hint'] + appended 'hint: …' line in content[0].text) and a periodic coaching block appended to content[0].text at the controlled cadence; estate-provisioned coaching_calls and sticky_enabled apply via applyPreferences on the first dispatch call. 3.11.0: moot_reclassify_fdc promoted to a real v2 write path, adds apply, mode, limit arguments; output moves to 18-field structuredContent.data contract (content[0].text carries a compact human report truncated at 512 scalars); moot_estate_status data gains fdc_recalculation field (current/missing/stale). 3.11.1: moot_recall_distilled Output gains capabilities.distillation and compact-text display line; §11.2 distilled sample extended with display line; §11.6 capabilities table and schema rule updated. 3.11.2: §11.6 capabilities paragraph extended with one sentence stating that distillation is measured over the rows actually emitted carrying a distilled field, after the row cap and privacy projection, using the CognitionKit measurement; the v2 surface sums per-row originalTokenCount and tokenCount from the recipe. 3.12.0: §3.2 rewritten to document the global-modifier contract, mode is stripped at the ARIA door before decode (not injected into per-tool schemas); documented once in the moot_help directory response under the global_modifiers key; owner operations that declare mode in their own input schema are excluded from door stripping; ARIASessionProtocol names the modifier. 4.0.0 (BREAKING): the four work-packet operations retired, moot_file_packet, moot_packet_get, moot_packet_list, moot_packet_lineage removed from the catalog, both ports (Swift only ever had a live implementation; the Rust twin never existed). Tool count is now 80 (vault-on) / 73 (vault-off). 4.1.0: adds report_withheld and meta.withheldBySensitivity to the recall and lens operations. 4.2.0: adds moot_memory_get(depth: \"skim\") and its preview-only skim object. 4.3.0: moot_list_lenses output is ordered alphabetically by tool name; both ports sort explicitly. 4.5.0: moot_recall_shaped roster is 35 entries (RI + LSA + whole-record presets); DenseFamilies and WholeRecordDense switch references removed from all tool descriptions. 4.6.0: adds moot_recall_similar, the paraphrase door over the whole-record LSA lane (query, limit 1-50 default 10, estate_id; transcript-shaped rows, no evidence block), both ports; tool count 81 (vault-on) / 74 (vault-off); the capability digest moves. 4.7.0: moot_drain_status always lists the fact_extraction lane (pending = drawers still owed extraction for the active recipe); report shape unchanged; both ports. 5.6.0: refusal-code parity, orchestration_unavailable on the three orchestration operations, mutation_unavailable on moot_review_tunnel, lens_unavailable for a self comparison on the two comparison lenses, invalid_argument for a moot_json_import seed file that fails to decode; both ports. 5.17.0: the span_encode and facts.vectors drain detail on moot_drain_status and moot_estate_status adds encoder off: no active encoder recorded and encoder off: active encoder record unreadable (no substitute encoder); report shape and catalog unchanged; both ports. 5.13.0: the Rust port projects the fact source context fields and applies Swift's tombstone and exportable-only visibility to them; the catalog identity is shared by both ports. 5.14.0: refusal-code parity on the eight knowledge and journal operations: invalid_argument for a foreign estate and for retiring a hidden fact, source_unavailable on moot_file_fact, operation_failed otherwise; both ports. 5.22.0: moot_recall_scoped and moot_review_fact are both in the catalog; tool count 83 (vault-on) / 76 (vault-off); the capability digest moves. 5.22.1: version bump for the canonical-query window note. 5.26.0: combines two development lines; moot_memory_search formula / formula_params and moot_review_fact are both in the catalog (83 / 76); the capability digest moves to 7093c444. 5.27.0: § 2.3 number text: both ports write a double as Swift JSONSerialization does (%.17g), pinned by mcp_number_tokens_v1.json. 5.28.0: § 2.3 request numbers read correctly rounded in both ports (Swift NSDecimalNumber tokens through Double(String)); the 38-digit Foundation limit is stated. 5.29.0: combines two development lines' changelogs, one carrying the Core AI and ONNX encoder work. 5.30.0: moot_estate_status encoders entries carry lane (recall|bulk) and requested_unit, one entry per encoder kind and lane, both ports; the catalog digest moves to 379a84be. 5.31.0: adds moot_recall_effort and moot_recall_candidate_pick, the show-and-set operations of the server recall settings, both mutation tools; catalog 85 / 78, identity fc6652e3. 5.32.0: the recall setting data gain the optional persisted value; a refused settings file is refused with recall_settings_unwritten and never rewritten; identity fc9aa661. 5.33.0: the server recall settings split into status and set operations (moot_recall_effort_status / _set, moot_recall_candidate_pick_status / _set); the combined moot_recall_effort and moot_recall_candidate_pick are removed; catalog 87 / 80, identity 43b5aace. 5.34.0: a frozen serve refuses exactly the mutation inventory refused set, by tool name (moot_hunt_contradictions, moot_migration_run and moot_vault_export are now refused); moot_propose_contradictions is a mutation in both ports (installer Ask); the Rust invalid-argument errors carry the data message as the top-level message and the shared decoder wording, allowed and correction of Swift (data.path stays JSONPath in Rust, open ruling); an unknown tool is Unknown tool: <name> in both ports; a malformed event-window bound on fact search and fact timeline is an invalid_argument refusal in both ports. 5.35.0: readOnlyHint is true exactly for the frozen read set and false for every mutation-inventory refused tool; moot_hunt_contradictions, moot_migration_run and moot_vault_export are effect write; catalog 87 / identity bb884170; data.path is JSONPath in both ports; per-operation argument errors carry Swift's wording in both ports. 5.36.0: one caller-instant accept set in both ports (event_time, start_date / end_date, lens instants, dream now; journal and fact dates without fractions); every v2 refusal carries meta (build_id, capability_digest, effect, completeness); moot_file_memory subject length is the count-free form in both ports; nested migration entries and plans report full paths; unknown memory is one sentence in both ports. 5.40.0: moot_erase_memory refuses a memory that was ever accepted with gate_refused and the K1 B message naming the owner path; the accepted reject message drops contest (ruling K1 B). 5.40.1: the owner path text names the owner, not the destroy; moot_update_memory gate_refused in both ports. 5.40.2: changelog entries restored (5.40.0 as written; round-1 changes in 5.40.1). 5.40.3: the partial erase reply names why siblings were kept; § 11.11 states the printed text. 5.41.0: the per-fact-kind quality level operations moot_fact_quality_level_status and moot_fact_quality_level_set. 5.42.0: moot_lens_free_association's seed reaches the walk as canonical lowercase text in both ports and is matched up to letter case (R-FP-SEED). 5.32.0: moot_recall_shaped gains the optional room argument (a room name narrowing the recall to that room of wing; room without wing is invalid params); catalog identity moves; both ports. 5.33.0: moot_update_memory, moot_withdraw_memory, moot_erase_memory, moot_confirm_memory, moot_move_memory, moot_link_memories and moot_review_tunnel answer a lifecycle-gate refusal with gate_refused and the shared phrase; every other lower failure stays mutation_unavailable; catalog unchanged; both ports. 5.34.0: new operation moot_recall_composed (gather, sequence, select, return; no presets; rows per returned member with unit, scores and replacedBy; meta.composed stage counts); catalog identity moves; both ports. 5.43.1: combines two development lines (both changelogs kept). 5.44.0: moot_estate_status data gains the required fact_models array (each loaded fact-chain model's requested unit, unit and fallback reason on the compute ladder), both ports; catalog identity 272c521f. 5.46.0: moot_erase_memory outcome values tombstoned / tombstoned_partially / nothing_tombstoned, meta.skippedNotExportable, reply text says tombstoned; catalog identity d46d21ee. 5.48.0: estate hosts and mounts (§ 14.2.1): one EstateHost per served estate, the default included; a mount is host-owned and is listed by the admin estates endpoint in Swift only (open defect, § 17); catalog unchanged. 5.48.1: the comparison estate of moot_lens_overlap and moot_lens_divergence resolves only from the estates registered with the dispatcher, so a mounted estate is lens_unavailable in both ports; catalog unchanged. 5.49.0: the Rust maintenance open reports the grant ids the offline migration chain left unconverted (new_sqlite_for_maintenance_with_report, § 14.2.1); the existing opens keep their signatures; catalog unchanged. 5.50.0: moot_memory_list accepts filter exportable beside missing_subject in both ports (a selector over public drawers); the catalog schema changes and its identity moves to deba9877389a3b615a2e2b3d23c7b020f2b1650ee9508f2a98a333e1a6bb4cbf. 5.51.0: the Swift `FirstPartyInProcessProvider`, the in-process owner caller of the stable first-party provider (§ 14.4, § 15.1); Swift only; catalog unchanged. 5.52.0: GET /api/admin/estates lists one set in both ports, the default first, and each entry gains dutyState (§ 13.1, § 14.2.1); an additive key, so the catalog is unchanged and its identity stays deba9877389a3b615a2e2b3d23c7b020f2b1650ee9508f2a98a333e1a6bb4cbf. The Swift listing of estates this serve neither registers nor hosts, and the Rust open defect, are removed. 5.52.1: S6 quoting, CSV line splitting and field trimming decide per Unicode scalar in Swift, matching Rust byte for byte; the § 11.9 round-trip wording is corrected; no wire or catalog change, catalog identity does not move. 5.54.0: moot_migration_confirm takes an optional winner_branch_id and, with none, discards the listed disqualified candidates (discard-only; discard_branch_ids must then be a non-empty array of UUIDs, enforced at argument decode); the reply's promoted_branch_id is present only on a promotion; moot_migration_run marks disqualified branches and never discards them; a refused discard id answers with CognitionKit's action text and retryable false (§ 9); the catalog changes and its identity moves to 1108f5e64451bba24555d7cca57916867b0c4b3c673e2445f8f9477bd0d95841. 6.2.0: memory tool port parity (§ 4.2): estateID naming another estate is refused (-32602) in both ports; the path guard has one message set with the shared decoder data (invalid_argument, $.<argument>) and corrections; wrong-typed and null arguments are -32602 in that shape; storage failures are isError results with three fixed texts instead of -32603; new text rule (Unicode scalars, split on U+000A), insert rule and check order; empty resulting content on create and str_replace is refused (Error: File content cannot be empty); a whole-valued insert_line (1.0) is accepted; the foreign-estateID refusal names moot_federated_recall; the frozen --in-memory divergence is labelled BUG K-108; no catalog change, catalog identity 1108f5e6 unchanged. 8.0.0: the live reply text of each of the 26 tools in §§ 5 to 10 (eleven data-mobility tools, memory list and get, nine knowledge and journal operations, four orchestration tools) is stated, with every branch variant, and pinned by one shared fixture read by both ports; argument checks are stated at their decode or runner stage, and a foreign `estate_id` is `lens_unavailable` on the 23 lenses and `invalid_argument` on the nine ordinary recalls, `moot_memory_search`, `moot_memory_get` and `moot_file_memory` (Spec § 7.3); `echo_query` is built in both ports on the three recall tools that take it (K-193); the subject contract is counted in grapheme clusters, the file_memory and file_fact refusals are stated, and the ruled citation is 2026-10-05; the companion-CSV and S6 value text is stated; BUG K-160 labels the 38-digit parser limit, BUG K-162 the S6 and dataset grammars and BUG K-181 to K-187 the § 11 grammars, control lines, synthesis document and advisory, each in § 17; K-180 is closed by the live reply text fixture; K-159's calendar/range difference remains open pending the F3 ruling, as the 8.0.0 changelog entry records; no catalog change, catalog identity 1108f5e6 unchanged. 8.1.0: the Rust surface gains configure_onnx_runtime_from_settings (§ 14.2.1), which records the ONNX Runtime library path from recall_compression.ort_library at estate open; no wire or catalog change, catalog identity 1108f5e6 unchanged. 8.2.0: the Rust surface gains EstateRegistry::register_inmemory_with(owner, opening) (§ 14.2.1), an additional in-memory estate opened under an EstateOpening, replacing the undocumented register_inmemory_federating draft; register_inmemory is listed beside it; the added estate joins the registry's estate map without lifting the default-estate gate (a direct estate_id naming it is refused) and is reached, by its handle UUID, only as the comparison_estate_id of moot_lens_overlap and moot_lens_divergence and, when it is the only additional estate, as the moot_federated_recall source under a grant it has issued to the default estate; the registry's coordinators carry an identity folder, so a federating open of a durable estate no longer fails with IdentityFolderRequired; no wire or catalog change, catalog identity 1108f5e6 unchanged. 8.2.1: the GET /api/graph entry states the topology snapshot key rule (uppercase hyphenated estate id, case-sensitive read; Spec § 12.2); documentation only. 8.3.0: reference-expansion limits are host-injectable: Swift ToolDispatcher.init and FirstPartyProviderExecutor gain an optional referenceExpansionLimits override (§ 14.1, § 14.4) and the Rust surface gains Dispatcher::with_reference_expansion_limits (§ 14.2.1); by default each loads the user's settings once at construction; the intent-span render output is unchanged; no wire or catalog change, catalog identity 1108f5e6 unchanged. 9.0.1: K-580 closed: the Rust governor writes the topology snapshot under the uppercase hyphenated estate id, so the open-defect text in § 13.1 and § 17 is removed; lowercase rows already written are not re-keyed (the ruling of 2026-10-25 retires the mootx01 upgrade step); documentation only, no wire or catalog change, catalog identity 1108f5e6 unchanged. 9.0.2: the six output instant fields of the fact, journal and contradiction rows (K-627) are written as UTC whole seconds, rounded down (YYYY-MM-DDTHH:MM:SSZ), stated in § 2.3 with those fields named there; the Rust fractional millisecond text is removed to match Swift; field names, stored stamps and the caller accept set (§ 16.1) are unchanged; catalog identity 1108f5e6 unchanged. 9.0.3: the ordinary fact search and fact timeline are stated as filing-time ascending, oldest first, and the canonical selector branch keeps its own stored-source-ID-then-fact-ID order; the journal tools are stated to read and write this server's own diary under the fixed agent mcp-agent; the propose success-data divergence is labelled BUG K-677 with a § 17 row; the K-181 table literal is escaped; documentation only, no wire or catalog change, catalog identity 1108f5e6 unchanged. 9.0.4: the propose success data is the released catalog shape in both ports (analysis_ref, expires_at as the hunt's cached expiry, candidates in request order); the Swift results key is removed and BUG K-677 is closed, so its Output paragraph and § 17 row are removed; the change is to the Swift success data only, with no input, refusal, catalog, schema or capability digest change; catalog identity 1108f5e6 unchanged. 9.0.5: the Rust port's renderings of a stored Drawer instant (memory rows, recall and lens rows, anchored fact source fields) read it as milliseconds only, matching the Swift port; a PATCH correction, with no stored record converted, no compatibility handling, no input, catalog or digest change; catalog identity 1108f5e6 unchanged. 9.0.6: wording only; team-role attributions and branch-workflow references are removed from the prose, with no behavior, contract, input, catalog or digest change. 9.0.8: the Rust SQLite open of a serve, of a mount and of register_sqlite refuses an existing non-empty estate whose glk_estate_format stamp is absent, older or newer, before geometry normalization, before the store opens and before any migration write, with the open's error text (§ 2.8); the frozen missing-file row covers zero-byte files; a PATCH correction, with no wire, input, catalog or digest change; catalog identity 1108f5e6 unchanged. 9.0.9: the Rust serve open and mount open of a SQLite estate refuse a request whose at-rest posture (plaintext or encrypted) contradicts the estate file, before anything is written, with three refusal texts (§ 2.8, § 14.2.1, § 17); register_sqlite takes no posture and has nothing to compare; a PATCH implementing an existing rule, with no wire, input, catalog or digest change; catalog identity 1108f5e6 unchanged."
spec_type: protocol
authors: MOOTx01 maintainers
relates_to:
  - ARIA_MCP_SPEC.md (the behavioral contract)
  - GENIUSLOCUSKIT_SPEC.md (the estate verb surface tools dispatch to)
  - LOCUSKIT_SPEC.md (drawer storage and lifecycle semantics)
---

# aria-mcp Interface

This document defines how clients and implementations address ARIA: transports,
methods, tools, arguments, public types, wire shapes, endpoints, package
locations, and conformance entry points. Behavioral meaning and invariants live
in [ARIA_MCP_SPEC.md](ARIA_MCP_SPEC.md). This 2.0.0 revision is the adopted
consolidation of the pre-2.0.0 document (history preserved in
[ARIA_MCP_INTERFACE_CHANGELOG.md](ARIA_MCP_INTERFACE_CHANGELOG.md)); the
drafting record lives in the archived proposed ARIA specification and interface pair.

## Contents

1. [Interface boundary](#1-interface-boundary)
2. [Transport and protocol](#2-transport-and-protocol)
3. [Common tool contract](#3-common-tool-contract)
4. [Tool surface and provenance](#4-tool-surface-and-provenance)
5. [Recall family](#5-recall-family)
6. [Capture family](#6-capture-family)
7. [Lifecycle family](#7-lifecycle-family)
8. [Lenses family](#8-lenses-family)
9. [Maintenance family](#9-maintenance-family)
10. [Utility family](#10-utility-family)
11. [Shared result formats](#11-shared-result-formats)
12. [Session interface](#12-session-interface)
13. [Auxiliary HTTP endpoints](#13-auxiliary-http-endpoints)
14. [Public implementation types](#14-public-implementation-types)
15. [Package and dispatch map](#15-package-and-dispatch-map)
16. [Errors and conformance](#16-errors-and-conformance)
17. [Source reconciliation](#17-source-reconciliation)
18. [Changelog](#changelog)

## 1. Interface boundary

### 1.1 Audience

This reference serves:

- MCP clients discovering and calling the `moot_*` surface;
- SDK implementers maintaining the Swift and Rust ports;
- test authors pinning schemas and byte-exact response forms; and
- operators connecting local clients to the resident daemon.

### 1.2 Ownership

This Interface owns:

- method, tool, argument, field, endpoint, and public-type names;
- required/optional status, types, default representation, and legal values;
- JSON-RPC, JSON, and text response forms;
- package and symbol locations; and
- conformance commands and fixtures.

The Spec owns semantics, invariants, state transitions, release profiles, and
behavioral failure rules.

### 1.3 Surface discovery

The generated `tools/list` response is the authoritative census for a running
build. Counts recorded in the source documents are snapshots from different
versions and port configurations. This reference therefore organizes tools by
stable family and provenance rather than maintaining one prose total.

## 2. Transport and protocol

### 2.1 Server methods

The transport-neutral dispatcher handles:

| Method | Interface |
|---|---|
| `initialize` | Echo negotiated protocol version and advertise capabilities |
| `ping` | Return protocol-level liveness |
| `tools/list` | Return generated tool descriptors |
| `tools/call` | Dispatch one named tool with one argument object |
| notifications | No response frame |

`tools/call` applies the `schema_version` format gate first, on every lane in
both ports (the open lane included): a string `schema_version` in `params`
that does not split on `.` into three parts with the first `geniuslocus` is
refused `-32602` with `schema_version '<value>' not accepted by this server`.
The protocol versions `initialize` negotiates are ServingLib's (Swift
`MCPProtocolVersions`, Rust `SUPPORTED_PROTOCOL_VERSIONS`); AriaMcpKit keeps
no list of its own.

Resources, prompts, completions, sampling, elicitation, and tasks follow the
release profiles in the Spec.

### 2.2 JSON-RPC envelope

The envelope and wire-value types of § 2.2 and § 2.3 live in ServingLib: the
Swift module `ServingLib` and the Rust crate `serving-lib` (SERVINGLIB_SPEC § 4
item 1), where the Rust wire value is named `JsonValue`. `AriaMCP` does not
re-export them: a package that names one imports ServingLib and declares the
dependency itself, in both ports (SERVINGLIB_SPEC § 3). `AriaMCP` re-exports
`AriaMCPWire`, which holds Aria's own wire constants (`ARIAServerConstants`,
§ 14.3) and mootx01's host profile, `ServingProfile.mootx01` (Rust:
`aria_mcp::mootx01_serving_profile::mootx01_serving_profile()`).

```swift
public enum JSONRPCErrorCode {
    public static let parseError: Int          // -32700
    public static let invalidRequest: Int      // -32600
    public static let methodNotFound: Int      // -32601
    public static let invalidParams: Int       // -32602
    public static let internalError: Int       // -32603
    public static let toolDispatchFailure: Int // -32010, internal marker
}

public struct JSONRPCRequest: Sendable, Equatable {
    public let jsonrpc: String
    public let id: JSONValue?
    public let method: String
    public let params: JSONValue?
    public init(jsonrpc: String = "2.0", id: JSONValue?, method: String, params: JSONValue?)
    public var isNotification: Bool { get }
    public static func decode(_ value: JSONValue) -> JSONRPCRequest?
}

public struct JSONRPCResponse: Sendable, Equatable {
    public let jsonrpc: String           // always "2.0"
    public let id: JSONValue
    public let payload: Payload
    public enum Payload: Sendable, Equatable {
        case result(JSONValue)
        case error(JSONRPCError)
    }
    public init(id: JSONValue, payload: Payload)
    public static func ok(_ id: JSONValue, _ result: JSONValue) -> JSONRPCResponse
    public static func failure(_ id: JSONValue, _ error: JSONRPCError) -> JSONRPCResponse
    public func encoded() throws -> Data
}

public struct JSONRPCError: Sendable, Equatable, Error {
    public let code: Int
    public let message: String
    public let data: JSONValue?
    public init(code: Int, message: String, data: JSONValue? = nil)
}
```

**Reply envelope key order.** Both ports write a reply through ServingLib's
`JSONRPCResponse.encoded()` (Rust `JSONRPCResponse::encoded`) with its keys in
a fixed order: `jsonrpc`, `id`, then `result` or `error`; an error object is
`code`, `message`, then `data` when present.

**Dispatcher conformance.** `ARIA_MCPDispatcher` conforms to ServingLib's
`JSONRPCHandler` (`handle(_:) async -> JSONRPCResponse?`), so ServingLib's
serving code calls it directly. The Rust dispatcher reaches serving-lib
through the open-lane and authenticated-lane `McpToolHost` implementations.

### 2.3 JSON wire value

```swift
public enum JSONValue: Sendable, Equatable {
    case null
    case bool(Bool)
    case integer(Int64)
    case double(Double)
    case string(String)
    case array([JSONValue])
    case object([String: JSONValue])
    public static func from(_ any: Any) throws -> JSONValue
    public static func parse(_ data: Data) throws -> JSONValue
    public static let deepestAcceptedNesting: Int  // 127
    public func encoded() throws -> Data
    public var foundationObject: Any { get }
    public var objectValue: [String: JSONValue]? { get }
    public var stringValue: String? { get }
    public var integerValue: Int64? { get }
    public var boolValue: Bool? { get }
    public var arrayValue: [JSONValue]? { get }
}

public enum JSONValueError: Error, Equatable {
    case unsupportedType(String)
    case nestingTooDeep(deepestAccepted: Int)
    case notUTF8
}
```

**Number text.** Both ports write the same token for a number in every reply
byte they send: the JSON-RPC frame (stdio and HTTP) and the serialized
`structuredContent` text block. Swift is primary: `encoded()` writes each
number, string, `true`, `false` and `null` through `JSONSerialization`, and
`AriaV2Envelope.appendStructuredText` writes its whole block through it;
`JSONSerialization` writes an integer as its digits and a double as C `printf("%.17g")` does (17
significant digits correctly rounded, trailing zeros and a bare point dropped,
exponent form with a sign and at least two digits when the decimal exponent is
below -4 or at least 17): `1`, `0.5`, `0.10000000000000001`,
`1.0000000000000001e-05`, `10000000000000000`, `1e+17`. A non-finite double is
`null`. Rust writes the same tokens through ServingLib's `wire_json_to_string`
(the frame bytes are its output's `into_bytes()`), a serde_json formatter behind
`JSONRPCResponse::encoded` (the stdio and HTTP frames) and `v2::render`. The shared vector
`AriaMcpKit/Tests/Conformance/mcp_number_tokens_v1.json` pins the token for
each double; its tokens came from a Swift run. Object key order is not part of
the contract, except in the 200 bodies of the read snapshots (§ 13.1) and the
reply envelope (§ 2.2). Both ports write every object inside a reply's
`result` with its keys in UTF-8 byte order, at every depth: `{"B":2,"a":1}`,
and U+FF61 before U+1F600. Both ports sort in ServingLib: Swift ServingLib's
`JSONValue.encoded()` sorts each object's keys by their UTF-8 bytes, and Rust
holds a `result` as ServingLib's `JsonValue`, whose objects are key-sorted maps.
Rust converts an outbound result to
`JsonValue` with no depth bound, so a result or a community tool descriptor
nested past 127 levels goes out unchanged in both ports; the 127 bound below
applies to requests only. In that conversion an integer outside the `i64`
range becomes a double and is written as its `%.17g` token. Rust
`JsonValue::as_i64` reads a whole double only inside the `i64` range, so
`as_i64` of 2^63 is `None`, as Swift `integerValue` is `nil`.

A number in a request reads to the correctly rounded double in both ports.
Rust: serde_json with `float_roundtrip`. Swift: `JSONValue.parse` over
`JSONSerialization`, which returns a token of more significant digits than a
double carries as an `NSDecimalNumber`; `JSONValue` reads that through
`Double(String)` of its exact decimal, not `doubleValue`. Foundation keeps at
most 38 significant digits of such a token and refuses a long-mantissa token
whose exponent is outside its decimal range (about ±128), so a token that
differs from a rounding boundary only past digit 38 can read differently in
the two ports. BUG K-160 labels this 38-digit limit (a label only; no parser
or skip change is made by this text). The shared vector `LocusKit/Tests/Conformance/json_float_parse_v1.json`
pins the parse; `swiftRequestParseTruncated` marks such a row. A number past
the double range is refused in either sign by both ports (a JSON-RPC parse
error): serde_json refuses it, and Swift `JSONValue` refuses the -infinity
`JSONSerialization` returns for `-1e309`.

**Body encoding.** On stdio, the loopback HTTP JSON-RPC route and the
first-party lane, a request body is UTF-8 JSON text (RFC 8259 §8.1; the MCP
transports carry UTF-8). Both ports parse a request through ServingLib's
`JSONValue.parse` (Rust `JsonValue::parse`), on stdio and HTTP, which refuses a
body before parsing when its bytes are not valid UTF-8, contain a 0x00 byte
(UTF-16 and UTF-32 text always does), or start with a UTF-8 byte order mark
(`EF BB BF`): Swift throws `JSONValueError.notUTF8`, Rust returns
`JSONValueError::NotUtf8`. Each refusal is a JSON-RPC parse error (`-32700`,
null id; over HTTP, status 200 as for every parse error). The text after
`Parse error: ` is each port's own (Swift: `notUTF8`; Rust: serving-lib's
`body is not plain UTF-8`). The first-party lane answers its fixed
`Parse error`.

**Nesting depth.** Both ports accept a request whose deepest value sits inside
127 containers (arrays or objects) and refuse one with 128 or more as a
JSON-RPC parse error (`-32700`, null id). A container counts wherever it sits,
including under a key repeated in the same object. ServingLib's
`JSONValue.parse` (Rust `JsonValue::parse`) counts open containers in the raw
UTF-8 text, outside strings and honouring escapes, before the JSON parser
reads it, and refuses with `nestingTooDeep(deepestAccepted: 127)` (Rust
`JSONValueError::NestingTooDeep`); Swift `JSONValue.from` applies the same
bound to a value already parsed. A malformed request that also nests 128
containers deep may be refused for its depth rather than its syntax.
As for every parse error, the text after `Parse error: ` is each port's own
error text (Rust: serving-lib's `JSON nesting deeper than 127 levels`;
Swift: `nestingTooDeep(deepestAccepted: 127)`); the code, the null id and the
prefix are the shared contract. The first-party lane answers its fixed
`Parse error`, as for every other parse error.

**Output instants.** The six fields named below are written as UTC ISO 8601 at
whole-second precision, `YYYY-MM-DDTHH:MM:SSZ`, with no fraction. A stored
millisecond stamp is rounded down to the second: the fraction is dropped, and a
negative stamp rounds toward the earlier second, so -1 ms renders
`1969-12-31T23:59:59Z` and 1700000000123 renders `2023-11-14T22:13:20Z`. The six
fields are `event_time` and `sourceContext.sourceTimestamp` (fact rows),
`source_filed_at` and `source_event_time` (anchored fact rows), `written_at`
(journal entries) and `expires_at` (contradiction hunt and propose results). This
paragraph fixes the form of those six fields. Stored stamps and the caller-input
accept set (§ 16.1) are unchanged. The stored stamp behind each of those six
fields is read as milliseconds only; no magnitude test selects a seconds reading
(changelog 9.0.5). This clause covers those six fields only.

### 2.4 Stdio

Stdio uses one newline-delimited JSON-RPC frame per input and output line.
Protocol output uses stdout; diagnostics use stderr.

The stdio `serve` reads each line the same way in both ports (Swift `StdioServer.handleLine`, Rust
`runtime::serve_stdio`): it strips every carriage return at the end of the line, skips the line if nothing is left,
and otherwise answers it as a frame. A last line with no final newline is handled as a line by the same steps.

Carriage returns at the end of an input line belong to its line ending (ADR 0092). Every stdio reader of this surface
strips them from the line before it skips an empty line, in both ports: the stdio `serve`, the stdio proxy
(`mootx01 proxy`, SERVINGLIB_SPEC § 4 item 5), and moot-bridge's client reader (MOOT_BRIDGE_SPEC B-1). So a line
holding only carriage returns is dropped: it gets no reply, and the proxy does not forward it. A CRLF frame reads as its
LF form. A line holding only spaces or tabs is not empty: it is a frame, which `serve` answers and the proxy forwards
to the daemon, in both ports.

A last input line with no final newline is a frame, read by the same rules as any other line, for the stdio `serve`
and the stdio proxy (ADR 0104): `serve` answers it in both ports, and the proxy forwards it (MOOTX01_CLI_SPEC § 5.25,
SERVINGLIB_SPEC § 4 item 5).

### 2.5 Loopback HTTP

The resident transport accepts JSON-RPC POSTs on loopback. The default port is
4242 and the default request-body cap is 4 MiB. The Host and Origin guards are
ServingLib's (`isLoopbackHost` and `isOriginAllowed`; Rust
`host_guard_response` and `origin_guard_response`), applied in that order to
every request, on every method, before any route:

- A present Host that is not loopback (`127.0.0.1`, `localhost` or `[::1]`,
  with an optional port of one to five ASCII digits in 1-65535) is refused 421
  `{"error":"misdirected_request"}` before any body byte is read, on every
  method and on both lanes (the open lane and, in Swift, the first-party
  lane). After such a 421, when the request declared body bytes that were not
  read, the server shuts the write side of the connection and drains the body
  for at most 1 s, so the client reads the reply before any reset.
- A Host whose value has a leading LF or a trailing CR is refused by
  LoopbackHTTP's head parser: the connection closes with no reply, not 421.
- A head that carries a `Transfer-Encoding` line, whatever its value, is
  refused on the open lane, armed or dark, in both ports: the connection
  closes with no reply, as for the lane's other malformed heads. No moot HTTP
  server decodes a chunked body, so the line is never honoured (ADR 0264).
  Status: not built; today the open lane ignores the line and reads the body
  by `Content-Length` (Swift `HTTPServer+LegacyCollapsedRequest.swift`, Rust
  `head_lines` and `content_length`). The Swift first-party lane already
  refuses it (`StrictHTTPParser`).
- A present Origin that is not a loopback origin is refused 403
  `{"error":"forbidden_origin"}`. An Origin port is ASCII digits only. In
  Swift the first-party lane is refused 403 too, before the lane.
- In Rust the first-party path answers 404 `{"error":"not_found"}` after the
  two guards; the Rust port hosts no first-party lane.

The shed 503 (`{"error":"service_unavailable","retry_after":1}`,
`Retry-After: 1`) and the SSE-capacity 503
(`{"error":"sse_capacity_exceeded"}`, `Retry-After: 5`) are written through
ServingLib's `shedResponse()` and `capacityResponse()` (Rust `shed_response`
and `capacity_response`).

### 2.6 Stdio-to-HTTP proxy

`mootx01 proxy` adapts stdio frames to independent loopback POSTs through
ServingLib's bridge core (SERVINGLIB_SPEC § 4 item 5). The shared admission
surface is ServingLib's:

```swift
ServingLib.proxyMaxFrameBytes                                // 4 * 1024 * 1024
ServingLib.proxyDisposition(statusCode:bodyEmpty:isRequest:)
ServingLib.proxyRequestID(of:)
ServingLib.ProxyConcurrencyGate(maxConcurrent:)              // ProxyBridge's default is 16 in flight
```

### 2.7 Cloud-agent adapter

`mootx01-botLink` and `mootx01 botlink` provide the explicit one-shot path for
agents that cannot reach the user's loopback daemon. Subcommands are `ping`,
`list`, `call`, and `rpc`. Stdout is machine JSON. Exit codes are:

| Code | Meaning |
|---:|---|
| 0 | success |
| 1 | transport failure |
| 2 | tool returned `isError` |
| 64 | usage error or non-loopback `--http` |

When native `moot_*` tools are present, an agent uses them instead of botLink.

### 2.8 Reference-server command line

`aria-mcp` (Swift `apps/aria-mcp-server`, Rust `apps/aria-mcp-server/rust`)
takes three arguments and no others. Both ports parse the same table.

```
usage: aria-mcp [--db <name>|<dir>/<name>] [--in-memory]
```

| Invocation | Estate |
|---|---|
| `aria-mcp` | the catalog's active estate |
| `aria-mcp --db <name>` | the registered estate of that name |
| `aria-mcp --db <dir>/<name>` | the registered estate whose directory that path names; any other path attaches a transient estate at that directory, this process only |
| `aria-mcp --in-memory` | a fresh empty estate on the in-memory backend (record resolved for validation only) |
| `aria-mcp --help` / `-h` | prints the usage line to stdout, exit 0 |

`--in-memory` opens the catalog and resolves the record BEFORE the backend is
chosen, so a `--db` that names no registered estate and carries no path is
refused rather than ignored. What it then serves is a **fresh empty estate**
on the in-memory backend: the record's content is NOT loaded; the estate
starts with zero drawers. Nothing survives the process: no Ed25519
federation identity is minted and no charter drawers are seeded. The identical
rule governs `mootx01 serve --in-memory` in both ports.

A refused command line prints the reason and the usage line to stderr and
exits **1** in both ports. Four shapes are refused:

| Refusal | Reason |
|---|---|
| an unrecognised argument | `aria-mcp` has no other configuration on its command line |
| `--db` with no value | the estate would be unnamed |
| `--db` followed by a value beginning with `--` | the operator meant a flag and lost it to the value slot |
| a repeated `--db` | two estates named, neither unambiguously the one wanted |

`--frozen` and `--http`, which `mootx01 serve` accepts, are usage errors here.
The frozen posture reaches `aria-mcp` through `MOOTX01_FROZEN` and the HTTP
transport through `MOOTX01_HTTP_PORT`.

The frozen posture never writes to the estate (Spec § 7.3), so two frozen
starts are refused before the estate opens, exit **1**, stderr:

| Refusal | Host | Message |
|---|---|---|
| `MOOTX01_FROZEN=1` with `MOOTX01_HTTP_PORT` set, in a host that has not refused it first (neither `aria-mcp` nor `mootx01 serve` reaches this guard) | the kit's own guard in `aria_mcp::runtime::run` | `mootx01 fatal: MOOTX01_FROZEN=1 cannot be combined with MOOTX01_HTTP_PORT — the resident daemon runs background workers. Serve a frozen estate over stdio.` (printed by `aria_mcp::runtime::run`, which starts the line with the banner its host passes) |
| `--frozen` or `MOOTX01_FROZEN=1` with `--http` or `MOOTX01_HTTP_PORT` | `mootx01 serve`, Rust and Swift | `mootx01 serve fatal: --frozen / MOOTX01_FROZEN=1 cannot be combined with --http / MOOTX01_HTTP_PORT — the resident daemon runs background workers. Serve a frozen estate over stdio.` (refused in the host before the runtime starts, so the runtime's own refusal is never reached; the kit provides the line as Swift `EstatePosture.frozenHTTPRefusalLine(host:)` / Rust `EstatePosture::frozen_http_refusal_line`, passed the host's own name, the same bytes in both ports) |
| `MOOTX01_FROZEN=1` with a non-empty `MOOTX01_HTTP_PORT`, or with `--in-memory` | Swift `aria-mcp` and Rust `aria-mcp` | `ARIA_MCP fatal: frozen mode requires an existing estate over stdio.` (the same bytes in both ports: Swift `AriaMCPMain.frozenInMemoryOrHTTPRefusal(frozen:inMemory:httpPort:)`, Rust `frozen_in_memory_or_http_refusal` in `main`; checked before the catalog opens, exit 1) |
| `MOOTX01_FROZEN=1` on a PostgreSQL estate | Rust `aria-mcp` and Rust `mootx01 serve`; Swift `aria-mcp` (Swift `mootx01 serve` never opens PostgreSQL) | `ARIA_MCP fatal: frozen PostgreSQL open refused: a frozen serve never writes, and this open writes the estate's schema, manifest defaults and recall migrations before it serves` (Spec § 7.3; the same bytes in both ports: Rust `FROZEN_POSTGRES_OPEN_REFUSED`, Swift `AriaMCPMain.frozenPostgreSQLRefusal(frozen:backend:)`; the line never carries the connection string) |
| `MOOTX01_FROZEN=1` on a SQLite estate whose database file does not exist or is zero bytes, including a zero-byte file with a `-wal` sibling and an absent file whose directory does not exist | Rust | `frozen SQLite open requires an existing estate` (`FROZEN_SQLITE_FIRST_RUN_REFUSED`), before the file classification below |
| A SQLite estate path that GeniusLocusKit's `sqlite_file` classifier refuses (K-742): a symbolic link (whatever it points at), a directory, any other non-regular file, or a new estate at a path whose parent directory cannot be created or resolved, which includes a bare relative file name such as `estate.sqlite`, whose parent is the empty path (pass `./estate.sqlite` or an absolute path); frozen or not. Rust serve open, mount open and `new_sqlite` | Rust `aria-mcp` and Rust `mootx01 serve` | `aria-mcp: cannot open SQLite estate at "<path>": <the classifier's reason>`. Refused before anything is written. Spec § 7.3 |
| A SQLite estate whose file is a non-empty regular file, or, outside the frozen posture, a zero-length file with a non-empty `-wal` or `-journal` sibling, that has no PersistenceKit schema ledger (with or without the base table `_storagekit_audit`), or whose `glk_estate_format` stamp is absent, older, or newer than the current format; frozen or not. Rust serve open, mount open and `new_sqlite` | Rust `aria-mcp` and Rust `mootx01 serve`; Swift `aria-mcp` for the pre-ledger and no-stamp lines | No ledger and no `_storagekit_audit`: `aria-mcp: cannot open SQLite estate at "<path>": the database has no PersistenceKit schema ledger: it is not an estate, and aria-mcp never creates an estate over it` (the reason text of Swift `aria-mcp`'s `CreationRefusal.notAnEstate`). No ledger and `_storagekit_audit` present (PersistenceKit `Storage::audit_table_exists`, read through the admitted storage with no write), a pre-ledger estate: `aria-mcp: cannot open SQLite estate at "<path>": the estate predates the PersistenceKit schema ledger; run mootx01 upgrade with the estate stopped` (Swift `aria-mcp` prints the same line, `AriaMCPMain+PreLedgerRefusal.swift`); a failed read of that table is the admission failure below. Ledger with no stamp (including an empty ledger, which is what a failed first PersistenceKit migrate leaves): `aria-mcp: cannot open SQLite estate at "<path>": estate is initialized but carries no format stamp; run mootx01 upgrade with the estate stopped` (Swift `aria-mcp` prints the same line). Older stamp: `aria-mcp: cannot open SQLite estate at "<path>": estate format <found> requires migration to <current>; run mootx01 upgrade with the estate stopped` (for example, 1.17 to 1.19). Newer: `aria-mcp: cannot open SQLite estate at "<path>": estate format <found> is newer than this GLK <current> runtime`. Each is the open's error String: the stamp reasons are GLK's, carried whole after the path; the no-ledger, no-audit-table reason is the shared not-an-estate text. The refusal writes no stamp, runs no normalization or migration chain and records no parked error; the main file and its `-wal` keep their bytes. Two effects are SQLite's read, not a write by the check: a `-shm` (and an empty `-wal`) may appear beside a WAL file, and a hot `-journal` left by a crashed writer is rolled back. Spec § 7.3 |
| A SQLite estate that the request declares plaintext, whose file is ciphertext (encrypted, or not a database); frozen or not. Rust serve open, Rust mount open and Rust one-shot dream open | Rust `aria-mcp` and Rust `mootx01 serve` | `aria-mcp: cannot open SQLite estate at "<path>": the request declares a plaintext estate, but the file is not a plaintext SQLite database (encrypted, or not a database). A mount does not change the posture: if the file is encrypted, request the encrypted posture.` (P1, Spec § 7.3) |
| A SQLite estate that the request declares encrypted, whose file is a plaintext SQLite database with no install key (`db.key`) beside it; frozen or not. Rust serve open, Rust mount open and Rust one-shot dream open | Rust `aria-mcp` and Rust `mootx01 serve` | `aria-mcp: cannot open SQLite estate at "<path>": the request declares an encrypted estate, but the file is a plaintext SQLite database. A mount does not change the posture: request the plaintext posture the file has, or have the owner encrypt the estate with mootx01 upgrade.` (P2, Spec § 7.3) |
| A PostgreSQL database that holds tables but no PersistenceKit estate ledger; not frozen (a frozen open never connects). Rust serve open, mount open and `register_postgres` | Rust `aria-mcp` and Rust `mootx01 serve` | `aria-mcp: cannot open PostgreSQL estate at <redacted server>: the database has no PersistenceKit schema ledger: it is not an estate, and aria-mcp never creates an estate over it`, `<redacted server>` being the server's host, or `configured` (below). Refused before anything is written. Spec § 7.3 |
| The in-memory estate's open (admission) fails. `aria-mcp --in-memory` | `aria-mcp` (AriaMcpKit `open_inmemory_estate`) | `aria-mcp: cannot open the in-memory estate: <reason>`. An in-memory estate has no location, so the line names none |
| Default encoder provisioning fails for the in-memory estate | `aria-mcp` (AriaMcpKit `open_inmemory_estate`) | `aria-mcp: default encoder provisioning failed (in-memory): <reason>` |
| Semantic recall wiring fails for the in-memory estate | `aria-mcp` (AriaMcpKit `open_inmemory_estate`) | `aria-mcp: cannot wire semantic recall for the in-memory estate: <reason>`, the same shape as the PostgreSQL `cannot wire semantic recall for postgres:` line |

In every open refusal above, `<reason>` is the error's display text with no internal wiring prefix, never a debug
rendering, for the SQLite, PostgreSQL and in-memory backends alike. The rule covers the whole line: an error that a
kit builds into a reason (GeniusLocusKit's storage reasons included) shows each inner error by its display text, never
its debug rendering; and a `<path>` is written by EstateEncryption's display quoter (`quotedForDisplay` /
`quoted_for_display`, ESTATEENCRYPTION_SPEC § 7.1), which escapes the path, writes each `"` inside it as `\"` and
supplies the quotes the row shows, not Rust's debug form, so both ports print the same bytes and a path holding a
quote has one reading (ADR 0272, ADR 0277). Status: AriaMcpKit's change calls the escape and adds the quotes itself,
until it moves to the quoter. Status: the Rust SQLite rows still print the path in
Rust's debug form, and GeniusLocusKit's Rust storage reasons still embed debug text, until AriaMcpKit's and
GeniusLocusKit's fix-forwards are on develop. AriaMcpKit's change that moves the SQLite
and in-memory reasons from debug to display text, and adds the three in-memory lines, is not yet on develop.

The Rust open refusals are `EstateRegistry` errors: they are returned by
`new_postgres_with` / `register_postgres` and by `new_sqlite` / `new_sqlite_with`,
and the host prints them verbatim as its fatal startup
error. The not-an-estate, pre-ledger and format-stamp refusals of the SQLite row are returned by `new_sqlite`,
`new_sqlite_with` and `open_mount`, and by
`new_sqlite_for_maintenance_with_report_at` under the frozen posture. The non-frozen maintenance open skips this
admission check; the estate coordinator's current-format requirement still refuses an estate that is not at the
current format, and it runs no migration. These opens admit the
existing file with PersistenceKit's `SqliteStorage::admit`, which makes no journal-mode change and does not
checkpoint on close, and classify it with GeniusLocusKit's `classify_existing_sqlite` before anything writes
(`admit_existing_sqlite_estate`). An admission failure is
`aria-mcp: cannot open SQLite estate at "<path>": <PersistenceKit error>`. Admission reads an encrypted estate's
install key (`db.key`) and never creates it; a missing or unreadable key is refused, and PersistenceKit's text names
`mootx01 upgrade`, which restores it from the backup record. A refusal of the default
estate's open is printed by `run_mounted` and the serve exits with status 1
before any mount opens; a mount's refusal is printed by `run_mounted` in the
mount skip line (below), and the serve skips that mount and goes on (Spec § 11.7). The PostgreSQL error is the whole stderr line, `ARIA_MCP fatal: `
prefix included, so both ports print it byte for byte. Swift `aria-mcp`
refuses a frozen PostgreSQL record in `run()` before the PostgreSQL storage
is built, so no connection is attempted. The
Rust serve open (`ServerConfig::for_estate`) creates no estate directory and
does not refresh the estate manifest (`estate.json`) under the frozen posture,
so a refused frozen SQLite open leaves nothing behind and an admitted one
leaves the manifest as it found it.

**New estate (Rust, K-742).** The SQLite opens (serve open, mount
open, `new_sqlite`) classify the path with GeniusLocusKit's `sqlite_file`
classifier before anything writes but the parent directory, which an open outside
the frozen posture creates when it is missing (a frozen open creates nothing). A path where nothing is, or a zero-length
regular file with no non-empty `-wal` or `-journal` sibling, is a new estate,
created through GeniusLocusKit's `create_current_layout` (stamped current), not
the migration chain; a non-empty regular file is existing and is admitted and
classified (table above), and so, outside the frozen posture, does a zero-length file
with a non-empty `-wal` or `-journal` sibling; anything else is refused (table above). If another writer
stamps the database between the classification and the creation, the creation
is refused inside the open's wiring error with GeniusLocusKit's text
`estate format <found> is already stamped; only a new database takes the current layout`.
The PostgreSQL opens (serve open, mount open, `register_postgres`), after the
frozen refusal and before the store is built, classify the database on the same
connection string: a database with no user table in any schema is new and is created through
`create_current_layout`; one with tables but no estate ledger is refused (table
above); an initialized one has its stamp checked and is refused unless it is current, and the open runs no
migration chain: conversion runs only from `mootx01 upgrade`. A classification failure is
`aria-mcp: cannot open PostgreSQL estate at <redacted server>: <error>`. No open creates a layout for an
initialized estate with no stamp: it is refused with `estate is initialized but carries no format stamp; run
mootx01 upgrade with the estate stopped`. The SQLite serve, mount and `new_sqlite` opens refuse an existing file
that has a schema ledger and no stamp at the admission check, with that reason under the
`aria-mcp: cannot open SQLite estate at "<path>":` prefix.

**At-rest posture check.** The Rust serve open (`ServerConfig::for_estate`, the
`RuntimeEstate::Sqlite` arm, which carries the open config as the required
`encryption_config: EstateEncryptionConfig`, the requested at-rest posture being
its `EstateManifestEncryption::for_config`; the store then opens with that same
config, the one source of the open's encryption, so an `off()` request opens
under PersistenceKit's Off mode and a ciphertext file is refused there too)
the mount open (`EstateRegistry::open_mount`) and the
one-shot dream open (`run_one_dreaming_cycle_with_after_open`, § 14.2.1)
compare the requested at-rest posture, plaintext or encrypted, with the estate
file before anything else in the arm, frozen or not. The comparison is a read.
The file's 16-byte header is classed as absent (no file, or zero bytes),
plaintext SQLite, or ciphertext (encrypted, or not a database), and, for an
encrypted request on a plaintext SQLite file, the check notes whether anything is
at the sibling `db.key` path. The check is GeniusLocusKit's
`EstateOpenPosture::require_requested_posture`. It creates no directory, runs no
format check, opens no store and writes no `estate.json`. Under the frozen
posture it also runs before the frozen refusal of an absent file.

A plaintext request is admitted on an absent, zero-byte or plaintext SQLite
file, whether or not something is at `db.key`. An encrypted request is admitted
on a ciphertext file, on an absent or zero-byte file, and on a plaintext SQLite
file with `db.key` beside it. That last case is the encryption-pending state: the
estate opens as plaintext, and the host prints the notice `encryption pending: run
mootx01 upgrade`. The notice is printed by `mootx01 serve` and `aria-mcp`, not by
this kit. An `off` request is admitted on any file; its store loads no key and
refuses a file that is not plaintext.

Outside the frozen posture, an encrypted request on an absent or zero-byte file
with no `db.key` beside it first creates `db.key` there (PersistenceKit's
install-key creation, with the opening's install-key backup) and creates the new
file keyed with it. A plaintext request on an absent or zero-byte file with
`db.key` beside it opens with encryption off, creates a plaintext file and leaves
`db.key` untouched.

The file check refuses with one of the two posture refusals in the table above:
P1 for a plaintext request on a ciphertext file, and P2 for an encrypted request
on a plaintext SQLite file with no `db.key` beside it. The same step then holds a
readable `estate.json` declaration against the file (GeniusLocusKit
`EstateOpenPosture::refresh_encryption`) and refuses a contradiction with
GeniusLocusKit's posture-mismatch text under the same prefix. The posture refusal
is the open's error String. `open_mount` and the serve open return it. On the
serve open `run_mounted` prints it and exits with status 1; on a mount's open it
prints it in the mount's skip line and serves on without that mount (Spec § 11.7).
The one-shot dream returns it as `DreamRunError::EstateOpen`.

**Order.** The posture refusal wins over the not-an-estate, pre-ledger and format-stamp
refusals in the row above. A file that contradicts the request and also has no ledger, no stamp, or an older
one, gets the posture refusal and never a format-stamp refusal. The
check is a header read with no connection and no write, and a caller whose
request is refused for contradicting the file must learn that its request was
wrong, rather than be sent to `mootx01 upgrade`.

**Manifest.** Only the serve open writes `estate.json`, and only when that open
created the database, no `estate.json` exists and the posture is not frozen. It
writes through GeniusLocusKit's `refresh_current_manifest`, recording the posture
of the configuration the store opened with (`off` records off). In the encryption-pending state (a plaintext SQLite file
with `db.key` beside it) the open writes nothing: `estate.json`, present or
absent, is left as it is, whatever the request declares (ADR 0307). No open writes an existing estate's
`estate.json`, and a mount open writes none. The serve and mount opens rerun the
posture check after the store has opened, frozen or not. A mismatch, such as a
concurrent `mootx01 upgrade`, returns the matching refusal, leaves `estate.json`
unwritten, and on a mount closes the open again before the refusal is returned.

**Port.** Rust only. The Swift zone has no open of a SQLite estate: `EstateMount`
and `ToolDispatcher.registering(_:)` take an already-open handle, and no
manifest refresh runs in zone Swift. The Swift opens are the host lanes', and
each host reads the posture from the file before it opens (§ 17).

A PostgreSQL open error from the Rust host never carries the connection string or any form of its password: as written, percent-decoded or percent-encoded, whether the password is URL userinfo, a URL query `password`, or a key=value `password`. The message identifies the server by its host, or by `configured` when the string is not a `postgres://` or `postgresql://` URL, names more than one `@`, or has no readable host (`redact_postgres_url`).

**Mount skip line.** The resident serve opens its mounts one by one (Spec § 11.7). A mount that fails its own checks is not served: one line
goes to stderr, the serve continues with the default estate and the other
mounts, and the process exit does not change. The line is one format literal
per port (Rust `mount_skip_line`, called by `run_mounted`; Swift `MountSkipLogLine.text`, which `MountSkip.message` returns):

```
mootx01 serve: mount '<name>' skipped: <message><action>.
```

Both ports write the prefix `mootx01 serve: ` as a literal, not the host's
banner: `mootx01 serve` is the only host that passes mounts.

| Field | Rust `run_mounted` | Swift `AriaResident.runResidentDaemon` |
|---|---|---|
| `<name>` | `MountProvenance::Recorded { name }`: the recorded name. `MountProvenance::CommandLine { argument, position }`: `#<position> <masked>`, the argument's 1-based position among the command line's `--mount` arguments, a space, then the argument with any connection-string password replaced by `***` (`command_line_mount_text`, over `redact_connection_password`). `MountProvenance::RecordedAndCommandLine { name, argument, position }` (recorded in the catalog's mount list and also named by `--mount <argument>` on this command line): the recorded name, unredacted | `.recorded(name:)`: the recorded name. `.commandLine(argument:position:)`: `#<position> <masked>`, the argument's password replaced the same way (`commandLineArgument`, over `redactConnectionPassword`). `.recordedAndCommandLine(name:argument:position:)`: the recorded name, unredacted. No provenance (`nil`): the estate UUID, lowercase |
| `<action>` | recorded: `` ; run `mootx01 db unmount <name>` ``. Command line: `` ; remove `--mount <name>` from the command ``, `<name>` being the `#<position> <masked>` text. Recorded and command line: `` ; run `mootx01 db unmount <name>` and remove `--mount #<position> <masked>` from the command ``, `<masked>` the argument with its password replaced the same way | recorded: `` ; run `mootx01 db unmount <name>` ``. Command line: `` ; remove `--mount <name>` from the command ``, `<name>` being the `#<position> <masked>` text. Recorded and command line: `` ; run `mootx01 db unmount <name>` and remove `--mount #<position> <masked>` from the command ``. No provenance: empty |

Wherever the line shows a `--mount` argument it shows it as `#<position> <masked>`.
The position is the 1-based index of that `--mount` among the command line's
`--mount` arguments. The host supplies it with the provenance and the kit does
not validate it (Rust `position: usize`, Swift `position: Int`); it is there
because the redaction keeps only the text through the first marker, so two
arguments can mask to the same text (`host=a password=x` and `host=b` both
become `host=***`), and the position says which one to remove (ruling Designer
#3611, which also accepts that first-marker over-masking as the safe side). For
example, a command-line mount given as the second `--mount` and a recorded mount
`delta` also given as the fourth:

```
mootx01 serve: mount '#2 host=***' skipped: <message>; remove `--mount #2 host=***` from the command.
mootx01 serve: mount 'delta' skipped: <message>; run `mootx01 db unmount delta` and remove `--mount #4 host=***` from the command.
```

The line always ends with `.`. The password redaction is one rule in both ports
(Rust `redact_connection_password`, Swift `AriaResident.redactConnectionPassword`):

- Find the earliest `=` or `://` in the text (the two cannot start at the same
  character, so the earlier is unambiguous). Swift scans Unicode scalars;
  Rust searches for the ASCII markers in UTF-8 text. Both find a marker even
  when a following combining mark joins it into one grapheme cluster.
- With neither marker the text is unchanged: a plain catalog name is shown as
  given.
- Otherwise the text is kept up to and including that marker and `***` is
  appended in place of everything after it, always, even when nothing follows
  the marker (`password=` becomes `password=***`).

The guarantee is that nothing after the first `=` or `://` survives. A libpq
connection string can carry a password only after one of the two markers: in
keyword form it is a key's value, after that key's `=` (`password`,
`sslpassword` or any other key), and in URL form (`postgres://`,
`postgresql://`, `jdbc:postgresql://`, any scheme) it is in the userinfo or the
query after the `://`. Every such place lies past the first marker, so no
fragment of a password survives, whatever quoting, escaping, whitespace or
percent-encoding the parser would apply to it. Over-masking is accepted: the
host, the database, every other key and any path after the first marker are
masked with the password (`host=h password=x` becomes `host=***`,
`postgres://u:pw@h/db` becomes `postgres://***`, `/tmp/password=secret` becomes
`/tmp/password=***`). Both ports pass the same numbered vectors. A recorded name
is not redacted. An orphaned mount (MOOTX01_CLI_SPEC § 5.20)
never reaches the kit: the host refuses it with the orphan guard's text and no
unmount action, because `db unmount` cannot clear it.

| `<message>` | Rust | Swift |
|---|---|---|
| `the estate directory <dir> is already served; an estate is served once` | the mount's SQLite directory, compared after symlinks are resolved (a directory that cannot be resolved compares as given), is the default's or an earlier mount's; `<dir>` is the mount's directory as its record names it. Checked first, before the database file and before the mount opens, so a symlinked directory is reported as a directory repeat | n/a (Swift opens no SQLite estate in this kit) |
| `the estate file <mount dir>/estate.sqlite is already served; an estate is served once` | the mount's `estate.sqlite` is the default's or an earlier mount's file by identity: the same canonical path or, on Unix, the same device and inode (`st_dev`, `st_ino`); a match on either counts. On Windows only the canonical path is compared, so a hard link is not caught there. A file that does not exist yet has no identity and is not compared. The path named is the mount's own. Checked after the directory and before the mount opens; a detected file repeat is skipped without opening it | n/a |
| the open's error String, verbatim | the mount's open failed: the posture refusals (P1, P2 or a declaration mismatch), the file classifier's refusal and the not-an-estate, pre-ledger and format-stamp refusals above, a PostgreSQL database that is not an estate, the frozen first run, the manifest check before the open (below), the store, admission, wiring, the manifest refresh, an unreachable PostgreSQL server (its error already carries no password, see above). A repeated estate UUID in a different file is refused by the coordinator at admission, inside the open: `estate <uuid> is already served; an estate is served once`, as part of the open's error. Open defect (§ 17): that refused mount's `estate.sqlite` changes before the refusal. Open defect (§ 17): an open that fails after the store is created can leave the files it created | n/a (the host app opens Swift mounts) |
| `estate <uuid> is already served; an estate is served once` | (the coordinator's text, inside the open error above) | `admitMounts`: the mount's estate is the default's (`defaultEstate`) or an earlier admitted mount's (`repeatsMount`); `<uuid>` lowercase |

**Platform log.** Each skipped mount is also handed to a reporter when one is
installed or given, once per skipped mount in mount order, after its line is on
stderr, and never for a fatal refusal: Swift's reporter gets the skip line
exactly as stderr carries it, Rust's a `MountSkipReport` whose `line` is that
line (§ 14.2.1). Swift given none writes the line to the unified log itself:

| | Rust | Swift |
|---|---|---|
| Reporter | the process-wide `fn(&MountSkipReport)` installed with `install_mount_skip_reporter`; none installed, no call. The report carries `line` (the skip line, unchanged), `estate_uuid` (the served estate whose directory or file the mount repeats, which is the mount's own; `None` for an open failure), `marker` (the spec's `marker.path`, never written; `None` without one) and `reason`, a `MountSkipReason`, one per Rust `<message>` row above: `ServedDirectory`, `ServedFile`, `OpenFailed` | the `mountSkipReporter:` parameter of `runResidentDaemon`, given the line (`String`) |
| Default | none | `Logging.osLog.warning`, the mount and its action marked `privacy: .private`, the reason marked `privacy: .public` |
| Redaction | the kit redacts no paths; `line` and `marker` are private (the mount, its action, paths, the open's error text), `reason` and `estate_uuid` public (no path, no mount); a reporter that writes a platform log logs at Warning and keeps the private parts private or redacted; a consuming host MUST install such a reporter, and the kit installs none | the kit redacts no paths; the default marks the mount and its action private, which is not redaction; a consuming host that writes paths to a platform log its own way supplies a Warning-level reporter |

A skipped mount gets no host, writes no pid marker, prints no encoder placement
line and is not listed by `GET /api/admin/estates`. Swift does not close a
skipped mount's handle, because it is the handle of the estate it repeats.

**Manifest check before the mount open (Rust).**
`EstateRegistry::open_mount` refuses a SQLite mount whose `estate.json` the
manifest refresh would refuse, after the at-rest posture check and before the
open creates the estate directory, the database or an identity key
(`require_refreshable_manifest`). The check reads the manifest and writes nothing. It
is the one check `refresh_sqlite_manifest` also runs, so both share its branches: under the frozen posture nothing
is checked, because the refresh does not read the manifest there; in the
encryption-pending state with no readable declaration it is read with GeniusLocusKit
`EstateOpenPosture::manifest_encryption_of`; otherwise a present `estate.json`
is read with GeniusLocusKit `EstateCatalog::read_manifest`, and an absent one is
a first run and passes. The refusal is the text `require_refreshable_manifest` returns to both
callers, and is the skip line's `<message>`:

```
aria-mcp: estate manifest at "<path>" could not be read: <error>
aria-mcp: estate manifest at "<path>" could not be written: <error>
```

`<path>` is the mount's `estate.json`, quoted and escaped by EstateEncryption's
display quoter (`quotedForDisplay` / `quoted_for_display`), as the open-refusal
paths are; `<error>` is GeniusLocusKit's error text, by its display text. The
first line is the encryption-pending branch's, the second the other's. A
manifest that names another estate, for example, reads:

```
aria-mcp: estate manifest at "<dir>/estate.json" could not be written: estate manifest at <dir>/estate.json is unreadable: names estate 'other' but the directory is 'beta'
```

The same holds for every warning the open path prints, the SQLite geometry
warning among them: it is display text, never a debug rendering, and a path in
it goes through the display quoter (ADR 0282). Status: Rust prints these paths
unquoted and the geometry warning in its debug form
(`require_refreshable_manifest.rs`, `refresh_sqlite_manifest.rs`,
`open_sqlite_estate.rs`) until AriaMcpKit's fix-forward is on develop.

A mount refused here leaves its directory as it was. The default estate's open
runs no such check. Open defect (§ 17): a mount open that fails after the store
is created (the store open, the estate-UUID read-back, coordinator admission,
which on a federating open can mint an identity key, the semantic wiring, the
refresh's posture recheck or its write) closes the estate again but can leave
the files it created, the estate directory `sqlite_estate_path` creates among
them. Swift opens no mount in this kit (the host app does), so it has no such
check.

Three refusals concern the whole serve and stay fatal. Rust refuses before any
estate opens: it prints `<banner> fatal: <reason>` and exits **1**. Swift
refuses before any host starts: `runResidentDaemon` receives the default estate
and the mounts already opened by the host app, throws, closes none of them, and
the caller decides the exit. The refusals: mounts on the stdio
transport (`mounted estates need the resident HTTP transport (MOOTX01_HTTP_PORT); a stdio serve runs no estate hosts`),
mounts under the frozen posture (`mounted estates cannot be served under MOOTX01_FROZEN=1: each mount runs background workers, and a frozen serve never writes`;
Swift `EstateHostError.mountsRefusedFrozen`), and, in Swift, mounts when the
posture cannot be read (`EstateHostError.mountsRefusedNoPosture`). A default
estate whose open fails still exits **1** with its open error.

## 3. Common tool contract

### 3.1 Call shape

```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "method": "tools/call",
  "params": {
    "name": "moot_memory_search",
    "arguments": {
      "query": "example"
    }
  }
}
```

### 3.2 Common arguments

| Argument | Type | Default | Contract |
|---|---|---|---|
| `estate_id` | UUID string | the served estate | Names the served estate; any other estate is refused by the v2 gates (for example `Sources/AriaMCP/AriaV2GeniusLocusRecallLensAuthority+Execute.swift:15-17`, `Sources/AriaMCP/AriaV2GeniusLocusKnowledgeJournalBackend.swift:15-19`, `rust/src/v2/estate_memory/estate_v2_memory_service_impl.rs:24-30`; Spec §7.1) |
| `teachme` | boolean | `false` | Return the tool guide instead of executing (open defect: see below) |

Interface tools expose `teachme` where their surface permits it. Open defect,
both ports: no v2 input schema declares `teachme` and no dispatch step
intercepts it (`rust/src/surface.rs` and `rust/src/surface/` name no `teachme`), so every selected operation refuses
it as an undeclared key, and no static guide exists (§15.1, §17).

`estate_id` is declared in the input schema of 79 of the 93 selected
operations. It is absent from `moot_help`, `moot_federated_recall`,
`moot_vault_job`, `moot_vault_status`, and the status and set operations of
monitoring, recall effort, candidate pick, the Jev judge and the fact quality
level. An operation that does not declare it refuses it as an unknown key.

#### Global modifiers

Global modifiers are arguments stripped at the ARIA door before any operation
decodes its own arguments. They are absent from every per-tool input schema and
from per-operation help text. The full grammar and current modifier list is in
the `moot_help` directory response under the `global_modifiers` key, and the
session orientation payload (`moot_estate_status`) names each modifier.

**`mode`**: advisory session modifier. Accepted on any call. Grammar:
`mode:"Name"` sets the mode; `mode:"Name=Variant"` sets mode and variant; a
bare name (`mode:"Name"`) clears any prior variant for that mode; the last
declaration on a call wins. Fail-open: an unknown mode name or variant is
silently ignored and does not clobber existing sticky state.

**`chest_diversity`**: per-call recall modifier (ADR-027 D3). Accepted on
any call, acted on by the recall operations (`moot_memory_search` and the
precise, shaped, vague, connected and distilled recalls) and ignored
elsewhere. Values `"on"` and `"off"`; any other value is ignored. Overrides
the estate preference `chest_recall_diversity` for that call only: the MMR
rerank treats two candidates in the same chest as one topic (`on`) or uses
the shingle term alone (`off`). One query, one list; the benchmark measures
its two arms as two calls.

**`start_date`, `end_date`**: the event-time window (ruling 2026-09-28).
Universal front-door arguments, accepted on any call and stripped at the
door like `mode`, `report_withheld` and `chest_diversity`; absent from every
operation input schema and documented once here. Each is an ISO-8601 date
(`YYYY-MM-DD`, covering the whole UTC day: a start bound is `00:00:00`, an
end bound `23:59:59.999`) or an instant (accept set, §16.1: `YYYY-MM-DDTHH:MM:SS`, fixed-width fields, optional fraction, then `Z`, `+hh:mm`, `+hhmm` or `+hh`); any other spelling, including a day the month does
not have, is malformed; both bounds are inclusive
and either may be given alone. Time is a filter, never a weight. Acted on by
the row-returning operations: `moot_memory_search`, every `moot_recall_*`
verb, `moot_memory_recall_transcript`, `moot_memory_list`,
`moot_fact_search`, `moot_fact_timeline`, and the partial-cue, precedence,
successors, moment, free-association and constellation lenses. On search,
the recall verbs, the list verb and partial cue the window is ANDed into
the frame as `eventAfter` / `eventBefore` before the fetch, so a row whose
event time falls outside it is never a candidate; on the successors,
free-association and constellation lenses, whose walks have no frame, it is
applied at hydration and a row outside it is dropped (an emptied
constellation community is dropped with its members); moment and precedence
narrow their own `windowStart` / `windowEnd` to the overlap and refuse when
there is none. A fact's event time is the time `moot_file_fact` recorded
for it (its `event_time` row field). A canonical fact query (`moot_fact_search`
or `moot_fact_timeline` with canonical arguments such as `source_states` or
`predicates`) carries the window into the LocusKit `FactQuery`
(`eventAfter` / `eventBefore`), which applies it before paging and binds it
into the cursor, so every page holds only facts inside the window and a
cursor does not page a different window. The list window is fixed at the first
page: a resumed page reads the same rows. A malformed or inverted bound is an
`invalid_argument` error (path `start_date` or `end_date`) on those
operations, as an `isError: true` result with code `invalid_argument`, not
retryable, in both ports. The shared refusal fixture
(`Tests/Conformance/aria_v2_refusal_meta_parity.json`, § 16.1) pins that form
for `moot_recall_precise`, `moot_recall_composed`, `moot_lens_moment` and
`moot_fact_search`. Writes, status, help, dreaming, reindex, federated recall and the
synthesis lenses ignore both.

*Owner operations* (operations that declare their own `mode` argument in their
input schema) are excluded from door stripping; for those operations, `mode`
belongs to the operation and is passed through untouched. Membership is read
at runtime from the catalog input schema (not a hand-coded list), so a future
operation that declares `mode` is automatically excluded.

Identifiers that name LocusKit or GeniusLocusKit rows resolve through
LocusKit's shared id lookup in both ports (LOCUSKIT_SPEC § ID binding). UUID
references match either stored letter case, including mutation targets,
tunnel endpoints, fact sources and successor drawers; non-UUID text ids match
as given only. A UUID argument is accepted in its hyphenated 8-4-4-4-12 form,
in either letter case. The simple (32-digit), braced and urn spellings are
refused with the shared decoder's `must be a UUID` error. A mutation passes
the admitted drawer's stored id text to the lower, and a new tunnel endpoint or fact-source reference records that stored
spelling. Reads do not rewrite existing ids. UUIDs in replies remain lowercase
hyphenated text. Native integrations use LocusKit's `LocusID` /
`locus_kit::id_binding`; the source migration is in § 15.1 and § 15.2.

### 3.3 Optional arguments

Optional primitive keys use omit-to-default. Unless a tool row says otherwise,
present JSON `null` is invalid for values such as `estate_id`, `teachme`,
`filter`, `limit`, `scoring`, `ordering`, `sensitivity`, `exportability`,
`kind`, `impatient`, and `agent`.

### 3.4 Server-owned fields

The server owns infrastructure values including storage lattice plumbing,
embedding model identity, actor identity, and capture channel. Client schemas
expose subject-matter fields and only those infrastructure selectors explicitly
listed by a tool.

### 3.5 Tool result shape

```json
{
  "content": [
    { "type": "text", "text": "..." }
  ],
  "isError": false
}
```

Recall tools that declare `outputSchema` also include `structuredContent`
(§11.10). Every selected v2 operation declares an `outputSchema` and
`annotations` (`readOnlyHint`, `destructiveHint`, `openWorldHint`) in
`tools/list`; a result carrying `structuredContent` matches that schema.

**Write replies, both ports.** A write's success `data` and text carry
only what the server minted, chose or counted; no argument value appears in
any text block, in `structuredContent` only the join keys an operation names
echo the caller's values (`moot_migration_confirm`
`discard_outcomes[].branch_id`; `moot_migration_run` `rankings[].plan_name`
and `disqualified[].plan_name`; on a `moot_reclassify_fdc` scorer apply,
`changes[].id`, each row's unique join key, with no `result_id` or
`source_revision_digest`; dry-run rows keep both, as the server's
suggestion list (the first 25 rows;
`changes_omitted` counts the rest)),
and no write reply names the estate. A key marked *if omitted* is present only when the caller omitted the
argument it stands for, and holds the value the server applied. Each write
op's entry states its `data` keys and text; the shared vector
`Tests/Conformance/aria_v2_write_confirmation_vectors.json` pins them per
case, and each op's `outputSchema` declares exactly those keys
(`additionalProperties: false`; a key that is not always present is not
`required`). The envelope and `meta` are as for any tool.

## 4. Tool surface and provenance

### 4.1 Projected tool

```swift
public enum ToolProvenance: Sendable, Equatable {
    case interface
    case federation
    case recipe
    case vault
    case community
    case product
}

public struct ProjectedTool: Sendable, Equatable {
    public let name: String
    public let description: String
    public let inputSchema: JSONValue
    public let provenance: ToolProvenance
    public let outputSchema: JSONValue?
    public let annotations: JSONValue?
    public init(name: String, description: String, inputSchema: JSONValue,
                provenance: ToolProvenance, outputSchema: JSONValue? = nil,
                annotations: JSONValue? = nil)
}

public enum ToolProjection {
    public static let toolNamePrefix: String  // "moot_"
    public static func vaultEnabled(environment: [String: String]) -> Bool
    public static var vaultEnabled: Bool
    public static func memoryToolEnabled(environment: [String: String]) -> Bool
    public static var memoryToolEnabled: Bool
    public static func subjectRiderEnabled(environment: [String: String]) -> Bool
    public static var subjectRiderEnabled: Bool
    public static func tools() -> [ProjectedTool]
    public static func tools(environment: [String: String]) -> [ProjectedTool]
}
```

`tools(environment:)` returns the projected tools of the v2 selected catalog
(`AriaV2SelectedCatalog.cachedProjectedTools(vaultEnabled:)`, built once per
vault flag) and appends the opt-in
`memory` adapter when `MOOTX01_MEMORY_TOOL=1`. The authenticated first-party
HTTP lane (Swift only) lists its `.community` and `.product` tools instead of
the public catalog; the public lane never lists them. The Rust dispatcher's
authenticated entry (`Dispatcher::handle_authenticated`, § 14.1) lists the 28
stable first-party provider tools, then its community handler's tools; no lane
in this kit calls it, and a host's manager lane reaches it through
`run_mounted_with`'s `on_dispatcher` hook, which hands the host the
dispatcher and the serve's `ManagerLaneCapability` (§ 14.1).

### 4.2 Provenance buckets

The provenance is not written to the wire. Every operation the v2 selected
catalog registers carries `.interface` (the descriptor default; the catalog
passes no other value), so the families below are a reading aid, not separate
provenance values on the public surface:

| Family | Contents |
|---|---|
| interface | Core memory, connection, fact, journal, estate, maintenance, monitoring, and dataset tools |
| federation | `moot_federated_recall` |
| recipe | Cognition recipes and the 23 `moot_lens_*` tools |
| vault | Vault export, import, status, reconcile, and job tools |

`MOOTX01_MEMORY_TOOL=1` adds the opt-in Anthropic `memory_20250818`
compatibility tool. Vault-off mode hides the vault tools and local-file import
surfaces identified by the generated projection. Under a frozen serve
(§ 12.2) `memory` answers `view` only. The tool's schema is Anthropic's and
carries no sensitivity argument, so a live sensitivity grant never changes the
tier it files: `create` files `normal`, `str_replace` and `insert` keep the
source file's tier, and `rename` keeps it too, with or without a live grant.
Every reply is Anthropic's text exactly.
A file filed restricted or secret is outside the tool's no-grant read
posture (the visibility rule below in this § 4.2 Provenance buckets entry, and
SPEC § 12.4: `view` reports it absent) until read through a grant-aware tool
such as `moot_memory_get`. Both ports.

The `memory` tool is outside the v2 selected catalog: it moves no catalog count
and not the capability digest. Everything below holds in both ports.

**Visibility.** The tool sees a drawer in its `memories` wing only when the
drawer is not tombstoned, its raw lifecycle state is 0 to 3 (active 0, pending
1, contested 2, accepted 3), and its adjective sensitivity is `normal` or
`elevated` (SPEC § 12.4). A superseded drawer (16), every other lifecycle
state, and a `restricted` or `secret` drawer are hidden: `view` and the
directory listings omit them, and every command treats their path as absent.

**Arguments.** The input schema declares every argument below; only `command`
is required. It also declares `estateID` (optional, every command), the argument
every direct tool declares; the tool serves the default estate only. Both ports
resolve `estateID` once per call, through the estate resolver every direct tool
shares (SPEC § 7.1): an `estateID` that names another estate is refused with
that resolver's `-32602` (invalid params) error object and its existing text
(for an id the server does not know, `Unknown estateID: <estateID>`), and
nothing is read or written. A present `estateID` that is not a JSON string (a
number, a boolean, an object, an array or `null`) is refused with the same
resolver's bare `-32602` (invalid params) error object, message
`estateID must be a UUID string; omit it to use the default estate` (no
trailing period) and no `data` member. The refusal comes before any UUID parse
or estate lookup. An absent `estateID` still means the default estate; a present
`null` is not absence. This bare resolver refusal is not the adapter's structured
argument error (`error.data` with `invalid_argument`, under *Wrong types* below),
which covers the arguments listed there and not `estateID`. Each command reads
only the arguments in its row:

| `command` | Arguments | Reply on success (`isError: false`) |
|---|---|---|
| `view` | `path`; `view_range` (optional) | A directory listing (`Here're the files and directories up to 2 levels deep in <path>, excluding hidden items and node_modules:` and one line per entry) for `/memories`, `/memories/` or a directory, else `Here's the content of <path> with line numbers:` then each line as a right-aligned six-column line number, a tab and the line |
| `create` | `path`, `file_text` | `File created successfully at: <path>` |
| `str_replace` | `path`, `old_str`, `new_str` (optional; absent means `""`, which deletes `old_str`) | `The memory file has been edited.` |
| `insert` | `path`, `insert_line` (integer; insert after that line, 0 is the beginning), `insert_text` | `The file <path> has been edited.` |
| `delete` | `path` (a file, or a directory, which deletes every file under it) | `Successfully deleted <path>` |
| `rename` | `old_path`, `new_path` | `Successfully renamed <old_path> to <new_path>` |

**Refusals.** Every refusal the runner makes once a call reaches it
is an MCP tool result with `isError: true` whose text is the refusal; the texts
are fixed and the same in both ports.
Successes, including directory listings, are `isError: false`. A path that fails
the path guard (below), an argument present with the wrong JSON type (the
wrong-type rule below) and an `estateID` that names another estate (above) are
not refusals of the runner: they are JSON-RPC errors with code `-32602`. A
storage failure while the runner reads the wing, files or withdraws is an
unexpected runner failure (SPEC § 7.3): an `isError: true` result with one of
the three fixed texts at the end of the table, the same in both ports; the
underlying error is written to stderr and never into the reply.

| Situation | Text |
|---|---|
| The tool is off | ``memory tool is disabled; run `mootx01 enable memory-tool` to activate it`` |
| `command` absent or not a string | `Error: missing or invalid 'command' parameter` |
| `command` unknown | `Error: unknown command <command>` |
| `view`: no visible file or directory at `path` | `The path <path> does not exist. Please provide a valid path.` |
| `view`: the file, after any `view_range` slice, has more than 999,999 lines | `File <path> exceeds maximum line limit of 999,999 lines.` |
| `view`: `view_range` has two parts or elements and one is not an integer | ``Error: Invalid `view_range` parameter: elements must be integers`` |
| `create`: `file_text` absent | `Error: missing 'file_text' parameter` |
| `create`, `str_replace`, `insert`: the resulting content exceeds 102,400 bytes | `Error: File content exceeds maximum size of 102400 bytes` |
| `create`, `str_replace`: the resulting content is empty | `Error: File content cannot be empty` |
| `create`: a visible file exists at `path` | `Error: File <path> already exists` |
| `str_replace`: `old_str` absent | `Error: missing 'old_str' parameter` |
| `str_replace`: no visible file at `path` | `Error: The path <path> does not exist. Please provide a valid path.` |
| `str_replace`: `old_str` does not occur | ``No replacement was performed, old_str `<old_str>` did not appear verbatim in <path>.`` |
| `str_replace`: `old_str` occurs more than once | ``No replacement was performed. Multiple occurrences of old_str `<old_str>` in lines: <line numbers, comma-and-space separated>. Please ensure it is unique`` |
| `insert`: `insert_line` absent | `Error: missing 'insert_line' parameter` |
| `insert`: `insert_text` absent | `Error: missing 'insert_text' parameter` |
| `insert`: no visible file at `path` | `Error: The path <path> does not exist` |
| `insert`: `insert_line` below 0 or above the line count | ``Error: Invalid `insert_line` parameter: <insert_line>. It should be within the range of lines of the file: [0, <line count>]`` |
| `delete`: `path` is `/memories` or `/memories/` | `Error: Cannot delete the memory root directory` |
| `delete`: no visible file or directory at `path` | `Error: The path <path> does not exist` |
| `rename`: `old_path` is `/memories` | `Error: Cannot rename the memory root directory` |
| `rename`: no visible file at `old_path` | `Error: The path <old_path> does not exist` |
| `rename`: a visible file exists at `new_path` | `Error: The destination <new_path> already exists` |
| Any command: a storage failure while reading the `memories` wing | `Error: storage failure while reading the memories wing` |
| `create`, `str_replace`, `insert`, `delete` on a quiesced or draining estate: the existence read is refused, both ports | `Error: storage failure while reading the memories wing` |
| `create`, `str_replace`, `insert`, `rename`: a storage failure while filing a drawer | `Error: storage failure while filing <path>` |
| `str_replace`, `insert`, `rename`, `delete`: a storage failure while withdrawing a drawer | `Error: storage failure while withdrawing <path>` |

In the two storage-failure texts that name a path, `<path>` is the path whose
drawer that step was filing or withdrawing: `path` for an edit, `new_path` when
a `rename` files and `old_path` when it withdraws, and for a directory `delete`
the file under it being withdrawn.

The frozen-serve refusal of a non-`view` command (§ 12.2) is
`isError: true` too; it fires before the runner.

**Size cap.** A file holds at most 100 KB: 102,400 bytes. `create`, `str_replace`
and `insert` measure the UTF-8 byte length of the content they would store:
`file_text` for `create`, the content after the replacement for `str_replace`,
the content after the insertion for `insert`.
More than 102,400 bytes is refused with the text above; exactly 102,400 is
accepted. A refused write stores nothing: the existing file and its content are
unchanged and no drawer is added. `str_replace` and `insert` check the cap after
their other refusals and before anything is written. `rename` copies content
unchanged and is not checked.

**Empty content.** A memory file is never empty. A `create` whose
`file_text` is `""`, and a `str_replace` whose result is `""`, are refused with
`Error: File content cannot be empty` and nothing is written. The check runs at
the size cap's point in the order: for `create`, after `file_text`'s type and
presence; for `str_replace`, once the replacement is computed. `insert` always
adds at least one line, so it never yields empty content.

**Path rule.** `path`, `old_path` and `new_path` pass one guard, whose failures
are JSON-RPC errors with code `-32602` (invalid params), not tool results. The
checks run in this order and the first failure answers:

1. The argument is absent or not a string.
2. The path contains `%2e` or `%2f`, in any letter case.
3. The path contains `..`.
4. The path is neither `/memories` nor begins with `/memories/`.
5. A non-empty `/`-separated segment begins with `.` (a hidden component).

Every failure carries the shared argument-decoder shape, the same in both ports:
`error.message` is the message below, and `error.data` is
`{"code": "invalid_argument", "path": "$.<argument>", "message": <message>}`
plus `"correction": <correction>` where the table gives one; checks 2 to 5
carry no `correction` key.

| Check | Message | Correction |
|---|---|---|
| 1, absent | `Missing required argument '<argument>'.` | `Provide a non-null value for <argument>.` |
| 1, present but not a string (`null` included) | `Argument '<argument>' must be a string.` | `Provide <argument> as a string.` |
| 2 | `URL-encoded traversal in path: <path>` | none |
| 3 | `Path traversal detected: <path>` | none |
| 4 | `Path must start with /memories: <path>` | none |
| 5 | `Hidden path components not allowed: <path>` | none |

Accepted: `/memories`, `/memories/`, `/memories/a.txt`,
`/memories/sub/a.txt`, `/memories/a.b/c` (the dot does not lead the segment).
Refused: `/memories2/x` and `/memoriesx` (check 4), `/memories/.hidden`,
`/memories/sub/.git/x` and `/memories/./x` (check 5). A `rename` whose
`new_path` fails the guard (for example `/memories/.x`) is refused and the
source file is unchanged.

**Wrong types.** For `path`, `old_path`, `new_path`, `file_text`, `old_str`,
`new_str`, `insert_line` and `insert_text`, a value that is present but is not
the declared JSON type (a string; an integer for `insert_line`), `null` included
(SPEC § 7.2: the schema gives no `null` a meaning), is a JSON-RPC error with
code `-32602` in the shared argument-decoder shape, the same in both ports:
`error.data` is `{"code": "invalid_argument", "path": "$.<argument>",
"message": <message>, "correction": <correction>}`, the message is
`Argument '<argument>' must be a string.` and the correction
`Provide <argument> as a string.` (for `insert_line`,
`Argument 'insert_line' must be an integer.` and
`Provide insert_line as an integer.`; `"1"`, `1.5` and `null` are all refused).
A JSON number with a whole value is an integer for `insert_line` in both ports:
`1.0` is `1`.
Nothing is read or written. `estateID` is not one of these arguments: a present
non-string `estateID` is refused with the bare resolver error of the *Arguments*
paragraph above, which carries no `error.data`. For the three path arguments this
is check 1 of the path rule. An absent argument keeps its refusal text in the
table above, and an absent `new_str` still means `""`. `command` keeps its
`Error: missing or invalid 'command' parameter` text whatever its type, and
`view_range` follows its own rule below.

**Check order.** After the tool-off refusal and the frozen-serve refusal, a call
is checked in this order, and the first failure answers: `command`; the path
guard on each path argument, in the argument-table order (`path`; `old_path`
then `new_path` for `rename`); each other argument of the command's row in that
order, its type before its presence; `estateID`; then the first estate read.
So a call with a bad path and a foreign `estateID` is answered by the path
guard, and a wrong-typed `file_text` with a foreign `estateID` by the
wrong-type rule.

**Text rule.** Every text operation the tool performs works on Unicode scalars,
byte for byte in UTF-8, with no normalization and no canonical equivalence.
A file's lines are its content split on U+000A exactly: a `"\r"`
stays at the end of its line, and the empty string after a trailing `"\n"` is a
line. The same rule governs `view` and `view_range`, the `old_str` match and its
count, the replacement, the trailing-newline test, the line list of the
multiple-match refusal and `insert`. So `"e"` is found in `"café"`, and
`"é"` is not found in `"é"`; `view` of `"a\r\nb\r\n"` shows three
lines, `a\r`, `b\r` and an empty line.

**Insert rule.** `insert` removes exactly one trailing U+000A from
`insert_text` when there is one, splits the rest on U+000A, and splices those
lines after line `insert_line` of the content split on U+000A, joined with
U+000A (following Anthropic's reference handler). The line count in
the range check is the length of that split, so the accepted range is
`[0, <line count>]`. Examples: `insert_text` `"a\n\n"` inserts `"a"` and one
empty line, so content `"L1\nL2"` with `insert_line` 1 stores `"L1\na\n\nL2"`;
content `"\n"` with `insert_line` 0 and `insert_text` `"text\n\n"` stores
`"text\n\n\n"`; content `"a\r\nb\r\n"` with `insert_line` 1 and `insert_text`
`"X"` stores `"a\r\nX\nb\r\n"`.

**`view_range`.** The input schema declares it as exactly:

```json
{"type":["string","array"],"items":{"type":"integer"},"minItems":2,"maxItems":2,
 "description":"Optional line range for view: a 'start,end' string or a [start, end] integer pair. 1-based; end -1 means end of file."}
```

The file's lines are its content split on U+000A, keeping empty lines (the text
rule above). The range
is read into a `start` and an `end`:

- A string is split on `,`, keeping empty parts, and each part is trimmed of
  whitespace and newlines. Not exactly two parts: the range is ignored and the
  whole file is shown. Two parts, either of which is not a 64-bit signed
  integer (an empty part is not): refused with the `view_range` text above.
- An array of not exactly two elements: ignored, whole file. Two elements,
  either of which is not a JSON integer: refused. `1.0` is not an integer.
- Any other JSON value (a number, an object, a boolean): ignored, whole file.

With `n` lines, `s = max(1, start)` and `e = n` when `end` is `-1`, else
`e = min(max(end, 0), n)`. When `s ≤ n` and `s − 1 ≤ e` the reply shows lines
`s` to `e` numbered from `s`, which is empty when `s − 1 = e`; otherwise it
shows the whole file numbered from 1. An empty slice replies with the header
line and its newline and nothing after it. No value traps. On the content
`a\nb\nc`, in both forms: `1,-5` and `3,2` are empty slices; `2,3` and `2,-1`
show lines 2 and 3; `4,-1` shows the whole file; `10,x`, `[1.0, 2]`, `1,` and
`,2` are refused; `5`, `[1]` and `[1, 2, 3]` show the whole file; and a start
or end of 9223372036854775807 (with `-1` or `1` as the other bound) shows the
whole file. The 999,999-line limit applies to the lines left after the slice.

**Withdraws and failures.** An edit or rename files the new content as a new
drawer and then withdraws the old one; a delete withdraws. Every write
(`create`, `str_replace`, `insert`, `rename`) files its drawer through the
regular write mode, so the drawer is ingested into the corpus and
`moot_memory_search` finds it once the estate's ingest drain has run, in both
ports. The withdraw reasons
are `memory str_replace supersession`, `memory insert supersession`,
`memory delete: <path>`, `memory delete (recursive): <path>` and
`memory rename: <old_path> → <new_path>`. A storage failure while reading the
wing, filing or withdrawing is an `isError: true` tool result whose text is the
matching storage-failure text in the refusal table
(`Error: storage failure while reading the memories wing`,
`Error: storage failure while filing <path>` or
`Error: storage failure while withdrawing <path>`), the same in both ports; the
underlying error is written to stderr and not into the reply (SPEC § 7.3).

The commands are not atomic. The new drawer is committed before the old one is
withdrawn, so a withdraw that fails after the capture leaves both drawers
visible, and the caller sees `Error: storage failure while withdrawing <path>`.
A directory `delete` withdraws its files one at a time with no transaction: the
first failure answers with that text for the file it was withdrawing, and the
files already withdrawn stay withdrawn.

### 4.3 Family catalog format

The next six sections list each public verb by progressive-discourse tier.
Every tool entry uses one fixed per-operation template:

- **Purpose:** what the tool does.
- **Input:** arguments and their contract.
- **Behavior:** execution rules recorded at the interface level.
- **Output:** the reply form.
- **Errors:** failure surface beyond the common boundary (§16.1).
- **Sample:** a literal reply sample or the section that carries one.
- **Conformance:** the suite that pins the entry.

Exact JSON Schema is the definition's `input_schema` in the catalog source
(`Catalog/operations/<identity>.json`, § 4.4), served by
`tools/list` through `ToolProjection.tools()`; these entries are the
human-readable index. Every input schema sets `additionalProperties: false`,
so an undeclared key is an invalid argument. An argument an entry documents
that its input schema does not declare is marked "(open defect: see §17)"
at the entry: the documented behaviour stands and the code does not yet
accept it. A section with nothing tool-specific to record carries the
minimal factual line.

### 4.4 Catalog source

The single catalog source of Spec § 3.5. Every catalog operation's definition
is here and nowhere else.

**Files.** All under `packages/kits/AriaMcpKit/Catalog/`:

| Path | Holds |
|---|---|
| `catalog.json` | the format number (`1`) and one header object per lane: `mcp` and `http` are empty; `first_party` holds `provider_name`, `contract_version`, `aria_supported_version`, `capabilities` (ordered) and `admitted_older` (each older tuple's `contract_version` and `capability_digest`, newest first) |
| `operations/<identity>.json` | one definition per file |
| `fragments/<name>.json` | a schema piece that several definitions share |
| `generate.py` | the generator (Python 3 standard library only) |
| `generated/<lane>.json` | one generated catalog per lane that has an operation |

**A definition.** One JSON object. Every field is required unless the table
marks it optional; an unknown field is a source error.

| Field | Value |
|---|---|
| `identity` | the stable operation identity; equals the file name without `.json`; unique in the source |
| `name` | the public tool name; unique within each lane |
| `lanes` | a non-empty array of `mcp`, `first_party`, `http` |
| `effect` | `read` or `write` (the catalog effect, Spec § 7.3) |
| `description` | the tool description |
| `intents` | the help intents, in order |
| `example` | the help example, or `null` |
| `input_schema` | the input JSON Schema |
| `output_schema` | the structured-result JSON Schema, or `null` |
| `provenance` | the `ToolProvenance` case, spelled as in § 4.1 |
| `requires` | the capabilities the serve must enable for this operation: `[]` for the base set; `vault` is the only capability at this version |
| `read_only` | `readOnlyHint` |
| `destructive` | `destructiveHint` |
| `open_world` | `openWorldHint` |
| `lens_lane_order` | optional: the operation's place in the cognition lens lane. It is not projected and not in the digest |

In `input_schema` and `output_schema`, an object whose only key is `$fragment`
stands for the value in `fragments/<that name>.json`. The generator replaces it
with that value, and a fragment can hold `$fragment` objects of its own. The
key `$fragment` means nothing else anywhere in a schema.

**The generator.** `python3 packages/kits/AriaMcpKit/Catalog/generate.py`
reads the source and writes, for each lane with at least one operation:

- `generated/<lane>.json`, holding the lane's header fields and `operations`,
  the lane's definitions:
  - fragments are expanded and the `lanes` field is dropped;
  - definitions are sorted by `name`, then `identity`, comparing UTF-8 bytes;
  - object keys are sorted by UTF-8 bytes;
  - the file uses two-space indentation and ends with one newline;
- `Sources/AriaMCP/Generated/AriaCatalog+<Lane>.swift`, holding that file's
  bytes as one internal raw string literal. The lane names are `MCP`,
  `FirstParty` and `HTTP`. The Rust port embeds `generated/<lane>.json` with
  `include_str!`.

Each port parses its embedded catalogs once, on first use, into its descriptor
types.

With `--check`, the generator writes nothing. It exits 1 and names each stale
file when what it would write differs from what is committed. It exits 2 and
names the file and field for a source error, which is any of these:
- a missing or unknown field;
- an identity that does not match its file name, or a duplicate identity;
- a public name used twice in one lane;
- an empty or unknown lane;
- an `http` definition that is not read-only, or a read-only definition whose
  effect is `write`;
- a fragment that is missing, refers to itself through its own fragments, or
  is used by no definition;
- a `first_party` definition when the `first_party` header is missing.
The run without `--check` stops on the same errors.

**How the ports read them.** Swift reads each embedded lane through
`AriaCatalog` (`AriaCatalog+MCPLane.swift`, `AriaCatalog+FirstPartyLane.swift`,
`AriaCatalogLane.swift`); `AriaV2SelectedCatalog.descriptors` and
`FirstPartyProviderCatalog`'s descriptors and provider constants come from
there. Rust reads `generated/mcp.json` in `rust/src/v2/catalog/mcp_descriptors.rs`
and `generated/first_party.json` in
`rust/src/first_party_provider/catalog/catalog_statics.rs`. Neither port writes
a descriptor, schema, annotation or lens-lane table. Code keeps the descriptor
types, the capability digest, the registries' capability selection, the
older-tuple admission (`FirstPartyProviderCatalog+OlderGrammar.swift`,
`rust/src/first_party_provider/validation/`) and the mutation inventory.

## 5. Recall family

Recall turns a question, anchor, date, or structure into remembered content.

### 5.1 Tier 1: Survey

#### `moot_memory_search`

- **Purpose:** Hybrid recall.
- **Input:** Exactly one of `query` or `near`; optional `limit`, `filter`,
  `wing`, `media_type`, `door`, `scoring`, `ordering`, `frontier_k`,
  `formula` (a Ranker formula name; the Shape names the calculation) with
  `formula_params` (an object of numbers, the formula's parameter overrides),
  `anomalous_filter` (open defect: see §17), `answer`, `explain`.
- **Behavior:** Behavioral contract: [ARIA_MCP_SPEC.md](ARIA_MCP_SPEC.md).
  The tool's `tools/list` description carries the sensitivity advisory
  (§11.12; open defect, `BUG K-187`: neither port's description carries it, see §17).
  Under a live sensitivity grant a restricted or secret drawer is served only
  after its read-under-grant audit row is written (§13.2.1).
  Recorded follow-ups: `moot_memory_get`, another `near`, or
  precise recall.
- **Output:** Canonical candidate rows plus applicable deviation-only
  control, tie, answer, and coaching lines (§11). Open defect, `BUG K-181`,
  both ports: the live text is the count header `found N candidate memory|memories`
  with any answer and control lines (the `discrimination` low and medium lines
  and `retrieval: degraded` are live, §11.3). The rows are carried in the
  structured data and in the serialized-JSON block of the last text block
  (§11.2, §17). `explain: true` follows each row with the
  explanation block (§11.2), identically in both ports.
  Each row's `excerpt` is the passage of the record that matched the
  query: the 512-scalar window around the anchor whose following window
  holds the most distinct query terms (earliest on ties), led by "…" when it
  does not start at the record's head; the head when no query term occurs in
  the record or the request names `near` instead of `query`. The excerpt is a
  breadcrumb into the memory; the rank is the computed match. Identical bytes
  on both ports (`AriaV2Envelope.matchingExcerpt`, `render::matching_excerpt`).
- **Errors:** An `estate_id` naming another estate returns `isError: true`, code `invalid_argument`, "The requested estate is not available to this caller.", not retryable, in both ports (Rust refuses it before the search runs, `rust/src/surface/execute.rs:63-67` through `rust/src/surface/core_memory_estate_refusal.rs`; Swift throws it from `validateEstate`, `Sources/AriaMCP/AriaV2GeniusLocusMemoryBackend.swift:24-28`, and the v2 dispatch turns that throw into this refusal). Otherwise standard JSON-RPC errors (§16.1).
- **Sample:** Canonical candidate grammar and the explain block in §11.2;
  behavioral Sample in Spec § 8.3.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

#### `moot_recall_vague`

- **Purpose:** Two-hop vague-tier recall.
- **Input:** Required `query`; optional `limit` (the hit limit), `filter`,
  `wing`, `echo_query` (optional boolean, default false),
  `constituents_per_hit` and `total_constituents` (the last two: open defect,
  see §17).
- **Behavior:** Behavioral contract: [ARIA_MCP_SPEC.md](ARIA_MCP_SPEC.md).
- **Output:** Vague-hit rows followed by original rows (§11.2 two-section
  form). With `echo_query` true, the text reply gains one line directly after
  its first line: `query: ` followed by the query the recall ran with, after
  the recall's whitespace trim; each CR, LF or CRLF in it becomes one space.
  Every other line and the structured result are unchanged. Absent or false
  gives the default reply.
- **Errors:** Protocol faults are standard JSON-RPC errors (§16.1). A lower read failure, a failed read of the rows the recall displays included, is
  `isError: true`, code `recall_unavailable`, retryable `false`, message
  `The requested recall or lens operation is unavailable in the selected estate.`,
  in both ports, never an empty success; an argument fault is never reported as
  it (Spec § 7.3).
- **Sample:** Two-section grammar in §11.2.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

#### `moot_federated_recall`

- **Purpose:** Grant-authorized recall across locally open estates.
- **Input:** Optional `filter`, `hydration_level`, `ordering`, `limit`, and
  the validated `requester_estate_id` (UUID). No `estate_id`.
- **Behavior:** Behavioral contract: [ARIA_MCP_SPEC.md](ARIA_MCP_SPEC.md).
  Federation family (§4.2).
- **Output:** Live reply text, both ports, pinned by the shared fixture
  `aria_v2_live_reply_text_parity.json` (case `federated_recall.default`):
  `moot_federated_recall completed for selected estate <estate_id>.`, where
  `<estate_id>` is the selected estate's UUID in lowercase hyphenated form.
  The contributing estates are one section each (§11.2).
- **Errors:** Standard JSON-RPC errors only (§16.1). A lower failure (no
  authorized federation peer for this caller, an unsupported filter) is the
  operational refusal `orchestration_unavailable` ("The selected typed
  orchestration operation is unavailable.", `retryable: true`) in both ports;
  the lower's own error text never reaches the wire.
- **Sample:** Per-estate section grammar in §11.2.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

#### `moot_memory_list`

- **Purpose:** Structural wing/room enumeration.
- **Input:** Required `wing`; optional `room`, `filter` (`missing_subject` or `exportable`),
  `limit` (1–200), `cursor` (a nonempty opaque page cursor), `estate_id` (UUID).
- **Behavior:** Capped at 200. `filter: missing_subject` returns ID-only
  debt rows. `filter: exportable` lists only drawers whose exportability is
  Public, the same gate the exportable filter applies to memory search; it is a
  selector, and its rows keep the unfiltered shape with no exportability field.
  The cursor stays bound to the filter it was issued under.
- **Output:** Live reply text, both ports, pinned by the shared fixture
  (cases `memory_list.empty`, `memory_list.one`, `memory_list.page`):
  `Enumerated N authorized memories from a complete current inventory.`,
  where N is the row count of the current page. The fixture pins N = 0 for an
  empty page and N = 1 for a one-row page and a page variant. Structured rows:
  unranked S2 memory rows, newest event first at whole milliseconds, ties by
  memory_id ascending (§11.5); debt mode renders IDs only.
- **Errors:** A foreign `estate_id`, one that names another estate, is an
  `isError: true` `invalid_argument` refusal, not retryable, with the text "The
  requested estate is not available to this caller.", checked first, after
  decode, in both ports. A `filter` value other than
  `missing_subject` or `exportable` is an `invalid_argument` refusal with the
  message "Argument 'filter' must be 'missing_subject' or 'exportable' when
  supplied.", `allowed` `["exportable","missing_subject"]` (sorted, §16.1), and the
  correction "use 'missing_subject' or 'exportable' as the filter value". A
  provider failure, a snapshot that does not match the current inventory, or a
  failed revalidation is an `isError: true` `inventory_unavailable` refusal,
  retryable true, with the text "The complete authorized memory inventory is
  unavailable." A decode-stage argument fault is a JSON-RPC `invalidParams`
  error, -32602 (§16.1). The operational refusals are `isError: true` with
  `structuredContent.error`: `cursor_expired`, `cursor_stale`, `cursor_unavailable`
  and `cursor_mismatch` (retryable true in Swift; `cursor_mismatch` is retryable
  false in Rust), and `inventory_too_large` (retryable true in both ports, with the
  text "The complete authorized memory inventory exceeds the snapshot limit."). The
  cursor texts and the `cursor_mismatch` retryable value differ between the ports
  (open defect, see §17).
- **Sample:** S2 grammars in §11.5.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

#### `moot_fact_timeline`

- **Purpose:** Fact history in filing-time order, oldest first, on the ordinary
  path. A canonical request returns rows in its query page order instead (see
  the canonical selectors under `moot_fact_search`).
- **Input:** Optional `entity` (the entity whose history is read; wire name
  `subject`; open defect: both ports require it, see §17), `predicate`,
  `limit`; canonical selectors listed under `moot_fact_search`
  select its structured history branch.
- **Behavior:** Behavioral contract: [ARIA_MCP_SPEC.md](ARIA_MCP_SPEC.md).
- **Output:** Live reply text, both ports, pinned by the shared fixture
  (cases `fact_timeline.empty`, `fact_timeline.one`,
  `fact_timeline.canonical_empty`, `fact_timeline.canonical_one`):
  `Read N authorized facts.` for the structured branch, with N = 0 or 1 as
  the fixture pins; `Read N authorized canonical facts.` for a canonical
  request. Structured rows: dated active/retired fact lines, capped at 200
  (§11.7 time-major variant). Canonical requests return the `FactQueryPage`
  shape documented under `moot_fact_search`, including source context and
  coverage.
- **Errors:** An `estate_id` naming another estate returns `isError: true`, code `invalid_argument`, "The requested estate is unavailable.", not retryable (§ Knowledge and journal refusals). Otherwise standard JSON-RPC errors (§16.1).
- **Sample:** Timeline grammar and cap line in §11.7.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

#### `moot_recall_temporal`

- **Purpose:** Date-aware recall.
- **Input:** Required `query`; optional explicit window (`from` / `to`: a
  `YYYY-MM-DD` day or an instant without fractional seconds, accept set
  §16.1, offset applied), `window` (`loose` or `tight`), `grab` (`pool` or
  `dated`), `pool` (1–500), `limit`, `filter`, `wing`.
- **Behavior:** Behavioral contract: [ARIA_MCP_SPEC.md](ARIA_MCP_SPEC.md).
- **Output:** Candidate rows plus temporal narration (§11.2, §11.3).
- **Errors:** An unknown `window` or `grab` selector is a runner-stage refusal,
  not invalid params: `isError: true`, code `invalid_argument`, retryable
  `false`, message `Unknown temporal window or grab selector.` (shared refusal
  fixture, § 16.1). A lower read failure, a failed read of the rows the recall displays included, is
  `isError: true`, code `recall_unavailable`, retryable `false`, message
  `The requested recall or lens operation is unavailable in the selected estate.`,
  in both ports, never an empty success; an argument fault is never reported as
  it (Spec § 7.3). Protocol
  faults are standard JSON-RPC errors (§16.1).
- **Sample:** Temporal control-line grammar in §11.3.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

### 5.2 Tier 2: Focus

#### `moot_recall_precise`

- **Purpose:** Coarse candidate grab followed by precision reranking.
- **Input:** Required `query`; optional `limit`, `pool` (1–500),
  `composition`, `filter`, `wing`.
- **Behavior:** Behavioral contract: [ARIA_MCP_SPEC.md](ARIA_MCP_SPEC.md).
- **Output:** Canonical candidate rows (§11.2).
- **Errors:** Argument shape faults (missing or null, wrong type) are invalid
  params, `-32602`, at the decode stage (§16.1). The runner-stage refusals are
  `isError: true`, code `invalid_argument`, retryable `false`, not invalid
  params: an unknown `composition`, message
  `unknown composition '<name>'; valid names: <names>` (§7.3); an unknown
  `filter`, message `Unknown filter '<name>'.`; a malformed common `start_date`
  or `end_date`, message `<key> must be an ISO-8601 date (YYYY-MM-DD) or
  instant (YYYY-MM-DDTHH:MM:SSZ).`, where `<key>` is the bound that failed,
  `start_date` or `end_date`; and an `estate_id` naming another estate,
  message `The requested estate is not available to this caller.` The shared
  refusal fixture (§ 16.1) pins these, one case each. The `composition` check
  runs before any estate read. A lower read failure, a failed read of the rows the recall displays included, is
  `isError: true`, code `recall_unavailable`, retryable `false`, message
  `The requested recall or lens operation is unavailable in the selected estate.`,
  in both ports, never an empty success; an argument fault is never reported as
  it (Spec § 7.3). Protocol
  faults are standard JSON-RPC errors (§16.1).
- **Sample:** Canonical candidate grammar in §11.2.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

#### `moot_recall_scoped`

- **Purpose:** Recall inside a neighbourhood named by a cue.
- **Input:** `cue` and `query` (both required, non-empty); optional `limit`,
  `filter`, `wing`, `estate_id`. Unknown keys are `invalidParams`.
- **Behavior:** Two stages under the caller's filter and wing. The cue, a
  short lead such as a person, place or thing, is searched through the corpus
  lanes only (BM25 and vector, raw order, twenty hits). The cue then seeds
  facts: the ten nearest by fact vector (none without an active span
  encoder), then the ten best BM25 matches over each fact's search
  projection, deduplicated. The source memory of each seed fact joins; the
  ten memories that best state each seed fact by span vector join as fact
  matches, even when they share no word with the cue; every memory an active
  tunnel links to a hit or a fact source joins too. That set is the scope.
  The full query is then searched inside the scope alone, through the ordinary
  ranked recall (unionBest, matrixAware: the lexical lane ranks the scope's
  own rows and the span column is scored for every row). A returned memory must
  belong to the cue's neighbourhood and answer the question. A cue that
  finds nothing returns the empty surface, never the estate. Both ports.
- **Output:** Canonical candidate rows (§11.2), discrimination control line;
  each row's structured `retrievalSource` is `hit` (a cue hit), `fact` (the
  source memory of a seed fact), `fact-match` (a memory that states a seed
  fact) or `tunnel` (linked to a hit or a fact source); a memory reached by
  more than one route carries the first in that order.
- **Errors:** An empty or whitespace-only `cue` is a runner-stage refusal, not
  invalid params: `isError: true`, code `invalid_argument`, retryable `false`,
  message `Argument 'cue' must not be empty.` (shared refusal fixture, § 16.1).
  A lower read failure, a failed read of the rows the recall displays included, is
  `isError: true`, code `recall_unavailable`, retryable `false`, message
  `The requested recall or lens operation is unavailable in the selected estate.`,
  in both ports, never an empty success; an argument fault is never reported as
  it (Spec § 7.3). Protocol
  faults are standard JSON-RPC errors (§16.1).
- **Sample:** Canonical candidate grammar in §11.2.
- **Conformance:** `AriaV2ScopedRecallTests` (Swift) and
  `aria_v2_scoped_recall_tests.rs` (Rust); the recipe's scoping is gated in
  CognitionKit.

#### `moot_recall_composed`

- **Purpose:** Composed recall: one call names the operator for each step
  (gather, sequence, select, return) over the CognitionKit `ComposedRecall`
  recipe (COGNITIONKIT_SPEC § 4.9). No presets. First use: revision trace (the
  latest version of something for an anchor memory as of a time, every
  version, or the last change).
- **Input:** `query` (string, the user's words, scored verbatim), `gather`,
  `sequence`, `select` (all four required); optional `combine`, `limit`,
  `unit_budget_chars`, `wing`, `estate_id`; the per-call `start_date` /
  `end_date` modifier as on every recall verb. No `filter` argument: the
  lifecycle is the recall default (`currentlyBelieve`), narrowed by `wing` and
  the event-time window. Unknown keys at any depth are `invalidParams`.
  - `gather`: a non-empty array; each item is exactly one of
    `{"search": {"door": string, "query"?: string, "limit": 1..500}}` (an
    existing recall door, run as one GLK recall under the door's filter with
    the door name; `query` defaults to the call's `query`) or
    `{"chain": {"anchor_memory_id": uuid | "anchor_memory_ids": [uuid, ...],
    "kinds": [kind, ...], "direction": "outgoing" | "incoming" | "both",
    "depth": >= 1}}` (a breadth-first walk of active tunnels of the named kinds
    out of the anchor memories, anchors excluded). Exactly one of the two
    anchor forms. Anchor ids are memory UUIDs, canonical lowercase on the wire;
    the door walks from the spelling the estate stores. `kinds` are the
    snake_case tunnel kind names `supersedes`, `references`, `blocks`,
    `validates`, `contradicts`, `derives_from`, `covers`, `elaborates`,
    `responds_to`, `parent`.
  - `combine`: `union` (default), `intersect`, or `feed` (each source after the
    first is scoped to the previous source's set).
  - `sequence`: `key` (required) `"event_time"` or `{"chain_position": kind}`;
    `split` `"whole"` (default), `"room_change"`, `{"time_gap": seconds >= 1}`
    or `{"chain_break": kind}`; `unit_order` `"first_time"` or `"last_time"`
    (default); `newest_first` (default `true`).
  - `select`: `pick` (required) `"latest"`, `"trace"` or `"change"`; `score`
    an array of distinct signals `bm25`, `span`, `fact` (default none);
    `aggregate` `max` (default), `sum` or `mean`; `thresholds` an array of
    `{"floor": {"signal", "value"}}`, `{"top_n": {"signal", "n" >= 1}}`,
    `{"top_band": {"signal", "fraction" 0..1}}`, `{"time_window": seconds}`,
    `{"last_units": k}`, each reading only a column `score` requests;
    `revisions` (default `false`) applies explicit `supersedes` revisions.
  - `limit`: units returned, default 1. `unit_budget_chars`: per-unit body
    budget in Unicode scalars, default 10000.
- **Behavior:** The door builds the recall filter (the default lifecycle AND
  the `start_date` / `end_date` window AND `wing`) and runs the recipe with the
  decoded configuration; `end_date` is the as-of instant a `time_window`
  threshold measures from (floored to the whole second in both ports). Gather
  never ranks; the bound keeps the gathered ids the filter admits; the sequence
  orders rows oldest first, splits them into units and orders the units; each
  requested signal is one score column per unit, never fused; thresholds keep
  units without reordering; the pick reads the sequence's order; bodies are
  read once, for the picked units, each unit's members in order until its
  budget is spent. A missing slot, an unknown operator, an anchor that is not a
  UUID, a threshold on an unrequested column, or a `time_window` threshold with
  no `end_date` is refused, never defaulted. Both ports.
- **Output:** Its own `data` schema (§11.10): `results`, one row per returned
  member body, in unit order then member order. Each row carries `id`,
  `eventTime`, `subject`, `sscFacts`, `room` as the canonical row does,
  `bestSpan` = the member's verbatim body (absent when the raw provenance
  sensitivity withholds it), `retrievalSource: "composed"`, `unit` (the
  unit's index in the result), `scores` (the unit's score columns by signal
  name; empty when no signal is requested) and `replacedBy` (the index, in the
  unit list the revisions read, of the unit that explicitly revises this one;
  absent when nothing does). A member the budget cut, and every member after
  it, has no row. The envelope `meta.composed` carries the per-stage counts
  `gathered`, `bounded`, `units`, `afterThreshold`, `picked`, the requested
  signals whose column could not be read (`absentSignals`: no corpus, no span
  encoder) and each cut member (`cut`: `[{"unit", "id"}]`). Members withheld by
  the sensitivity ceiling count into `meta.withheldBySensitivity` when
  `report_withheld` is on. Compact text: `Returned N composed recall result(s).`
- **Errors:** Grammar refusals are `invalidParams` naming the argument path
  (`gather[0].chain.kinds[0]`, `select.thresholds[1].top_n.n`, ...; bare in
  Swift, `$.`-prefixed in Rust), raised at admission; a refusal the run raises
  (`time_window` without `end_date`, a threshold on a column whose source is
  not registered) reaches the caller as an `invalid_argument` refusal whose
  message names the argument. Any other lower failure is the refusal below.
  A lower read failure, a failed read of the rows the recall displays included, is
  `isError: true`, code `recall_unavailable`, retryable `false`, message
  `The requested recall or lens operation is unavailable in the selected estate.`,
  in both ports, never an empty success; an argument fault is never reported as
  it (Spec § 7.3).
- **Sample:** `{"query":"what running shoes do I like now","gather":[{"chain":{"anchor_memory_id":"0c000000-0000-4000-8000-000000000001","kinds":["parent"],"direction":"incoming","depth":1}}],"sequence":{"key":"event_time","split":{"time_gap":43200},"unit_order":"last_time","newest_first":true},"select":{"score":["bm25","span"],"aggregate":"max","thresholds":[{"top_n":{"signal":"span","n":3}}],"revisions":true,"pick":"latest"},"limit":1,"end_date":"2023-06-01"}`.
- **Conformance:** `AriaV2ComposedRecallTests` (Swift) and
  `aria_v2_composed_recall_tests.rs` (Rust) read the shared argument vectors
  `Tests/Conformance/aria_v2_composed_recall_arguments.json` (every decode and
  every refusal path) and drive one estate end to end (trace, latest, the
  as-of bound, the budget cut); the recipe is gated in CognitionKit.

#### `moot_recall_shaped`

- **Purpose:** Recall under a named `RecallShape`, or independently query a
  discoverable stored signal.
- **Input:** Legacy `query` or `near` (`near`: open defect, see §17), `preset`, `limit`, `filter`, `wing`,
  `room`, `frontier_k`; additive `signal` and `mode` for explicit selection;
  optional `expand: "lexicon"` with UUID `wing_id` for bounded expansion on the
  preset path.
- **Room:** `room` is a room name (string) inside `wing`. It narrows the same
  filter `wing` does, on every path of the tool (preset, assisted preset and
  explicit signal): the recall's filter becomes the caller's filter AND
  `inWing(wing)` AND `inRoom(room)`, and the withheld count is taken over that
  same frame. Room names repeat across wings, so `room` without `wing` is
  invalid params (`path` `room` in Swift, `$.room` in Rust; message
  `Argument 'room' requires 'wing': room names repeat across wings.`), and an
  empty or whitespace-only `room` is invalid params. `room_id` (a room UUID) is
  unrelated: it remains the `topic_routed` preset's scope.
- **Behavior:** An unknown `preset` is a runner-stage refusal, not invalid
  params: `isError: true`, code `invalid_argument`, retryable `false`, message
  `unknown preset '<name>'; valid presets: <names>` (§7.3). Explicit selection requires a
  nonempty `query`, `signal: {kind, model, scope}` and `mode: "only"`; it cannot
  accompany `preset` or `near`. `mode` without `signal` is invalid. Unknown
  signal fields and malformed scope objects are invalid before inference.
  Scope is exactly one of `{estate:true}`, `{wing:<nonempty string>}` or
  `{room:<nonempty string>}`. The current implementation serves `kind: "dense"`, `model: "ri"` or
  `"random-indexing-v1"`, estate scope only. Registered source readers also
  accept `model: "lsa"` with wing/estate scope and `model: "arctic"` with estate
  scope, both `kind: "dense"`; use discovery for available generations/profiles.
  Unsupported selections retain an explicit unsupported receipt. `filter`, server authorization and optional
  legacy `wing` filter narrow eligible source IDs before vector top-k; the
  selector's estate scope still names the RI provider space.
- **Expansion:** `expand` accepts only `"lexicon"`, requires `wing_id`, and cannot
  accompany `signal`. GLK expands at most eight terms / 256 UTF-8 bytes before
  calling the existing preset recipe. No new named routing preset is implied.
- **Limits:** Explicit `limit` and `frontier_k` must be 1...256 when supplied;
  the ARIA selected-result projection retains its 50-row cap. Default limit is
  20. GLK uses `frontier_k` as the candidate budget, or derives its bounded
  default when absent. Legacy preset clamping remains unchanged.
- **Output:** Legacy requests retain canonical candidate rows (§11.2). Selected
  `data` contains `resultKind: "sources"`, `items` using the existing authorized
  candidate-row schema, and `readReceipt` defined below. A readable selected
  source's `bestSpan` is its full verbatim source content after the existing
  privacy projection, not a truncated preview. Restricted, secret,
  unknown-provenance and unavailable bodies remain withheld. Legacy previews
  are unchanged. Selected compact text is exactly
  `Returned N selected signal result(s).`, with N equal to emitted `items.count`,
  including `Returned 0 selected signal result(s).` for an empty result.
- **Errors:** Malformed or conflicting selection arguments are invalid params
  (`-32602`, decode stage). The runner-stage refusals are `isError: true`, code
  `invalid_argument`, retryable `false`, not invalid params: an unknown `preset`
  (stated under Behavior); a `topic_routed` preset without `room_id`, message
  `topic_routed requires a room UUID.`; and a `lexicon_expanded` preset without
  its wing UUID, message `lexicon_expanded requires a wing UUID.` The shared
  refusal fixture (§ 16.1) pins these three, one case each;
  unsupported/missing/dirty selection is an observable result, never a balanced
  fallback. A missing provider remains a successful zero-item result with a
  missing-availability receipt, not a failure. A lower read failure, a failed read of the rows the recall displays included, is
  `isError: true`, code `recall_unavailable`, retryable `false`, message
  `The requested recall or lens operation is unavailable in the selected estate.`,
  in both ports, never an empty success; an argument fault is never reported as
  it (Spec § 7.3). It
  is never an internal transport error.
- **Sample:** `{"query":"retry policies","signal":{"kind":"dense","model":"ri","scope":{"estate":true}},"mode":"only","limit":10}`;
  room-scoped preset recall: `{"query":"repository layer","preset":"balanced","wing":"test-user","room":"code","limit":20}`.
- **Conformance:** Both public dispatch paths, advertised schemas, pre-cap source
  admission and excluded-stage fixtures are covered. Include a long readable source
  whose `bestSpan` must remain complete, privacy-withheld sources, actual
  nonempty/zero item counts, successful missing-provider receipts and the
  lower-failure refusal.

`readReceipt` has required `requestedSignal`, `scope`, `candidateOrigin`,
`coverage`, `availability`, `fallback`, `elapsedMilliseconds` and `actualBudget`.
Optional fields are `appliedSignal`, `resolvedModelID`, `representation`,
`generation` and `reason`. The current implementation's applied identity is `random-indexing-v1`, `fp32`
and the captured provider basis digest. `candidateOrigin` is `selected_signal`
and `fallback` is `none`. Availability vocabulary is available, missing, dirty,
unsupported or blocked. `coverage` requires `returned` and may contain `eligible`,
`indexed` and `complete`; unmeasured counts are omitted and `complete` reports false.
`actualBudget` is the selected frontier cap, not a count of hidden source rows.
Missing optional identity is not an invented model generation. The final result
still uses the common composer and serialized structured-content block.

#### `moot_recall_connected`

- **Purpose:** Recall through the connection graph.
- **Input:** `query`, `limit`, `filter`, `wing`, `depth`, `estate_id`.
- **Behavior:** An ordinary scored search for the query finds anchor memories
  estate-wide under the caller's filter; a random walk with restart (restart
  0.15, 4,000 steps per seed) follows tunnels and associations out from the
  top three anchors; the memories the walk keeps reaching are fused with the
  anchors by reciprocal rank and hydrated. Walked memories rank by how often
  the walk reached them, never by their text. `wing` scopes the walk side
  only (the anchor search stays estate-wide so an eligible anchor is never
  hidden before the walk). With `wing` omitted, the walk follows the whole
  estate's tunnels, under the same sensitivity ceiling the one-wing tunnel read
  applies. `depth` is the walk length per anchor in steps:
  4,000 when omitted, clamped to 50,000, both ports. Renders no text control line; per-result provenance is structured
  (§11.10 `retrievalSource`: anchor, walk, both).
- **Output:** Canonical candidate rows (§11.2).
- **Errors:** Protocol faults are standard JSON-RPC errors (§16.1). A lower read failure, a failed read of the rows the recall displays included, is
  `isError: true`, code `recall_unavailable`, retryable `false`, message
  `The requested recall or lens operation is unavailable in the selected estate.`,
  in both ports, never an empty success; an argument fault is never reported as
  it (Spec § 7.3).
- **Sample:** Canonical candidate grammar in §11.2.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

#### `moot_recall_distilled`

- **Purpose:** Candidate rows with distilled continuations.
- **Input:** Required `query`; optional `limit`, `filter`, `wing`,
  `echo_query` (optional boolean, default false), `compression_work_limit`
  (1–16384, default 16384), `compression`:
  `deterministic` (default), `learned_preferred`, or `learned_required`;
  positive integer `target_tokens`; `preservation`: `complete_source_on_failure`
  (default) or `bounded`. The budget applies independently to each source.
- **Behavior:** Verbatim fallback carries its marker when distillate is
  absent (§11.2). Learned preferred uses the declared fallback; complete-source
  fallback retains exact source text. Learned required refuses an unavailable
  provider. Model paths and provider installation are process configuration.
- **Output:** Candidate row plus unlabeled distilled continuation and
  savings display line (§11.2); structured result includes
  `capabilities.distillation` and optional `capabilities.compression` (§11.6).
  With `echo_query` true, the text reply gains one line directly after its
  first line and before the savings display line: `query: ` followed by the
  query as sent; each CR, LF or CRLF in it becomes one space. Every other line
  and the structured result are unchanged. Absent or false gives the default
  reply.
- **Errors:** An unknown `compression` or `preservation`, and a
  `compression_work_limit` above 16384, are runner-stage refusals, not invalid
  params: `isError: true`, code `invalid_argument`, retryable `false`, with the
  messages `Unknown compression strategy.`, `Unknown preservation policy.` and
  `Maximum is 16384 input words.` (shared refusal fixture, § 16.1).
  A lower read failure, a failed read of the rows the recall displays included, is
  `isError: true`, code `recall_unavailable`, retryable `false`, message
  `The requested recall or lens operation is unavailable in the selected estate.`,
  in both ports, never an empty success; an argument fault is never reported as
  it (Spec § 7.3). Protocol
  faults are standard JSON-RPC errors (§16.1).
- **Sample:** Distilled-form Sample and display line in §11.2; structured
  `distillation` keys in §11.6.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

#### `moot_recall_walk`

- **Purpose:** Two-stage escalation: shaped recall, then precise recall
  when confidence is insufficient.
- **Input:** Required `query`; optional `limit` 1–50 (open defect: the schema
  states no maximum, see §17), `filter`, `wing`, `now` (open defect: see
  §17), `estate_id`, `echo_query` (optional boolean, default false).
- **Behavior:** Behavioral contract: [ARIA_MCP_SPEC.md](ARIA_MCP_SPEC.md).
- **Output:** Candidate rows, optional discrimination, and `walk:` metadata
  (§11.2, §11.3). With `echo_query` true, the text reply gains one line
  directly after its first line: `query: ` followed by the query as sent; each
  CR, LF or CRLF in it becomes one space. Every other line and the structured
  result are unchanged. Absent or false gives the default reply.
- **Errors:** Protocol faults are standard JSON-RPC errors (§16.1). A lower read failure, a failed read of the rows the recall displays included, is
  `isError: true`, code `recall_unavailable`, retryable `false`, message
  `The requested recall or lens operation is unavailable in the selected estate.`,
  in both ports, never an empty success; an argument fault is never reported as
  it (Spec § 7.3).
- **Sample:** `walk:` control-line grammar in §11.3.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

#### `moot_memory_recall_transcript`

- **Purpose:** Strict transcript recall.
- **Input:** Required `query` (non-empty string); optional `estate_id` (UUID).
- **Behavior:** Applies a strict two-stage pipeline: a classifier selects
  transcript-type candidates, then a scored rerank over fresh head candidates
  orders them. The pipeline is operationally unavailable when the encoder
  model or classifier is not loaded; a refusal with `rerank_unavailable` is
  returned in that case rather than a generic recall fallback.
- **Output:** Ranked matches array, each carrying `memory_id`, `room`,
  `excerpt`, `score`, and a `fetch` pointer to `moot_memory_get`; the
  `strict_rerank` evidence block carries pipeline metadata (`status`,
  `policy_version`, pool/head/span limits, encoder model ID and version,
  classifier profile and revision).
- **Errors:** Standard JSON-RPC errors (§16.1). An empty `query` is
  `invalidParams`. A `rerank_unavailable` refusal is retryable. A recipe
  failure (a failed drawer hydration included), a failed node-name read for
  the rows' rooms or a failed withheld-count read is the `rerank_unavailable`
  refusal ("Strict transcript reranking is unavailable for this request."),
  retryable, `recovery.required_operation`, no `strict_rerank`, in both ports.
- **Sample:** None recorded in this document.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

#### `moot_recall_similar`

- **Purpose:** Find memories that mean the same as the question even when
  they share no words with it: the paraphrase door over the whole-record
  LSA lane.
- **Input:** Required `query` (non-empty string); optional `limit`
  (integer 1–50, default 10); optional `estate_id` (UUID). Unknown keys
  are `invalidParams`.
- **Behavior:** Runs the CognitionKit `similar_recall` recipe: the estate's
  registered corpus lane is probed for the `limit` nearest drawers by
  whole-record vector, hydrated under the caller's sensitivity ceiling
  (`sensitivityAtMost`), and returned in the lane's own nearest-first order.
  No fusion and no rerank are applied. An estate with no registered lane
  returns zero matches. The withheld-by-sensitivity count follows the same
  accounting as `moot_memory_recall_transcript`.
- **Output:** `data.matches`: an array of rows, each carrying `memory_id`,
  `room`, `excerpt`, `score` (raw cosine similarity in [−1, 1]), and a
  `fetch` pointer to `moot_memory_get`. `meta.completeness` is
  `incomplete` (a top-k result). There is no evidence block.
- **Errors:** Standard JSON-RPC errors (§16.1). An empty `query` or an
  out-of-range `limit` is `invalidParams`. A recipe failure, a failed drawer
  hydration, node-name read for the rows' rooms or withheld-count read is the
  `lane_unavailable` refusal ("The whole-record similarity lane is
  unavailable for this request."), retryable, carrying
  `recovery.required_operation`, in both ports.
- **Sample:** None recorded in this document.
- **Conformance:** `AriaV2SimilarRecallTests` (Swift) and
  `aria_v2_similar_recall_tests.rs` (Rust): strict decode and one
  dispatcher round-trip on a scratch estate.

#### `moot_fact_search`

- **Purpose:** Active fact search, returned oldest first by filing time, or
  explicit canonical fact enumeration.
- **Input:** Optional `query` or exact subject/predicate/object/source
  filters, `limit`; optional `filter` (`provisional` or `accepted`, 5.15.0:
  only facts in that review state, the fact form of memory search's
  `unconfirmed` / `userConfirmed`, on both the search and the canonical
  branch); canonical selectors and page contract below.
- **Behavior:** Behavioral contract: [ARIA_MCP_SPEC.md](ARIA_MCP_SPEC.md).
- **Output:** Live reply text, both ports, pinned by the shared fixture
  (cases `fact_search.empty`, `fact_search.one`, `fact_search.canonical_empty`,
  `fact_search.canonical_one`): `Found N authorized facts.` for the search
  branch and `Read N authorized canonical facts.` for the canonical branch,
  where N is the returned fact count (the fixture pins 0 and 1). Structured
  rows: fact rows (§11.7). Every structured fact row carries the required
  boolean `provisional` (5.15.0): true for an extracted fact awaiting the
  user's accept or decline.
- **Errors:** An `estate_id` naming another estate returns `isError: true`, code `invalid_argument`, "The requested estate is unavailable.", not retryable (§ Knowledge and journal refusals). Otherwise standard JSON-RPC errors (§16.1).
- **Sample:** Fact-row grammar in §11.7.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

**Canonical fact search/history selectors.** Either fact tool selects the
canonical branch when any of `catalog_id`, `shape_id`, `predicates`,
`assertion_kinds`, `polarities`, `modalities`, `source_states`, `source_ids` or
`cursor` is present. With none supplied, the existing search/timeline behavior
remains unchanged. Scalar catalog/shape IDs must name the installed catalog;
`catalog_id` defaults to `fact-shapes-development-v1`. The plural filters are
string arrays; `source_ids` names the requested source scope and `cursor` is a
nonempty opaque string. Existing text/entity/exact filters still constrain the
canonical query. Canonical rows keep the query page order, stored source ID
then fact ID (LocusKit spec); they are not in filing-time order. The ordinary
search and timeline rows, without a selector, are oldest first by filing time,
and a `limit` keeps the first rows in that order.

Defaults are all catalog predicates (or the selected shape's predicates),
`assertion_kinds: ["asserted"]`, `polarities: ["positive"]`,
`modalities: ["factual", "quoted"]`, `source_states: ["current"]`.
Assertions accept asserted/inferred/hypothesized/contradicted; polarity accepts
positive/negative/unknown; modality accepts factual/quoted/hypothetical/uncertain;
source state accepts current/superseded. Unknown catalog, shape, predicate or enum
values are invalid. Example: `{"predicates":["birthday_on"],"limit":20}`.

Canonical `data` contains `facts`, `nextCursor` (string or null),
`enumerationComplete`, `coverage` and `snapshotRevision`. Fact rows preserve
`fact_id`, `subject`, `predicate`, `object`, `source_memory_id`, `event_time`,
`state`, `evidence_quote`; they add `canonicalValue`, `sourceContext` and
`evidence`. An anchored fact also carries its source memory's standing flat on
the row: `source_state`, `source_filed_at`, `source_event_time` and
`source_superseded_by` (the visible successors over active supersedes links,
empty unless the source is superseded); an unanchored fact omits all four. Source context carries `sourceID`, `sourceRevision`, `currentState`,
`visibleSuccessorIDs`, `sourceTimestamp`, `evidenceAvailable`; evidence carries
`quote`, `startUTF8Byte`, `endUTF8Byte`. Fact rows on `moot_file_fact`,
`moot_fact_search` and `moot_fact_timeline` carry `state` as the lowercase state
name (`active`, `withdrawn`, ...), `evidence_quote` when the stored quote is
nonempty, and the source's read-time context when the fact has a visible source:
`source_state` (lowercase state name), `source_filed_at`, `source_event_time`
(date-time strings) and `source_superseded_by` (the visible successor memory
ids in UUID order, empty unless the source is superseded). An unanchored fact
omits all four. Each instant in these rows (`event_time`,
`source_filed_at` and `source_event_time` where present, and
`sourceContext.sourceTimestamp` on canonical rows) is an output instant, UTC whole
seconds (§ 2.3). A fact is returned only when it is under the caller's
sensitivity ceiling and its source, if any, is present, not tombstoned and under
the ceiling; with exportable-only admission the fact, its source and each
successor edge and successor must also be public. A successor is a `supersedes`
edge, active, pointing at the source, whose source memory passes the same
source rule. Both ports. The cursor binds filters and snapshot;
callers must not reinterpret it as an offset. Enumeration completion is distinct
from extraction coverage and does not establish model quality or current truth
for superseded sources. Both tools dispatch through GLK `queryFacts` /
`query_facts`, not a proposed CognitionKit `FactCollection` recipe.

#### `moot_dataset_query`

- **Purpose:** Typed dataset predicate query.
- **Input:** Required `dataset_id` (UUID); optional `where`, `order_by`,
  `limit`, `columns` (nonempty column names). Predicates use `{col, op, val}`
  leaves composed with `{and:[...]}` or `{or:[...]}` (1–128 members each,
  nested at most eight levels, at most 128 nodes in the whole predicate:
  `Sources/AriaMCP/AriaV2DataMobilityRequest+DatasetValidation.swift:12-14`,
  `rust/src/v2/data_mobility/v2_dataset_query_request_impl.rs:51`). Operators are `eq`, `neq`, `lt`, `lte`, `gt`,
  `gte` (string or number `val`; `eq` and `neq` also take a boolean),
  `contains`, `starts_with`, `ends_with` (these three: open defect, both ports
  refuse them, see §17), and `is_null` and `is_not_null`
  (no `val`). `order_by` contains `{col, dir}` items, `dir` `asc` or `desc`. Default
  limit is 1,000; maximum is 10,000. Open defect, both ports: the default is
  100 (`Sources/AriaMCP/DatasetTools+DirectDatasetQuery.swift:34`, `rust/src/dataset_tools/dataset_query_snapshot.rs:39`)
  and a `limit` above 1,000 is refused (`Sources/AriaMCP/AriaV2DataMobilityRequest+Decode.swift:106`,
  `rust/src/v2/data_mobility/v2_dataset_query_request_impl.rs:15-16`); §17.
- **Behavior:** The total-matching count `of M` is optional: when computing
  it would require a separate full scan it is omitted, never silently paid.
  Predicate operands follow SPEC § 8.10 (numeric operands and numeric text).
  For a FLOAT column, an admitted integer `val` reaches the lower kit as an
  exact Int64, not converted through a double; an admitted double stays a
  float. For an INT column the admitted `val` is an integer only. For a numeric
  column a string `val` is refused, and numeric-string admission is not
  widened. The lower kit owns the comparison and the column affinity.
  Conversion of numeric text applies at ingestion (`moot_file_dataset`, § 6.1).
- **Output:** Live reply text, both ports, pinned by the shared fixture (case
  `dataset_query.default`): `Dataset query complete.` The structured `data` is
  a JSON object with the keys of the catalog output schema
  (`Catalog/operations/dataset_query.json`, `output_schema.properties.data`):
  required `dataset_id`, `handle_memory_id`, `state`, `sensitivity`,
  `rows_returned`, `limit` and `rows`; optional `columns` and
  `handle_row_count`. Cell values in `rows` (§11.9): a float is a
  § 2.3 number (a whole float is `1`, a non-finite float is `null`), a uuid is
  a lowercase hyphenated string, a timestamp is an ISO-8601 string in whole
  seconds ending `Z`, and a non-scalar value is the string `<blob>`, `<json>`,
  `<hlc>`, `<fingerprint>` or `<array>`. Open defect, `BUG K-159`, both ports:
  timestamp value text has an unresolved calendar/range difference at ancient
  dates and range extremes; the F3 ruling is pending (§17).
  BUG K-162 (S6): the tabular rows with the S6 value
  encoding that this entry promises (§11.9) are not what the reply carries; the
  §11.9 grammar stays the contract until 1.2 (§8.10, §17).
- **Errors:** Standard JSON-RPC errors only (§16.1).
- **Sample:** Tabular grammar in §11.9.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

#### `moot_synthesize`

- **Purpose:** Grounded context synthesis.
- **Input:** Optional `query`, `filter`, `wing`, `limit`. `wing` is the recall
  family's scope argument: absent means the whole estate, present narrows the
  candidate pool to that wing (composed with `filter` as `moot_recall_precise`
  composes its own).
- **Behavior:** Behavioral contract: [ARIA_MCP_SPEC.md](ARIA_MCP_SPEC.md).
  Available under a frozen serve (§ 12.2 `frozen:`): reads candidates
  via recall and generates text; writes no drawer, packet, journal,
  meta, trace, or reward.
- **Output:** Live reply text, both ports, pinned by the shared fixture (case
  `synthesize.default`): `moot_synthesize completed for selected estate <estate_id>.`,
  where `<estate_id>` is the selected estate's UUID in lowercase hyphenated
  form. The answer and digest fields and canonical candidate citations of §11.4
  are the synthesis document; the reply text above does not carry that
  document (BUG K-186, §17), and the §11.4 grammar stays the contract.
- **Errors:** Standard JSON-RPC errors only (§16.1). A read the selected
  estate cannot complete (for example its node-name read) is the operational
  refusal `orchestration_unavailable` ("The selected typed orchestration
  operation is unavailable.", `retryable: true`) in both ports; the lower's own
  error text never reaches the wire.
- **Sample:** Synthesis document grammar in §11.4.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

### 5.3 Tier 3: Pinpoint

#### `moot_memory_get`

- **Purpose:** Exact drawer hydration.
- **Input:** Exactly one of `memory_id` or `memory_ids` (1–50 distinct UUIDs;
  a UUID named twice, in any spelling, is refused at argument decode with
  `invalid_argument`, path `$.memory_ids`, `Argument 'memory_ids' must not
  contain duplicates.`, in both ports); `depth`
  is `subject`, `distilled`, `skim`, or `full` (default); optional `filter`,
  whose one value is `exportable` (Spec § 3.1): an id whose drawer is not
  public then answers the same absent-id envelope as an unknown id, and the
  selector never widens what the caller may see. Any other `filter` value is an
  `invalid_argument` refusal at path `$.filter`. Status: not built in either
  port yet; the catalog schema and its identity move when it is. Neither
  port's v2 input schema declares `id` or `ids`, and no code path reads them.
- **Behavior:** Batch shallow depths winnow a shortlist. The tool's
  `tools/list` description carries the sensitivity advisory (§11.12; open
  defect, `BUG K-187`: neither port's description carries it, see §17).
  Under a live sensitivity grant a restricted or secret drawer is served only
  after its read-under-grant audit row is written, in request order
  (§13.2.1).
- **Output:** Live reply text, both ports, pinned by the shared fixture. For
  `subject`, `distilled` and `full` depth the reply is
  `Fetched N authorized memories.` (cases `memory_get.subject`,
  `memory_get.distilled`, `memory_get.full`; the fixture pins N = 1). For
  `skim` depth each memory is one block: its exact lowercase UUID, a newline,
  the preview, a newline, `complete: <true|false>; budgetHonored: <true|false>`,
  a newline, and the savings line `🌱 Distillation saved ~S tokens; skim omitted
  another ~K tokens.`; the blocks of a batch are joined by one blank line
  (cases `memory_get.skim` and `memory_get.skim_multiple`). The structured
  result is the S2 batch rows in request order (§11.5) or the S3 full record
  (§11.6); skim rows are as stated above. When no authorized memory matches,
  at any depth, the reply is a refusal and not a text reply: `isError: true`,
  code `memory_not_found`, `retryable: false`, text `No authorized memory
  matched the requested reference.` (cases `memory_get.empty_subject`,
  `memory_get.empty_distilled` and `memory_get.empty_full`). The skim depth
  takes the same refusal from the same source check, which no fixture case
  pins. The `confirmation` field, wherever a row carries it, is the case name
  of the memory's LocusKit `Confirmation` in camel case, the same in both
  ports: `unconfirmed`, `userConfirmed`, `automatedConfirmed`,
  `peerConfirmed` or `actuatorConfirmed` (Swift `String(describing:)`,
  `Sources/AriaMCP/AriaV2GeniusLocusMemoryBackend.swift:46`; Rust
  `rust/src/v2/estate_memory/confirmation_wire.rs`).
- **Errors:** A gated or absent single id returns the standard not-found
  tool error (§11.6), whose text is `No authorized memory matched the requested
  reference.` at every depth (cases `memory_get.empty_subject`,
  `memory_get.empty_distilled`, `memory_get.empty_full`). A single id whose
  read-under-grant audit row cannot be written, an id the audit writer
  refuses included, answers the same not-found refusal, as it does with no
  grant (§13.2.1). An `estate_id` naming another estate returns `isError: true`, code `invalid_argument`, not retryable, with the text `The requested estate is not available to this caller.`, in both ports. The check runs before any other refusal the runner makes, the not-found refusal for a memory above the sensitivity ceiling included.
  A failed read of a memory's wing and room names is a refusal, never the
  memory with an empty wing and room: `isError: true`, code
  `estate_unavailable`, "The memory's placement is unavailable in the
  selected estate.", not retryable, no `recovery`, in both ports.
- **Sample:** Full-record Sample in §11.6.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

`depth: "distilled"` returns v23-attributed ContextDistill output, not a
512-character prefix. The same drawer yields the same distillate in Swift and
Rust; the full-depth `distilled` field uses this converter too. Both binaries'
`--version` output reports `converter recall <id> <version>` from this live
converter and `converter hydration <id> <version>` from GLK's CompleteFormV6
selection; the existing product-version first line remains unchanged.
`mootx01 --version` in both ports prints the hydration line, then the recall
line, after that first line (`apps/mootx01/Sources/mootx01/MootMain.swift:88-89`,
`apps/mootx01/rust/src/main.rs:37-38`). Open defect, both ports: the
`aria-mcp` reference server has no `--version` and refuses it as an unexpected
argument (`apps/aria-mcp-server/Sources/aria-mcp/AriaMCPMain+Arguments.swift:18-44`,
`apps/aria-mcp-server/rust/src/parse_arguments.rs:12-43`; §17).

`depth: "skim"` explicitly requests a source-order preview of the complete
distillate, targeting 512 UTF-8 bytes. There is no budget argument. Each v2
`data.memories` row retains `memory_id`, optional `subject`, and `fetch`, and
returns `skim: {text, complete, budgetHonored, savings}` instead of `content`,
`distilled`, or tunnels. `savings` is a 🌱 text line separating estimated
distillation savings from omitted preview tokens. No continuation or fullText
is returned. Compact text carries the same preview, flags, and savings.

`complete` means no distilled text was omitted, not that the preview is
semantically sufficient. An indivisible first group can exceed the byte target;
then `budgetHonored` is false. Fetch the same id at `distilled` or `full` depth
to inspect further. Existing authorization gates apply before either reduction.

Example: `moot_memory_get({"memory_id":"<uuid>","depth":"skim"})`.

#### `moot_connection_search`

- **Purpose:** Outgoing edges from a memory.
- **Input:** Required `memory_id` (the memory the edges leave); optional
  `relationship` (a tunnel label), `direction` (`outgoing`, `incoming` or
  `both`), `limit` (default 50, maximum 500). Open defect, both ports: an
  omitted `direction` defaults to `both`, so the search also returns incoming
  edges unless the caller passes `direction: "outgoing"`
  (`Sources/AriaMCP/AriaV2KnowledgeJournalRequest.swift:26`,
  `rust/src/v2/knowledge_journal/v2_connection_search_request_impl.rs:9`; §17).
- **Behavior:** Behavioral contract: [ARIA_MCP_SPEC.md](ARIA_MCP_SPEC.md).
  Returns active connections only, in both ports
  (`Sources/AriaMCP/AriaV2GeniusLocusKnowledgeJournalBackend+Connections.swift:7-21`, `:60-72`;
  `rust/src/v2/knowledge_journal/`); proposed links come only
  from `moot_connection_proposals`.
- **Output:** Live reply text, both ports, pinned by the shared fixture
  (cases `connection_search.empty` and `connection_search.one`):
  `Found N authorized connections.`, N the edge count (the fixture pins 0 and
  1). Structured rows: edge rows carrying tunnel ID, label, and endpoint
  citation (§11.8; header text: BUG K-184, open defect, both ports, see §11.8
  and §17).
- **Errors:** An `estate_id` naming another estate returns `isError: true`, code `invalid_argument`, "The requested estate is not available to this caller.", not retryable (§ Knowledge and journal refusals). Otherwise standard JSON-RPC errors (§16.1).
- **Sample:** Edge-row grammar in §11.8.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

#### `moot_connection_map`

- **Purpose:** Incoming edges to a memory; mirror of connection search.
- **Input:** Required `memory_id` (the memory the edges reach); optional
  `depth` (default 1, maximum 50), `limit` (default 50, maximum 500). Open
  defect, both ports: the map is a breadth-first walk over active tunnels in
  both directions from the memory, not the incoming edges alone
  (`Sources/AriaMCP/AriaV2GeniusLocusKnowledgeJournalBackend+Connections.swift:25-51`,
  `rust/src/v2/knowledge_journal/coordinator_knowledge_journal_lower_v2_knowledge_journal_lower.rs:73-90`; §17).
- **Behavior:** Behavioral contract: [ARIA_MCP_SPEC.md](ARIA_MCP_SPEC.md).
- **Output:** Live reply text, both ports, pinned by the shared fixture
  (cases `connection_map.empty` and `connection_map.one`):
  `Mapped N authorized connections.`, N the edge count (the fixture pins 0 and
  1). Structured rows: edge rows with the header word `incoming` (§11.8; header
  text: BUG K-184, open defect, both ports, see §11.8 and §17).
- **Errors:** An `estate_id` naming another estate returns `isError: true`, code `invalid_argument`, "The requested estate is not available to this caller.", not retryable (§ Knowledge and journal refusals). Otherwise standard JSON-RPC errors (§16.1).
- **Sample:** Edge-row grammar in §11.8.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

#### `moot_connection_proposals`

- **Purpose:** List the estate's proposed connections awaiting review.
- **Input:** No required argument; optional `limit` (default 50; below 1 is
  refused at `$.limit` with `Argument 'limit' must be at least 1.`; above 500
  is clamped to 500) and `estate_id`. Any other key is refused as undeclared.
- **Behavior:** Behavioral contract: [ARIA_MCP_SPEC.md](ARIA_MCP_SPEC.md)
  § 9.3. Lists every proposed (unreviewed), untombstoned connection in the
  estate, of every kind. A connection above the caller's sensitivity ceiling,
  or with an endpoint memory above it, is left out as the connection reads
  leave it out, and no skipped count is reported. Rows are sorted by tunnel
  id; `limit` applies after filtering. Effect `read`; in the frozen read set,
  so a frozen serve answers it (§12.2). Both ports. Approving or rejecting
  several proposals is one `moot_review_tunnel` call each; there is no batch
  operation.
- **Output:** Live reply text, both ports, pinned by the shared fixture
  (cases `connection_proposals.empty` and `connection_proposals.one`):
  `Found N proposed connections.`, N the edge count (the fixture pins 0 and
  1). The data object is `{edges: [...]}`, the edge rows of
  `moot_connection_search` (§11.8), each with `lifecycle` `proposed`.
- **Errors:** An `estate_id` naming another estate returns `isError: true`, code `invalid_argument`, "The requested estate is not available to this caller.", not retryable (§ Knowledge and journal refusals). Otherwise standard JSON-RPC errors (§16.1).
- **Sample:** Edge-row grammar in §11.8.
- **Conformance:** Covered by the §16.2 and §16.3 suites; Swift
  `AriaV2KnowledgeJournalTests` and `AriaV2KnowledgeJournalLowerContractTests`
  (`connectionProposals*`), Rust `aria_v2_knowledge_journal_tests.rs` and
  `aria_v2_knowledge_journal_live_tests/connection_proposals.rs` (`connection_proposals_*`).

## 6. Capture family

Capture admits memories, facts, links, datasets, and imports.

### 6.1 Tier 1: Intake

#### `moot_palace_import`

- **Purpose:** Import a palace SQLite export.
- **Input:** Required `palace_path`; optional `mode` (`foreground` or
  `background`) and `topics` (`cycle` or `now`).
- **Behavior:** Vault-gated. The derived-signal tail runs after the rows are
  written and never refuses the call (see `moot_json_import`). The import
  queues its drawers' encode jobs and replies before any encoding; the gated
  workers encode them in the background. The fact-vector pass runs in the
  background after the reply. If it fails, the failure goes to stderr and the
  reply is unchanged: the receipt stands, `maintenance.completed` and
  `maintenance.failure` describe the derived-signal tail alone, and the facts
  it did not pay stay owed. Both ports.
- **Output:** Live reply text, both ports, pinned by the shared fixture (case
  `palace_import.empty`): `Palace import complete.`, a single space, then the
  maintenance text stated under `moot_reindex` (§9.1): `Rebuilt D dense wings
  and L lexicons; topics rebuilt in P rooms, owed in Q. Wing LSA is disabled.`
  The reply text is the same when `maintenance.failure` is set.
  `data` (§3.5): the import counts (`drawers_written`,
  `drawers_updated`, `drawers_skipped_unchanged`, `drawers_skipped_tombstoned`,
  `drawers_skipped_partial_write`, `tunnels_created`, `items_skipped`,
  `fdc_classified`, `fdc_unclassified`, `fields_dropped`,
  `enqueued_for_encode`) and the `maintenance` receipt, whose `topics` is
  present if omitted.
- **Errors:** Standard JSON-RPC errors only (§16.1).
- **Sample:** None recorded in this document.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

#### `moot_json_import`

- **Purpose:** Import the versioned JSON seed schema.
- **Input:** Required `path` (the seed file); optional `return_id_map`
  (boolean) and `topics` (`cycle` or `now`). The file holds the versioned JSON
  seed schema, including optional UTC `event_time` and `capture_date` fields.
- **Behavior:** Behavioral contract: [ARIA_MCP_SPEC.md](ARIA_MCP_SPEC.md).
  The import tail pays owed fact vectors: after the drawer tail, the
  fact-vector pass deletes the span rows of retired facts still holding them
  and writes the two span vectors of every active fact still owed them
  (GENIUSLOCUSKIT_SPEC § FACT_VECTORS). It runs in the background, as the
  drawer backfill does, and loads the estate's span encoder when the estate
  is provisioned for one; facts it cannot pay stay owed for the span-encode
  duty. Both ports. The derived-signal tail (wing LSA, wing lexicon, room
  topics; GENIUSLOCUSKIT_SPEC § Import derived-signal tail) runs after the rows
  are written and never turns the call into a refusal: a refused or failed
  signal is reported owed in the receipt and its cause written to stderr.
- **Output:** Live reply text, both ports, pinned by the shared fixture (cases
  `json_import.empty` and `json_import.populated`): `JSON seed import complete.`,
  a single space, then the maintenance text stated under `moot_reindex` (§9.1),
  `Rebuilt D dense wings and L lexicons; topics rebuilt in P rooms, owed in Q.
  Wing LSA is disabled.` `data` (§3.5): `seed_name` and `seed_sha256`
  (read from the file), the counts `drawers_written`, `facts_written`,
  `tunnels_created`, `enqueued_for_encode`, `subjects_provided` and
  `subjects_debt`, the `maintenance` receipt (its `topics` present if omitted),
  and `id_map` only when `return_id_map` is `true` (the same condition as the
  `id_map` text block). The
  `maintenance` receipt (shared with
  `moot_reindex` and `moot_rebuild_status.last_maintenance`) carries
  `completed`, the touched, rebuilt, lexicon and topic lists with counts, and
  `owed_signals` (`[{scope_id, lane: lsa|lexicon|topics, reason}]`) with
  `owed_signal_count`; `completed` is false whenever a signal is owed.
  `failure` (string) is present only when the tail could not run at all after
  the rows were written. `lsa_lane`
  (`"disabled"`) is present while wing LSA is switched off. The four keys are
  optional in the schema so a receipt stored before them still matches.
- **Errors:** Standard JSON-RPC errors only (§16.1). A seed file that fails to
  decode or validate (malformed JSON, a wrong `format_version`, a record
  missing `event_time`, an unknown key) is the operational refusal
  `invalid_argument` carrying the bridge's message, which names the first
  offending element (`record[0] (id "r1"): event_time is missing …`),
  `retryable: false`. A path that does not resolve, the on-disk byte ceiling,
  a record whose lineage the estate already holds with a different content, kind,
  event time, wing, room or subject (a record held exactly as the seed says is
  skipped, so re-sending a seed whose import stopped part way resumes it), or an
  estate fault that names a row
  or query stays `mobility_unavailable` with its fixed message, so paths and
  estate contents cannot be oracled. Write contention and an exhausted
  connection pool in the estate's storage are `storage_busy`
  (`retryable: true`) and an unavailable backend is `storage_unavailable`
  (`retryable: false`). The messages are fixed: `The estate's storage is
  busy.` and `The estate's storage is unavailable.`. The reply carries no
  detail of the failure; the cause goes to stderr as
  `[aria-mcp] <tool> refused: <cause>`. Both ports.
- **Sample:** None recorded in this document.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

#### `moot_vault_import`

- **Purpose:** Start or execute a vault restore/import.
- **Input:** Required `vaultPath`; optional `mode` (string).
- **Behavior:** Swift caps concurrent import/export jobs at four and
  acquires a slot before hashing preflight. Every acquired slot terminates
  in exactly one failure or completion path. Rust records completed jobs in
  a bounded in-process ledger because its vault operations are synchronous.
- **Output:** Live reply text, both ports, pinned by the shared fixture (case
  `vault_import.default`): `Vault import job <job_id> is running.`, where
  `<job_id>` is the lowercase hyphenated job UUID the reply returns; the same
  ID is the job ID for `moot_vault_job`. `data` (§3.5): `job_id`,
  `status` and `note_count`. `status` is `running` in Swift, which launches
  the job, and `complete` in Rust, which finishes it before it replies.
- **Errors:** Standard JSON-RPC errors only (§16.1).
- **Sample:** None recorded in this document.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

#### `moot_file_dataset`

- **Purpose:** Create a dataset handle and bulk-load rows.
- **Input:** Required: `name`, `location`, and exactly one data source,
  either inline `rows` or `csv_path`, never both. Inline rows require a
  `columns` array whose types are `text`, `int`, `float`, or `bool`.
  Column names are ASCII identifiers. Optional `wing` and `sensitivity`
  (`normal`, `elevated`, `restricted` or `secret`).
- **Behavior:** CSV paths are resolved and confined to the allowed home
  subtree; size is capped at 100 MiB. Values are typed per SPEC § 8.10. In a
  `float` column a finite numeric string becomes a float, and a numeric string
  whose parse is nonfinite (NaN, an infinity, or overflow) keeps its original
  text. For unhinted values the integer parse is tried first, then a finite
  float parse, and otherwise the original text is kept. A CSV column is
  inferred FLOAT only when every nonempty sampled value parses finite, with
  the integer parse tried first. An `int` column converts a double only when
  it is an exact integral value in [-2^63, 2^63); the upper bound is exclusive,
  so 2^63 remains a float and is not saturated.
- **Output:** Live reply text, both ports, pinned by the shared fixture (case
  `file_dataset.default`): `Dataset filed.` `data` (§3.5):
  `dataset_id`, `handle_memory_id`, `columns`, `rows`, `signatures`, and
  `sensitivity` if omitted.
- **Errors:** Standard JSON-RPC errors only (§16.1).
- **Sample:** None recorded in this document.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

### 6.2 Tier 2: Filing

#### `moot_file_memory`

- **Purpose:** File one memory.
- **Input:** Required: `content`; `subject`, one sentence of at most 120
  grapheme clusters; and `location`. Optional fields include wing,
  sensitivity, exportability, kind, `event_time` (an instant
  (accept set, §16.1: `YYYY-MM-DDTHH:MM:SS`, fixed-width fields, optional fraction, then `Z`, `+hh:mm`, `+hhmm` or `+hh`); the
  offset is applied, so the memory files on the instant written; any other
  spelling is `invalidParams` at `$.event_time`), `impatient`, and
  `classificationScheme` (`udc` default or `mdcc`; open defect: see §17).
- **Behavior:** `impatient: true` requests inline semantic indexing;
  omitted/false uses the background encode path. An omitted
  `sensitivity` files `normal`, and an explicit tier is filed as given,
  with or without a live sensitivity grant: a grant lifts reads and never
  raises a filing's tier. Both ports.
- **Output (§3.5):** The text is exactly `filed memory <uuid>`, the
  minted memory ID, with no second line, live grant or not. `data`:
  `memory_id`; `placement: {wing}` if `wing` was omitted; `sensitivity` (the
  tier filed, `normal`) if omitted; `event_time` (the stored event time, an
  ISO instant) if omitted.
- **Errors:** Decode-stage faults (§7.3, §16.1) are JSON-RPC
  `invalidParams`, code `-32602`, in both ports.
  A missing `subject` is the shared decoder's `Missing required argument 'subject'.`.
  An empty `subject` (empty after trimming whitespace) and a `subject` longer
  than 120 grapheme clusters, counted after trimming, are refused at path
  `$.subject` with the message `exceeds the subject length contract` and the
  correction `provide at most 120 grapheme clusters` (ruled 2026-10-05). The length message carries no count, so a caller compresses the
  subject and retries rather than reading a target length off the error. An
  `estate_id` naming another estate returns `isError: true`, code
  `invalid_argument`, not retryable, with the text `The requested estate is not
  available to this caller.`; the check runs before any other refusal the runner
  makes. A `sensitivity` of `null` or any value other
  than the four tier names is an `invalidParams` fault in both ports;
  omit the key to file `normal`. Other parameter faults follow the
  standard JSON-RPC error boundary (§16.1). A failed read of the filed
  memory's wing and room names is a refusal, never the memory with an empty
  wing and room: `isError: true`, code `estate_unavailable`, "The memory's
  placement is unavailable in the selected estate.", not retryable, no
  `recovery`, in both ports. The memory is already filed when this refusal is
  returned.
- **Sample:** None recorded in this document.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

### 6.3 Tier 3: Assertion

#### `moot_file_fact`

- **Purpose:** File one structured fact.
- **Input:** Required: `subject`, `predicate`, `object`; optional
  `source_memory_id`, `event_time` (an instant (accept set, §16.1, no fractional seconds: `YYYY-MM-DDTHH:MM:SS`, fixed-width fields, then `Z`, `+hh:mm`, `+hhmm` or `+hh`)), `estate_id`.
- **Behavior:** Filing time is server-assigned. `subject` is trimmed of
  leading and trailing whitespace before validation.
- **Output:** Live reply text, both ports, pinned by the shared fixture (case
  `file_fact.default`): `Filed fact.` `data` (§3.5): `fact_id`,
  `state`, and `event_time` (the filing time) if omitted.
- **Errors:** A `subject` that is empty, or longer than 120 grapheme clusters,
  after trimming (the unit both ports count) is refused at decode, in both
  ports, as a JSON-RPC `-32602` error at `$.subject`, with the text
  `Argument 'subject' must contain 1–120 characters.` The `isError: true` form
  that the ruling specifies (code `invalid_argument`, not retryable, the same
  text) is `BUG K-179`, held (§ 17): neither port produces it, and this pair
  claims no fix. A `source_memory_id` that does not exist
  or sits above the caller's sensitivity ceiling returns `isError: true`,
  code `source_unavailable`, not retryable, and files nothing; an `estate_id`
  naming another estate returns code `invalid_argument` (§ Knowledge and
  journal refusals). Other parameter faults follow the standard JSON-RPC
  error boundary (§16.1).
- **Sample:** None recorded in this document.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

#### `moot_link_memories`

- **Purpose:** Link two memories with a labeled tunnel.
- **Input:** Required `from_id`, `to_id` (UUIDs) and `relationship`, one of
  `blocks`, `contradicts`, `covers`, `derives_from`, `elaborates`,
  `exemplifies`, `extends`, `precedes`, `references`, `refines`, `relates`,
  `responds_to`, `supersedes`, `supports`, `validates`; optional `proposed`
  (defaults false), `confidence`, `evidence`.
- **Behavior:** Behavioral contract: [ARIA_MCP_SPEC.md](ARIA_MCP_SPEC.md).
- **Output (§3.5):** Text `Linked memories with tunnel <tunnel_id>.`,
  or with `proposed: true` `Proposed tunnel <tunnel_id>; review it with
  moot_review_tunnel.`. `data`: `tunnel_id`, and `lifecycle` if `proposed` was
  omitted.
- **Errors:** An `estate_id` naming another estate returns `isError: true`, code `invalid_argument`, "The requested estate is not available to this caller.", not retryable, checked first among the runner's refusals (§7). Unresolved IDs trigger the coaching hint (§12.5);
  otherwise standard JSON-RPC errors (§16.1).
- **Sample:** None recorded in this document.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

## 7. Lifecycle family

Refusals on the memory-mutation operations (`moot_update_memory`,
`moot_withdraw_memory`, `moot_erase_memory`, `moot_confirm_memory`,
`moot_move_memory`, `moot_link_memories`, `moot_review_tunnel`), both ports:
an `estate_id` naming another estate is refused first after decode, before
every other refusal the runner makes (the user-only `accept`, `confirm` and
activation refusals and `memory_not_found` included), with `isError: true`,
code `invalid_argument`, "The requested estate is not available to this
caller.", `retryable: false`; a mutation the estate's lifecycle gate refuses for the memory's current state
is `gate_refused` (`retryable: false`) with the phrase from the shared gate
table, prefixed by the verb, e.g. `"reject failed: cannot reject an active
memory; contest or withdraw it first"`. Every other lower failure is
`mutation_unavailable` with its fixed message. A mutation that committed is
never refused because its derived container-centroid fold lost a race
(GENIUSLOCUSKIT_SPEC 4.65.0).

### 7.1 Tier 1: Circulation

#### `moot_withdraw_memory`

- **Purpose:** Soft-remove a memory from active circulation.
- **Input:** Required `memory_id`; optional `reason`.
- **Behavior:** Behavioral contract: [ARIA_MCP_SPEC.md](ARIA_MCP_SPEC.md).
- **Output (§3.5):** Text `Withdrew memory.`; `data` is `{}`.
- **Errors:** An `estate_id` naming another estate returns `isError: true`, code `invalid_argument`, "The requested estate is not available to this caller.", not retryable, checked first among the runner's refusals (§7). Otherwise standard JSON-RPC errors (§16.1).
- **Sample:** None recorded in this document.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

#### `moot_move_memory`

- **Purpose:** Reanchor the drawer.
- **Input:** Required `memory_id` and `room` (the location); optional
  `wing`. Open defect, both ports: the public lane requires `wing`
  (`Sources/AriaMCP/AriaV2MoveMemoryRequest.swift:18-19`,
  `rust/src/v2/memory_mutations/v2_move_memory_request_impl.rs:13-14`); only the stable first-party
  provider fills an omitted `wing` from the memory's current wing (Swift
  `Sources/AriaMCP/FirstPartyProviderExecutor+DispatchAdmitted.swift:134-154`; Rust
  `rust/src/first_party_provider/` on the authenticated entry, § 14.1); §17.
- **Behavior:** Behavioral contract: [ARIA_MCP_SPEC.md](ARIA_MCP_SPEC.md).
- **Output (§3.5):** Text `Moved memory.`; `data` is `{}` on every
  lane.
- **Errors:** An `estate_id` naming another estate returns `isError: true`, code `invalid_argument`, "The requested estate is not available to this caller.", not retryable, checked first among the runner's refusals (§7). With no `wing` given, a failed placement (stored-wing) read returns `mutation_unavailable` ("The requested mutation is unavailable in the selected estate.") in both ports. Otherwise standard JSON-RPC errors (§16.1).
- **Sample:** None recorded in this document.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

### 7.2 Tier 2: Belief

#### `moot_update_memory`

- **Purpose:** Apply one belief mutation to a memory.
- **Input:** Required `memory_id` and `mutation`; optional `note`, and the
  value the mutation names: `subject` (1–120, required exactly for
  `set_subject`), `sensitivity` (for `correct_sensitivity`), `exportability`
  (`private` or `public`, for `correct_exportability`). Open defect, both
  ports: `note` with `mutation: confirm` is refused at decode
  (`Sources/AriaMCP/AriaV2UpdateMemoryRequest.swift:79-83`,
  `rust/src/v2/memory_mutations/v2_update_memory_request_impl.rs:44-49`; §17). Mutations are
  `confirm`, `reject`, `contest`, `resolve`, `supersede`, `revive`, `accept`,
  `set_subject`, `correct_sensitivity` and `correct_exportability`.
- **Behavior:** Behavioral contract: [ARIA_MCP_SPEC.md](ARIA_MCP_SPEC.md).
- **Output (§3.5):** Text `Updated memory.`; `data` is `{}`.
- **Errors:** An `estate_id` naming another estate returns `isError: true`, code `invalid_argument`, "The requested estate is not available to this caller.", not retryable, checked first among the runner's refusals (§7). A mutation the audit gate refuses for a stated reason returns
  `isError: true`, code `gate_refused`, not retryable, with the gate's phrase,
  both ports (5.40.1). Rejecting an accepted memory reads `reject failed:
  accepted memories are audit-grade and cannot be rejected or erased by an
  agent; supersede or withdraw it instead; only the estate owner can remove it;
  ask the owner rather than act for them`. For `mutation=set_subject`: a missing `subject` argument
  is a JSON-RPC `invalidParams` error. The `subject` is trimmed of
  leading and trailing whitespace first, then checked. A `subject` that is empty
  after trimming is refused as a JSON-RPC `invalidParams` error, code `-32602`,
  at path `$.subject`, with the message `"Argument 'subject' must not be empty."`.
  A `subject` longer than 120 grapheme clusters after trimming is refused the
  same way, with the message `"Argument 'subject' exceeds the subject length
  contract."`, in both ports. The stored value is the trimmed one. When `subject` is absent the message is
  `"mutation 'set_subject' requires 'subject'."`. The refusal
  carries no count, so a caller compresses the subject and retries rather than
  reading a target length off the error. A non-user caller's `accept`
  (refused before any read) and its `confirm` of a readable proposal return
  `isError: true` with code `invalid_argument`, `retryable: false`, and `data`
  `{code: "invalid_argument", path: "$.mutation", message}`, on every lane
  that reaches the gate and in both ports (a first-party call under a
  restrictive recall policy gets `recall_policy_restricted` first, before
  the operation reads anything; a trusted-user session on a no-grant call, the Rust provider's
  manager session included, is not refused); the messages are "Memory acceptance is
  user-only: the authenticated caller may not use mutation 'accept'." and
  "Confirming a proposed memory is user-only: the authenticated caller may
  confirm only a memory that is not a proposal." (§ Security boundaries for
  review, lenses, and memory reads). Other parameter faults follow the
  standard JSON-RPC error boundary (§16.1).
- **Sample:** None recorded in this document.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

#### `moot_confirm_memory`

- **Purpose:** Shortcut for the confirm mutation.
- **Input:** Required `memory_id`; optional `note`. Open defect, both ports:
  the input schema does not declare `note`, and the confirm mutation refuses
  it because the lower confirmation verb does not persist it
  (`Sources/AriaMCP/AriaV2UpdateMemoryRequest.swift:79-83`,
  `rust/src/v2/memory_mutations/v2_update_memory_request_impl.rs:44-49`; §17).
- **Behavior:** Behavioral contract: [ARIA_MCP_SPEC.md](ARIA_MCP_SPEC.md).
  Only the trusted user identity may confirm a proposed memory (pending, or
  trust proposed and not accepted); any caller that reaches the gate may
  confirm one that is not a proposal. A first-party call under a restrictive
  recall policy confirms nothing, proposal or not: it gets
  `recall_policy_restricted` (§ Security boundaries for review, lenses, and
  memory reads).
- **Output (§3.5):** Text `Confirmed memory.`; `data` is `{}`.
- **Errors:** An `estate_id` naming another estate returns `isError: true`, code `invalid_argument`, "The requested estate is not available to this caller.", not retryable, checked first among the runner's refusals (§7). A non-user caller confirming a readable proposal is refused with
  "Confirming a proposed memory is user-only: the authenticated caller may
  confirm only a memory that is not a proposal.", `isError: true`, code
  `invalid_argument`, `retryable: false`, `data`
  `{code: "invalid_argument", path: "$.memory_id", message}`, on every lane
  that reaches the gate and in both ports (a trusted-user session on a
  no-grant call, the Rust provider's manager session included, is not
  refused). A first-party call under a restrictive recall policy is refused
  by name with `recall_policy_restricted` ("The active recall policy does not
  permit this operation."), before the operation reads or writes anything;
  otherwise standard JSON-RPC errors (§16.1).
- **Sample:** None recorded in this document.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

### 7.3 Tier 3: Disposition

#### `moot_erase_memory`

- **Purpose:** Erase a memory and its lineage where permitted.
- **Input:** Required: `memory_id`, `reason`, `confirmation: true`. Open
  defect, both ports: `reason` is optional, and an erase without it is not
  refused (`Sources/AriaMCP/AriaV2EraseMemoryRequest.swift:26`,
  `rust/src/v2/memory_mutations/v2_erase_memory_request_impl.rs:12`, `:23`); §17.
- **Behavior:** Confirmation absent or false triggers the coaching hint
  (§12.5). A memory that was ever accepted is never erased, even after it was
  contested, superseded or withdrawn (5.40.0; ARIA_MCP_SPEC
  § 12.4, LOCUSKIT_SPEC § S-3 protects the row). A lineage member that was ever
  accepted is kept and listed in `refused_sibling_memory_ids`. The tombstone
  follows Bob's sensitivity rule (5.45.0; LOCUSKIT_SPEC B-8c, ARIA_MCP_SPEC
  § 9.2): the target is resolved by identity only and the caller's unlock goes
  to the storage tombstone; a record above it (the target or a sibling) is
  skipped and counted, never named and never `memory_not_found`. An
  exportable-only caller's posture goes down with it (5.46.0, Swift): a
  non-public target is `memory_not_found`, a non-public lineage sibling is
  skipped and counted, never named. The Rust port has no exportable-only
  setting.
- **Output:** Reply distinguishes full and partial lineage tombstoning
  (§11.11). The text is `Tombstoned memory.`, `Partially tombstoned memory;
  …` or `Tombstoned nothing for memory; …`, each with its count clauses and
  no memory ID (§3.5). `structuredContent.meta` always carries
  `tombstonedCount` (records
  tombstoned), `skippedAboveUnlock` (records above the caller's unlock) and
  `skippedNotExportable` (records skipped as not public to an exportable-only
  caller; always 0 in Rust), all integers. `data` carries
  `refused_sibling_memory_ids` and `outcome`, a closed vocabulary (5.46.0):
  `tombstoned` (the target and every sibling within reach tombstoned),
  `tombstoned_partially` (the target tombstoned, a sibling refused or skipped),
  `nothing_tombstoned` (the target itself skipped; `tombstonedCount` 0).
- **Errors:** An `estate_id` naming another estate returns `isError: true`, code `invalid_argument`, "The requested estate is not available to this caller.", not retryable, checked first among the runner's refusals (§7). A target that was ever accepted returns `isError: true`, code
  `gate_refused`, not retryable, both ports byte-identical, with the message
  `erase failed: this memory was accepted, and accepted memories are audit-grade: no agent confirmation can erase one, even after it is contested, superseded or withdrawn; only the estate owner can remove it; ask the owner rather than act for them`. Nothing is
  erased. Both ports recognise the refusal by its type, GeniusLocusKit's
  `VerbError.everAcceptedRefused` / `EverAcceptedRefused` (5.43.0), never by
  its text. An absent target keeps `memory_not_found`; a target above the
  caller's unlock is a success with outcome `nothing_tombstoned`,
  `meta.tombstonedCount` 0 and `meta.skippedAboveUnlock` 1 (5.46.0); any other
  estate failure keeps
  `mutation_unavailable`. Otherwise standard JSON-RPC
  errors (§16.1).
- **Sample:** Erasure result grammars in §11.11.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

#### `moot_retire_fact`

- **Purpose:** End an assertion's active standing.
- **Input:** Required `fact_id` (UUID); optional `reason`.
- **Behavior:** Behavioral contract: [ARIA_MCP_SPEC.md](ARIA_MCP_SPEC.md).
- **Output:** Live reply text, both ports, pinned by the shared fixture (case
  `retire_fact.default`): `Retired fact.` `data` is `{}` (§3.5). Retiring is
  idempotent: a fact the caller can see that is already retired (withdrawn,
  superseded, declined or expired) answers success, case
  `retire_fact.already_retired`: `Fact already retired.` `data` is
  `{"lifecycle": "<label>"}`, the fact's lifecycle label as fact timeline
  writes it (`retired(B)`, `retired(C)` or `unknown(<raw>)`). Nothing is written: no state change, no audit row, and a
  `reason` given with the call is not recorded. Status: not built; today both
  ports refuse an already-retired fact with the hidden-fact refusal below.
- **Errors:** A fact that does not exist or is hidden from the caller, or an `estate_id` naming another estate, returns `isError: true`, code `invalid_argument` ("The target fact is not available to this caller." / "The requested estate is not available to this caller."), not retryable; the fact is not retired (§ Knowledge and journal refusals). A retired fact above the caller's ceiling is hidden, so it gets this refusal and its state is never reported. Otherwise standard JSON-RPC errors (§16.1).
- **Sample:** None recorded in this document.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

#### `moot_review_fact`

- **Purpose:** The user's review of one provisional extracted fact (5.15.0,
  contract 2.0.0 C17).
- **Input:** Required `fact_id` and `decision` (`accept` or `decline`);
  optional `note`, optional `estate_id`. Field parity with
  `moot_review_tunnel` except `endorse`, which has no fact form.
- **Behavior:** `accept` clears the fact's provisional state (GLK
  `acceptKGFact`, audit reason `accepted`); the fact stays in recall.
  `decline` retires it through the retire path with the decline recorded
  (audit reason `declined`, or `declined: <note>`). The writer recorded in
  the audit row is the entry point's identity: the hosting binary on the
  public lane, `FirstPartyProvider` on the first-party lane, as for
  `moot_retire_fact`.
- **Output:** Live reply text, both ports, pinned by the shared fixture
  (cases `review_fact.accept` and `review_fact.decline`): for `accept`,
  `Accepted fact.`; for `decline`, `Declined and retired fact.` `data` is `{}`
  (§3.5).
- **Errors:** A fact that does not exist or is hidden from the caller returns
  `isError: true`, code `invalid_argument`, as `moot_retire_fact`. A visible
  fact that is not provisional (manual, already accepted, or stored before
  review) returns `isError: true`, code `fact_not_provisional`, not
  retryable; nothing is written (§ Knowledge and journal refusals).
  Otherwise standard JSON-RPC errors (§16.1).
- **Sample:** None recorded in this document.
- **Conformance:** `FactReviewToolTests` (Swift) and
  `fact_review_tool_tests.rs` (Rust).

#### `moot_review_tunnel`

- **Purpose:** Review a proposed tunnel.
- **Input:** `tunnel_id`, `decision` (`accept`, `reject`, `endorse`),
  optional `note`, optional `estate_id`.
- **Behavior:** Only proposed tunnels are accepted, and only by the trusted
  user identity. Reviewer identity comes from trusted context; caller-supplied
  `reviewed_by` is rejected.
- **Output (§3.5):** `endorse`: text `Endorsed tunnel.`, `data`
  `{new_endorser, distinct_endorsers, contested}`. An agent's verdict (an
  objection): text `Recorded an objection to the tunnel.`, `data` `{withdrawn,
  contested}`. The user's verdict: text `Reviewed tunnel.`, `data` `{}`.
- **Errors:** An `estate_id` naming another estate returns `isError: true`, code `invalid_argument`, "The requested estate is not available to this caller.", not retryable, checked first among the runner's refusals (§7). A review the estate will
  not apply (an unknown tunnel, an above-ceiling tunnel, an endpoint that is
  missing, unreadable or outside the caller's visibility, or `endorse` on an
  edge that is not proposed) is the operational refusal
  `mutation_unavailable` ("The requested mutation is unavailable in the
  selected estate.", `retryable: false`) in both ports; the wording is
  identical for every cause so none can be oracled. A non-user reviewer's
  `accept` is refused with "Edge activation is user-only: the authenticated
  reviewer may use 'endorse' or 'reject'.", `isError: true`, code
  `invalid_argument`, `retryable: false`, `data`
  `{code: "invalid_argument", path: "$.decision", message, allowed: ["endorse",
  "reject"]}`, on every lane that reaches the gate and in both ports (a
  first-party call under a restrictive recall policy gets
  `recall_policy_restricted` first, before the operation reads anything; a trusted-user session
  on a no-grant call, the Rust provider's manager session included, is not
  refused). Otherwise standard JSON-RPC errors (§16.1).
- **Sample:** None recorded in this document.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

## 8. Lenses family

Every lens is read-only. Findings that name memories use canonical candidate
citations or directly hydratable drawer IDs. Zero results trigger the lens
coaching hint (§12.5). Unless an entry says otherwise, each lens carries
the same four template values. Behavior: read-only, with the behavioral
contract in [ARIA_MCP_SPEC.md](ARIA_MCP_SPEC.md). Errors: standard
JSON-RPC errors (§16.1), and one refusal beyond them: an `estate_id` naming
another estate returns `isError: true`, code `lens_unavailable`, "The requested
estate is not available to this caller.", not retryable, in both ports
(ARIA_MCP_SPEC.md § 7.3). A failed tunnel or fact read, a quiesced or
draining estate included, returns `isError: true`, code `lens_unavailable`,
"The requested lens operation is unavailable in the selected estate.", not
retryable, in both ports. Sample: none recorded in this document.
Conformance: covered by the §16.2 and §16.3 suites. Per-lens entries
below record the Purpose, Input, and Output facts.

### 8.1 Tier 1: Climate

#### `moot_lens_theme_weather`

- **Purpose:** Rising and fading themes.
- **Input:** No arguments beyond `estate_id` (§3.2).
- **Output:** Lens reading per the family rule above.

#### `moot_lens_drift`

- **Purpose:** Structural change over time.
- **Input:** Required `splitAt`, an instant
  (accept set, §16.1: `YYYY-MM-DDTHH:MM:SS`, fixed-width fields, optional fraction, then `Z`, `+hh:mm`, `+hhmm` or `+hh`).
- **Output:** Lens reading per the family rule above.

#### `moot_lens_rhythm`

- **Purpose:** Temporal cadence and FFT-derived periods.
- **Input:** Required `bit` (0–255), `bucketSeconds`, `bucketCount`,
  `endingAt` (an instant (accept set, §16.1: `YYYY-MM-DDTHH:MM:SS`, fixed-width fields, optional fraction, then `Z`, `+hh:mm`, `+hhmm` or `+hh`)); optional `topK` (open defect: see §17).
- **Output:** Lens reading per the family rule above.

#### `moot_lens_constellation`

- **Purpose:** Cluster structure.
- **Input:** Required `wing`.
- **Output:** Lens reading per the family rule above.

#### `moot_lens_keystones`

- **Purpose:** Load-bearing memories.
- **Input:** Required `wing`; optional `topK` (an integer or its decimal
  string, default 5, maximum 500) and `keystoneOnly` (a boolean or its string).
- **Output:** Lens reading per the family rule above.

#### `moot_lens_bias`

- **Purpose:** Source and confirmation skew.
- **Input:** Optional `reference` (array).
- **Output:** Lens reading per the family rule above.

#### `moot_lens_divergence`

- **Purpose:** Difference between two estates.
- **Input:** Required `comparison_estate_id` (UUID), optional `estate_id`.
- **Output:** Lens reading per the family rule above.
- **Errors:** A `comparison_estate_id` that is not a second estate this
  caller can read (unregistered, or the serving estate's own id) is the
  operational refusal `lens_unavailable` in both ports. The comparison estate
  resolves only from the estates registered with the dispatcher, so a mounted
  estate (Spec § 11.7) is refused as `lens_unavailable` like an unregistered
  one, in both ports. A comparison needs a second estate; an estate compared
  with itself is not a reading. A failed recall or room-name read of either
  estate returns `isError: true`, code `lens_unavailable`, message "The
  requested lens operation is unavailable in the selected estate.",
  `retryable: false`, in both ports.

#### `moot_lens_overlap`

- **Purpose:** Shared structure between two estates.
- **Input:** Required `comparison_estate_id` (UUID), optional `estate_id`.
- **Output:** Lens reading per the family rule above.
- **Errors:** A failed recall of either estate returns `isError: true`, code
  `lens_unavailable`, message "The requested lens operation is unavailable in
  the selected estate.", `retryable: false`, in both ports. A
  comparison estate that is not a second estate this caller can read,
  including the serving estate's own id, is `lens_unavailable` in both ports.
  The comparison estate resolves only from the estates registered with the
  dispatcher, so a mounted estate (Spec § 11.7) is refused as
  `lens_unavailable` like an unregistered one.

### 8.2 Tier 2: Frame

#### `moot_lens_latent_themes`

- **Purpose:** Themes latent in a recalled set.
- **Input:** No arguments beyond `estate_id` (§3.2).
- **Output:** Lens reading per the family rule above.

#### `moot_lens_cohesion`

- **Purpose:** Cohesion of a set.
- **Input:** Optional `dataset_id` (UUID).
- **Output:** Lens reading per the family rule above.

#### `moot_lens_complexity`

- **Purpose:** Entropy and optional mutual information.
- **Input:** Required `fieldA`; optional `fieldB`, `dataset_id` (UUID) and
  `filter` (open defect: see §17).
- **Output:** Lens reading per the family rule above.

#### `moot_lens_concepts`

- **Purpose:** Formal concepts.
- **Input:** Optional `limit` and `recall_limit` (positive integers).
- **Output:** Extents capped at 20 IDs plus overflow in the text preview;
  the structured `extentDrawerIDs` arrays are complete (§11.10).

#### `moot_lens_associations`

- **Purpose:** Association rules.
- **Input:** Optional `dataset_id` (UUID) and `limit`.
- **Output:** Exemplars capped at 5 IDs in the text preview; the
  structured `exemplarDrawerIDs` arrays are complete (§11.10).

#### `moot_lens_apriori`

- **Purpose:** Multi-antecedent Apriori rules.
- **Input:** Optional `limit`; `minSupport`, `minConfidence`, `minLift` and
  `maxK` (open defect: see §17).
- **Output:** Lens reading per the family rule above.

#### `moot_lens_contradiction`

- **Purpose:** Active and proposed contradiction edges.
- **Input:** No arguments beyond `estate_id` (§3.2).
- **Output:** Lens reading per the family rule above.
- **Errors:** A failed tunnel or fact read, a quiesced or draining estate
  included, returns `isError: true`, code `lens_unavailable`, "The requested
  lens operation is unavailable in the selected estate.", `retryable: false`,
  in both ports.

#### `moot_lens_trust_synthesis`

- **Purpose:** Trust-weighted reading of a set.
- **Input:** Optional `limit`.
- **Output:** Lens reading per the family rule above.

### 8.3 Tier 3: Anchor

#### `moot_lens_partial_cue`

- **Purpose:** Completion from a fragment.
- **Input:** Required `anchor_memory_id` (UUID); optional `mode`
  (`feelsLike`, `aboutThis` or `fromThen`) and `limit`.
- **Output:** Lens reading per the family rule above.

#### `moot_lens_free_association`

- **Purpose:** Associative neighborhood of one memory.
- **Input:** Required `wing` and `seed_memory_id` (UUID); optional
  `walkLength` and `k` (decimal strings). `seed_memory_id` reaches the walk as its
  canonical lowercase UUID text in both ports (Swift canonicalizes UUID
  arguments at decode, Rust passes `Uuid::to_string`), so one request walks
  the same path in either port; the recipe matches it against the tunnel
  drawer ids up to letter case (COGNITIONKIT_SPEC, free association).
- **Output:** Lens reading per the family rule above.

#### `moot_lens_successors`

- **Purpose:** Likely successors.
- **Input:** Required `wing` and `anchor_memory_id` (UUID); optional `limit`.
- **Behavior:** The shared estate read resolves the anchor to the drawer's
  stored id text, which is passed unchanged to the existing CognitionKit recipe.
  A missing drawer keeps the canonical caller-text anchor and the recipe's
  traversal, rather than becoming a storage refusal. Ranking, counts and limits
  stay in the recipe; argument validation and admission are unchanged.
- **Output:** Lens reading per the family rule above.
- **Errors:** A failed anchor-identity read returns `isError: true`, code
  `lens_unavailable`, message "The requested lens operation is unavailable in
  the selected estate.", `retryable: false`, in both ports. This conversion
  applies only to that read, not to all recipe failures; missing anchors are
  not read failures. Other family refusals and argument errors are unchanged.

#### `moot_lens_node_motion`

- **Purpose:** Structural movement of one node.
- **Input:** Required `memory_id` (UUID).
- **Output:** Lens reading per the family rule above.

#### `moot_lens_moment`

- **Purpose:** Similar temporal windows.
- **Input:** Required `windowStart`, `windowEnd`, each an instant
  (accept set, §16.1: `YYYY-MM-DDTHH:MM:SS`, fixed-width fields, optional fraction, then `Z`, `+hh:mm`, `+hhmm` or `+hh`); optional array of comparison windows (`comparison_windows`; open defect: the released input schema declares it a string in both ports, and both ports refuse any value, see §17).
- **Output:** Lens reading per the family rule above.

#### `moot_lens_precedence`

- **Purpose:** Audit-derived antecedents.
- **Input:** Required window (`windowStart`, `windowEnd`, each an instant
  (accept set, §16.1: `YYYY-MM-DDTHH:MM:SS`, fixed-width fields, optional fraction, then `Z`, `+hh:mm`, `+hhmm` or `+hh`)), `targetField`, and `targetValue`; optional `k` (open defect: see §17).
- **Output:** Lens reading per the family rule above.

#### `moot_lens_anticipate`

- **Purpose:** Suggested next developments.
- **Input:** Required `targetKind`; optional `limit`.
- **Output:** Lens reading per the family rule above.

## 9. Maintenance family

### 9.1 Tier 1: Renewal

#### `moot_dream`

- **Purpose:** One dreaming/contradiction cycle.
- **Input:** Optional `associates` (`off`, `all` or `recent`, default
  `recent`: the association sweep probes the 50 most recently filed items,
  the whole estate, or nothing) and `now`. `now` is an instant (accept set, §16.1: `YYYY-MM-DDTHH:MM:SS`, fixed-width fields, optional fraction, then `Z`, `+hh:mm`, `+hhmm` or `+hh`), refused otherwise with
  `invalidParams` at `$.now`.
- **Behavior:** Rebuilds matrix state, runs one dreaming/contradiction
  cycle, and files proposed conflict candidates. The cycle's reward step
  reads the recall traces in `[now - tickIntervalMs, now]` (default
  300 000 ms) at the full millisecond, both ports
  ([ARIA_MCP_SPEC.md](ARIA_MCP_SPEC.md) § Explicit dream reward window).
- **Output:** The cycle report, in `structuredContent.data`, both ports:
  `candidatesConsidered`; `proposalsEmitted`, always empty, because the v2
  dream runs REM-ALPHA, which files no proposals, though the field
  stays required; `dreamedTunnelPairs`, always present: the pairs REM-ALPHA
  sent to the dream sink, in report order, each
  `{"sourceDrawerId", "targetDrawerId"}` with the source the canonical smaller
  endpoint (NEURONKIT_INTERFACE `DreamTunnelPair`); `suppressedDuplicates`,
  `belowThreshold`, `contradictionsProposed` and
  `contradictionCandidatesBorderline`; and `subjectsBackfilled`,
  `associationsWritten` and `associationsNonUniqueProbes` only when their step
  ran. The text is `Dreaming cycle completed.` (§3.5).
- **Errors:** Standard JSON-RPC errors only (§16.1).
- **Sample:** None recorded in this document.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

#### `moot_reindex`

- **Purpose:** Rebuild recall indexes.
- **Input:** Optional `lanes` (`all` or `dense`), `scope` (`estate` or
  `wing`) and `wing_id` (UUID, required exactly when `scope` is `wing`).
- **Behavior:** Behavioral contract: [ARIA_MCP_SPEC.md](ARIA_MCP_SPEC.md).
- **Output:** Live reply text, both ports, pinned by the shared fixture (cases
  `reindex.empty` and `reindex.populated`):
  `Rebuilt D dense wings and L lexicons; topics rebuilt in P rooms, owed in Q. Wing LSA is disabled.`
  D, L, P and Q are the receipt's counts (the empty case pins zero counts; the
  populated case pins nonzero counts). The suffix ` Wing LSA is disabled.` is
  the text of the currently built configuration: both lower ports carry an
  immutable wing-LSA-disabled constant (`GeniusLocusKit.wingLSAEnabled` is
  false at `packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/SignalRead/GeniusLocusKit+ScopedLSA.swift:66`;
  `WING_LSA_ENABLED` is false at `packages/kits/GeniusLocusKit/rust/src/scoped_lsa/wing_lsa_enabled.rs:20`).
  The Swift suffix is written at
  `packages/kits/AriaMcpKit/Sources/AriaMCP/AriaV2MaintenanceReply.swift:36`.
  The vectors pin only this disabled-LSA text. The enabled-LSA configuration
  is not exercised by any vector, and no seam exists in this change to enable
  it. `data` (§3.5): `state` plus the shared `maintenance` receipt,
  whose `scope` and `lanes` are present each if omitted. While
  wing LSA is switched off the reindex builds no wing LSA (`all` is the
  lexicon pass alone; `dense` completes without touching a wing) and the
  receipt carries `lsa_lane: "disabled"`. `lsa_lane` is optional in the schema
  and absent while wing LSA is on.
- **Errors:** Standard JSON-RPC errors only (§16.1).
- **Sample:** None recorded in this document.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

### 9.2 Tier 2: Sweeps

#### ~~`moot_distill`~~

Retired. Distillation is now inline via `ContextDistiller` at read time.
Callers should migrate to `moot_recall_distilled`. Calls to this tool return
`methodNotFound`. The tool is absent from `tools/list`.

#### ~~`moot_redistill`~~

Retired. The force-redistill service is removed. Use `moot_recall_distilled` for
on-demand distilled hydration. Calls to this tool return `methodNotFound`.
The tool is absent from `tools/list`.

#### `moot_hunt_contradictions`

- **Purpose:** Contradiction hunt pass.
- **Input:** Optional `limit` (1–1000), `probe_limit`, deterministic `now`,
  `tier` (`1`, `2`, `3`, `all`), `top_k` 1–50, and `estate_id` (UUID)
  (`probe_limit`, `now`, `tier` and `top_k`: open defect, see §17).
- **Behavior:** Default mode may file proposed edges; single-tier mode is
  read-only.
- **Output (§3.5):** Text `Found N contradiction candidates.`, both
  ports. `data`: `analysis_ref` (minted), `expires_at` and `candidates`.
  `expires_at` is an output instant, UTC whole seconds (§ 2.3).
- **Errors:** A foreign `estate_id` is an `isError: true` `invalid_argument`
  refusal, not retryable, with the text "The requested estate is not available to
  this caller.", checked first, after decode, in both ports.
  An estate handle that does not belong to the caller's authorized analysis
  context is an `isError: true` `proposal_mismatch` refusal, not retryable, with
  the text "The requested estate does not match this authorized analysis context.";
  Swift only. The Rust hunt emits no such refusal (open defect, see
  §17). A decode-stage argument fault is a JSON-RPC `invalidParams` error, -32602
  (§16.1). The analysis refusals are `isError: true` with
  `structuredContent.error`: Swift returns `analysis_too_large` when the analysis
  limit is exceeded, retryable true; Rust returns `analysis_unavailable`, retryable
  true, from its analysis path. The codes differ between the ports (open defect, see
  §17).
- **Sample:** None recorded in this document.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

#### `moot_propose_contradictions`

- **Purpose:** Resolve selected contradiction candidates without rerunning
  analysis.
- **Input:** Required `analysis_ref` (opaque reference returned by
  `moot_hunt_contradictions`); required `candidate_ids` (array of 1..1000
  unique non-empty opaque IDs from the same hunt result); optional
  `estate_id` (UUID).
- **Behavior:** Validates the analysis reference against the caller binding
  and authorization revision before filing. A stale reference, a candidate
  ID not belonging to the named analysis, or a changed authorization revision
  returns a typed operational refusal. Both ports file the whole selection in
  one GeniusLocusKit batch transaction (`fileSelectedConflictProposalBatch` /
  `file_selected_conflict_proposal_batch`). Either every selected candidate
  produces its `created`, `existing`, or `settled` outcome, or a `stale` digest
  match on any candidate returns the top-level `proposal_stale` refusal and none
  of the selection is filed.
- **Output (§3.5):** Text `Recorded selected contradiction
  proposals.`, both ports. The success data object, in the released catalog
  shape, has two required members: `expires_at`, the expiry the hunt reported
  for that analysis (an output instant, UTC whole seconds rounded down, § 2.3);
  and `candidates`, one object per entry of `candidate_ids`, in request order
  (the position is the join key). Each candidate object carries `status`
  (`created` / `existing` / `settled`), and for non-settled outcomes
  `tunnel_id` and `lifecycle`. The data object has no
  `results` member and no other member. `expires_at` is the cached hunt expiry,
  not an expiry computed when the proposal runs: a proposal made later than the
  hunt, while the reference is still live, reports the same instant. Once the
  reference has expired the call is refused with `proposal_expired` (below).
- **Errors:** A foreign `estate_id` is an `isError: true` `invalid_argument`
  refusal, not retryable, with the text "The requested estate is not available to
  this caller.", checked before the analysis-reference lookup, in both ports.
  A reference issued to another caller or estate context is an
  `isError: true` `proposal_mismatch` refusal, not retryable, with the text "The
  analysis reference is not valid for this caller or estate."; a missing reference
  keeps the expiry refusal `proposal_expired`. A decode-stage argument
  fault is a JSON-RPC `invalidParams` error, -32602 (§16.1). A storage fault while
  filing (Swift: a thrown GeniusLocusKit error; Rust: a GeniusLocusKit verb failure
  or a poisoned coordinator lock) is an `isError: true` `operation_failed` refusal,
  not retryable, in both ports, and none of the selection is filed. The other reference and
  candidate refusals differ between the ports (open defect, see §17). Swift returns
  `proposal_stale` (retryable true), `invalid_candidate` (retryable false, for a
  candidate ID that does not belong to the analysis) and `proposal_expired` (retryable
  true). Rust returns `proposal_stale` (retryable true), `proposal_expired` (retryable
  true), `proposal_context_mismatch` and `proposal_estate_mismatch` (both retryable
  false, where Swift returns `proposal_mismatch`), `proposal_candidate_unavailable`
  (retryable true, for a candidate ID not available in this analysis, where Swift
  returns `invalid_candidate`) and `proposal_unavailable` (retryable true, which
  Swift does not emit).
- **Sample:** None recorded in this document.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

#### `moot_reclassify_fdc`

- **Purpose:** Audit/repair stored field-density classification anchors using
  the current FDC classifier data version.
- **Input:** Five optional arguments: `estate_id` (UUID), `apply` (boolean,
  default `false`), `mode` (`"suspectOnly"`, `"all"` or `"scorer"`, default
  `"suspectOnly"`, matched case-insensitively after trimming), `limit`
  (integer 1–50000), and `selections` (at most 25 objects, each exactly
  `source_id`, `result_id` and `source_revision_digest`, nonempty strings).
  `selections` is accepted only with `mode: "scorer"`, and `apply: true` in
  that mode requires at least one. An unrecognised `mode` value
  or a `limit` outside 1–50000 returns an invalid-argument refusal. With
  `apply: false` (the default) the run is a dry-run: it classifies every
  active drawer and reports what would change, but writes nothing.
- **Behavior:** Phase A classifies every active drawer in parallel
  (deterministic and pure). Phase B applies repairs serially in scan order.
  `suspectOnly` mode limits repair to drawers whose re-classification
  resolves to the `000` sentinel. `all` mode repairs any changed anchor.
  The estate-wide floor (`aria.fdc.recalced_data_version`) is stamped only
  when `applied && mode == all && no limit && skipped_non_candidate_changes
  == 0` (floor_stamp: `"stamped"`). All other outcomes leave the floor
  unchanged, and `floor_stamp` names the first reason that applies:
  `"dry-run"` (apply is false), `"skipped: limited run cannot update
  estate-wide floor"` (a limit is given), `"skipped: mode=all is required for
  an estate-wide floor"` (mode is not `all`) or `"skipped: changed non-suspect
  anchors remain"` (skipped_non_candidate_changes is above 0). Scorer mode
  always reports `"skipped: learned scorer does not set deterministic floor"`
  and stores no floor. Apply repairs only the primary `udc_code` and `wikidata_qid`;
  `udc_facets` and `wikidata_qids_secondary` are carried forward unchanged.
- **Output (§3.5):** Structured data object in
  `structuredContent.data`. Required fields: `fdc_data_version`,
  `fdc_recalculation_version`, `scanned`, `unchanged`, `empty_content`,
  `candidates`, `updated`, `would_update`, `unclassified_after`,
  `skipped_non_candidate_changes`, `floor_stamp`, `changes` (array, capped
  at 25 entries in scan order), `changes_omitted`. Optional fields: `mode`,
  present if omitted; `estate_recalced_data_version_before`,
  `estate_recalced_data_version_after` (absent when no floor is stored).
  `content[0].text` carries a compact human report truncated at 512 Unicode
  scalars: first line `fdc_reclassify complete.`, a `mode:` line only if
  `mode` was omitted, no estate line, then the version, count and floor
  lines; then `dry_run: pass apply=true to write candidate anchor changes`
  when `apply` is false; then, when non-suspect anchors were skipped, a
  `note:` line:
  `note: mode=suspectOnly left N changed non-suspect anchor(s) untouched;
  rerun with mode=all to reset every changed active drawer from content` if
  `mode` was omitted, else `note: N changed non-suspect anchor(s) left
  untouched; rerun with mode=all to reset every changed active drawer from
  content`; last, when `changes` is not empty, `changes:` then one line
  `  <id>: <old_code> [<old_qid>] -> <new_code> [<new_qid>]` per change (a
  side with no QID shows its code alone) and `  ... N more` when
  `changes_omitted` is above 0. With `mode: scorer` the text is the single
  line `Learned FDC suggestions: N; applied: M.` (N `candidates`, M
  `updated`) and `data` carries the required fields only, with no `mode` and
  no `estate_recalced_*`; on an apply each `changes[]` row's `id` is its
  unique join key and the row carries no `result_id` or
  `source_revision_digest` (dry-run rows keep both). Use
  `structuredContent.data` for programmatic assertions.
- **Errors:** Standard JSON-RPC errors (§16.1). Invalid `mode` or
  out-of-range `limit` (outside 1 to 50000) returns code `-32602` (invalidParams).
  With `mode: scorer`, a `limit` above 500 returns `isError: true`, code
  `invalid_scored_limit`, not retryable, `Scorer review limit must be at most
  500.` An apply whose
  selections name one source under two results returns `isError: true`, code
  `invalid_scored_selection`, not retryable, `Apply may select each source
  once; a source was named under two results.`; a scorer dry run carrying
  selections, the same code, `A dry run takes no selections; send selections
  only with apply: true.`; an apply selection naming a source the caller
  cannot see, the same code, `Apply requires explicit visible result and
  source revision selections.` Empty selections and more than 25 are
  decode-stage `-32602` (`Explicit selections are required to apply.`, `At
  most 25 selections are allowed.`). Both ports.
- **Sample:** None recorded in this document.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

#### ~~`moot_run_adornment_pass`~~ (retired, Encoder Rerank Program)

Retired with the adornment store. The name is unknown to both ports;
`tools/call` returns the standard unknown-tool error (§ 16.1). The
`MOOTX01_MINT_TOOLS` launch gate no longer exists.

#### ~~`moot_register_adornment_minter`~~ (retired, Encoder Rerank Program)

Retired with the adornment store. The name is unknown to both ports;
`tools/call` returns the standard unknown-tool error (§ 16.1).

#### `moot_migration_run`

- **Purpose:** Derive and benchmark migration branches.
- **Input:** Required `corpusName` (string), `entries` and `plans`
  (arrays).
- **Behavior:** Behavioral contract: [ARIA_MCP_SPEC.md](ARIA_MCP_SPEC.md).
  The run marks each disqualified branch and never promotes or discards one.
  A disqualified candidate stays Active, and counts against the estate's
  64-active-branch cap, until a discard-only `moot_migration_confirm` releases it.
- **Output:** Live reply text, both ports, pinned by the shared fixture (case
  `migration_run.default`): `moot_migration_run completed.` `data` (§3.5): `reports`, `rankings` and `disqualified` (each row keyed by
  `branch_id`, rankings and disqualified rows also by `plan_name`), and
  `winner_branch_id` when a winner was ranked.
- **Errors:** Standard JSON-RPC errors only (§16.1). An empty plan (the recipe
  needs at least one branch) or any other lower failure is the operational
  refusal `orchestration_unavailable` ("The selected typed orchestration
  operation is unavailable.", `retryable: true`) in both ports.
- **Sample:** None recorded in this document.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

#### `moot_migration_confirm`

- **Purpose:** Confirm one previously returned migration candidate, or discard
  disqualified candidates when no winner is named.
- **Input:** No required key. Optional `winner_branch_id` (UUID) and optional
  `discard_branch_ids` (array of UUIDs). With a winner, the winner is promoted and
  any `discard_branch_ids` are discarded after the promotion. Without a winner
  (discard-only), `discard_branch_ids` MUST be a non-empty array of UUIDs. The input
  schema has `required: []` because JSON Schema here cannot express "required when
  the other key is absent"; the requirement is enforced at argument decode. An
  omitted winner with `discard_branch_ids` missing or empty is `invalid_params`
  (-32602), `data.code` `invalid_argument`, `data.path` `$.discard_branch_ids`, in
  both ports, with exactly this message:
  `Argument 'discard_branch_ids' must be a non-empty array of UUIDs when 'winner_branch_id' is omitted.`
- **Behavior:** A disqualified branch result triggers the coaching hint
  (§12.5). A discard-only call promotes nothing and releases only branches
  `moot_migration_run` marked disqualified; a repeated discard-only call reports
  `already_discarded` for the ids already released. A by-id confirmation that
  names a won branch among the discards changes nothing.
- **Output:** Live reply text, both ports, pinned by the shared fixture (case
  `migration_confirm.default`): `moot_migration_confirm completed.` `data`
  (§3.5): `status` (`promoted` or `discarded`) and `discard_outcomes`
  (one `{branch_id, status}` per distinct listed id, sorted by id text;
  `status` is `discarded`, `already_discarded`, `winner_skipped`, `unknown` or
  `failed`), both always present.
- **Errors:** Standard JSON-RPC errors only (§16.1), plus two operational refusals,
  both `orchestration_unavailable`, both leaving every branch unchanged.
  Winner side: an unknown winner, a disqualified winner (marked, still Active) or a
  terminal (won, merged or discarded) winner is the fixed message "The selected typed
  orchestration operation is unavailable.", `retryable: true`, in both ports.
  Discard side: when CognitionKit refuses a listed discard id, the refusal `message`
  is CognitionKit's action text, `retryable: false`. The texts are
  `discard unknown branch <id>` and `discard branch <id> that is not disqualified`
  (discard-only call), and `discard branch <id> in terminal status <status>` (either
  call, `<status>` being `won` or `merged`). `<id>` is the lowercase canonical UUID
  and `<status>` is lowercase. When several ids would be refused, the first in
  sorted id-text order is named. With a winner named, an unknown listed id is not
  refused: it is reported as `unknown` in `discard_outcomes`. This is the one
  orchestration refusal whose text is not fixed, because it names only ids the caller
  supplied and their status.
- **Sample:** None recorded in this document.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

## 10. Utility family

### 10.1 Tier 1: Presence

#### `moot_estate_ping`

- **LSA backstop declaration:** when the estate's drawer-row count reaches
  GeniusLocusKit's hardcoded LSA retrain document backstop (10,000,000), the
  data carries `lsa_retraining_degraded`, a string that says the estate is
  degraded due to size and the dense basis no longer retrains. Omitted under
  the backstop. Present in both ports' output schema.
- **Purpose:** Resolve the open estate.
- **Input:** No arguments beyond `estate_id` (§3.2).
- **Behavior:** Never carries the sensitivity advisory (§11.12).
- **Output:** Estate identity and build serial, with optional version-skew
  and update-available lines.
- **Errors:** Standard JSON-RPC errors only (§16.1).
- **Sample:** None recorded in this document.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

#### `moot_help`

- **Purpose:** Discover the callable operations in this incomplete ARIA v2
  build, or inspect one exact operation.
- **Input:** Optional `intent` or `tool`, mutually exclusive; omitting both
  returns the full directory.
- **Behavior:** A supplied `tool` resolves the exact named operation
  descriptor, or an `unknown_operation` refusal when no callable operation
  matches. A supplied `intent` is trimmed and lowercased, then matched
  against each operation's registered intents under the same normalization;
  the result carries the matched operations, which may be empty. With
  neither key, the reply is the full directory: every callable operation
  plus non-callable directory records (recipes and similar entries that
  stay outside `tools/list`, each carrying `callable: false` and its
  callable tools). Supplying both `intent` and `tool` is a conflicting
  argument.
- **Output:** For `tool`: a single operation object (`id`, `name`,
  `description`, `effect`, `input_schema`, `output_schema`, `intents`).
  For `intent`: the intent string plus a matching `operations` array. For
  the directory case: an `operations` array plus a `directory_records`
  array (`recipe_id`, `description`, `callable: false`, `callable_tools`).
  The envelope's `meta` carries `build_id`, `capability_digest`, and
  `completeness: "incomplete"`.
- **Errors:** Standard JSON-RPC errors only (§16.1). Supplying both
  `intent` and `tool` is `invalidParams` (`conflicting_arguments`). A
  `tool` naming no callable operation returns an `unknown_operation`
  refusal, non-retryable, with recovery pointing back to `moot_help`.
- **Sample:** None recorded in this document.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

### 10.2 Tier 2: Orientation

#### `moot_estate_status`

- **Purpose:** The composite estate condition surface.
- **Input:** No arguments beyond `estate_id` (§3.2);
  `teachme: true` returns the full orientation guide (open defect: see §3.2
  and §17).
- **Behavior:** The body carries the sensitivity advisory when a grant is
  in effect (§11.12; open defect: neither port renders it in the status body
  or an orientation guide, see §17); presence depends only on grant state,
  never on estate contents. The body appends the drain report and the rebuild line
  (Bob rulings 2026-08-26); the narrow tools `moot_drain_status` and
  `moot_rebuild_status` remain the cheap machine-polling surfaces.
- **Output:** Additive `signals` capability records as defined below, plus estate counts, subject debt, sync, trace,
  migration/recalculation, modes, protocol, and optional advisory fields,
  plus the appended drain report and rebuild line. The `data` object includes
  the required number `fact_confidence_floor` (5.15.0: the estate's fact
  confidence floor in [0, 1], 0 when unset) and
  a required `fdc_recalculation` field with values `"current"` (stored floor
  matches the current recalculation version), `"missing"` (no floor stored),
  or `"stale"` (floor stored but differs from the current version). The
  `data` object also carries a required `encoders` array, one entry per
  encoder kind and lane of the estate (GeniusLocusKit
  `encoderPlacements(for:)` / `encoder_placements`), empty when no encoder
  is activated: `{kind, lane, model_id, requested_unit, unit,
  fallback_reason?}`, required `kind`, `lane`, `model_id`, `requested_unit`
  and `unit`. `kind` is `span` (the span encoder) or `cross` (the cross
  encoder), each reported for `lane` `recall` and then `bulk`.
  `requested_unit` is the lane's setting (`neural-engine`, `gpu` or `cpu`:
  the estate settings' `encoder.compute_unit` for the recall lane,
  `encoder.bulk_compute_unit` for the bulk lane, both `neural-engine` by
  default). `unit` is where the lane's encoder runs, `neural-engine`, `gpu`,
  `cpu` or `not-loaded`; a bulk lane shares the recall lane's encoder, and
  its unit, while the two settings match, and otherwise reports its own
  encoder or `not-loaded` while none is held. `fallback_reason` is present
  only when one is recorded (the requested unit's refusal on a fallback, or
  the stage reason a cross-encoder load failed with). The Swift port
  reports the Core AI seam's unit and `cpu` for a seam with no unit choice;
  the Rust port's ONNX Runtime encoders report the unit of the provider list
  a session accepted (`neural-engine` or `gpu` through Core ML on Apple
  hardware, `cpu` through the CPU provider). The Rust port has no other
  encoder runtime: CorpusKit's encoder runtime setting accepts only `onnx`
  and refuses any other value, `candle` included. The Swift cross encoder loads at estate
  activation and reads `not-loaded` while loading; the Rust cross encoder
  loads on its first rerank and reads `not-loaded` until then. Key names
  and unit values are identical in both ports. The `data` object also
  carries (5.44.0) a required `fact_models` array, one entry per fact-chain
  model this process has loaded (ModelRuntimeKit `ModelPlacements`,
  the latest load per model, worker children's loads included; process-wide,
  not per estate), empty before any has loaded: `{model, requested_unit,
  unit, fallback_reason?}`, required `model`, `requested_unit` and `unit`.
  `model` is the loader's name (`tiny`, `bonsai heads`, `gliclass finder
  member <dir>`, `arctic selector <dir>`, `gliclass classifier`, `llmlingua`, ...); `requested_unit`
  is the unit it prefers and `unit` the unit it loaded on, each
  `neural-engine`, `gpu` or `cpu`; `fallback_reason` is present only when it
  fell back, each refused rung as `<unit>: <reason>` joined by `; `
  (FACTEXTRACTIONKIT_SPEC § The compute ladder). Protocol
  block per §12.1; sync vocabulary per §12.2; optional advisories per §12.3.
- **Errors:** Standard JSON-RPC errors only (§16.1).
- **Sample:** Protocol-block grammar in §12.1.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

#### `moot_estate_map`

- **Purpose:** Wings and rooms with sensitivity-filtered counts of current memories: untombstoned, bulk-exportable, Cluster A; the same drawers as `moot_estate_status`'s `memory_count`.
- **Input:** No arguments beyond `estate_id` (§3.2).
- **Behavior:** Behavioral contract: [ARIA_MCP_SPEC.md](ARIA_MCP_SPEC.md).
- **Output:** Wing/room map with counts.
- **Errors:** Standard JSON-RPC errors (§16.1). A failed read of the drawers
  or of the wing and room names, a quiesced or draining estate included, is a
  refusal, never a map with empty or partial counts or names: `isError: true`,
  code `estate_unavailable`, "The selected estate could not complete estate
  map.", retryable, in both ports. The cause goes to stderr only.
- **Sample:** None recorded in this document.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

#### `moot_list_lenses`

- **Purpose:** Cognition catalog.
- **Input:** Terse by default; `verbose: true` for full descriptions and
  required arguments.
- **Behavior:** Behavioral contract: [ARIA_MCP_SPEC.md](ARIA_MCP_SPEC.md).
- **Output:** Lens catalog listing. Tools are ordered alphabetically by tool name.
- **Errors:** Standard JSON-RPC errors only (§16.1).
- **Sample:** None recorded in this document.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

#### `moot_list_recipes`

- **Purpose:** Recipe catalog.
- **Input:** Same terse/verbose convention as `moot_list_lenses`.
- **Behavior:** Behavioral contract: [ARIA_MCP_SPEC.md](ARIA_MCP_SPEC.md).
- **Output:** Recipe catalog listing plus additive `signals` capability records.
- **Errors:** Standard JSON-RPC errors only (§16.1).
- **Sample:** None recorded in this document.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

`moot_list_recipes` and `moot_estate_status` expose `signals` records containing
`kind`, `model`, `resolvedModelID`, `supportedScopes`, `resultKind`, `availability`
and optional `reason`. The current implementation advertises `dense` / `ri` / `random-indexing-v1`,
`["estate"]` and `sources`. Available means a registered producer with a published
basis, not assured query vocabulary or complete indexing. Missing discovery names
`no_published_provider`. Discovery does not run provider inference. Future kinds,
scopes and providers require separate qualification.

#### `moot_monitoring_set`

- **Purpose:** Set daemon telemetry monitoring and return only its
  confirmed effective state.
- **Input:** Required `enabled` (boolean).
- **Behavior:** Sets the requested value through the injected
  `MonitoringControl` seam (§14.3), then re-reads the control before
  reporting success. The write is best-effort and cannot self-report
  whether persistence survived, so a nil or mismatched readback renders
  as a refusal rather than an optimistic success.
- **Output (§3.5):** Text `Monitoring saved.`; `data` is `{}` (a
  confirmed readback always equals the argument).
- **Errors:** Standard JSON-RPC errors only (§16.1). Typed operational
  refusals: `monitoring_unavailable` (no monitoring control in this
  daemon context) and `monitoring_unverified` (the write may have
  landed, but its effective state could not be confirmed), the latter
  with recovery pointing to `moot_monitoring_status`.
- **Sample:** None recorded in this document.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

#### `moot_monitoring_status`

- **Purpose:** Read or set monitoring.
- **Input:** None; any argument is an invalid argument (correction
  `Call moot_monitoring_status with an empty arguments object.`). Open
  defect, both ports: the tool only reads
  (`Sources/AriaMCP/AriaV2MonitoringInspection.swift:10`,
  `rust/src/surface/selected_surface_decode.rs:209-216`); setting is reachable only through
  `moot_monitoring_set`; §17.
- **Behavior:** Operates through the injected control seam
  (`MonitoringControl`, §14.3).
- **Output:** Monitoring state.
- **Errors:** Standard JSON-RPC errors only (§16.1).
- **Sample:** None recorded in this document.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

#### `moot_recall_effort_set`

- **Purpose:** Set the server's recall effort, the depth of the
  cross-encoder re-ranker and the keyword lane (ARIA_MCP_SPEC § 8.5.1).
- **Input:** Required `effort`: `low`, `medium`, `high` or `ultra`.
- **Behavior:** Writes the `recall.effort` row of the served estate's
  preferences table and the running kit / coordinator
  (`GeniusLocusKit.setRecallEffort` / `set_recall_effort`), then reads the
  row back. Every later recall on the server runs the level's limits: low
  50 / 30 / 3 and a BM25 list of 64, medium 100 / 60 / 3 and 128, high
  150 / 100 / 3 and 256, ultra 512 / 300 / 3 and 512 (pool / head / spans and
  the BM25 list cap; an estate's `cross_encoder_*` manifest keys replace a
  level value). Effect `write`; a mutation (`ToolMutationInventory` /
  `tool_mutation_inventory`): the installer asks and a frozen serve refuses
  it (`estate_frozen`).
- **Output (§3.5):** `data: {origin, persisted?}` read back after the
  write, `persisted` as in `moot_recall_effort_status`; text `Recall effort
  saved (<origin>).` plus the `persisted` sentence when present.
- **Errors:** invalid argument (`-32602`, `allowed` lists the four levels)
  for any other value, a missing `effort`, or any other key. Typed
  operational refusals: `recall_settings_unavailable` (the server has no
  installed estate; the aria-mcp dev server installs none) and
  `recall_settings_unwritten` (the other row is one the reader refuses, or
  the table could not store the row; nothing is written; recovery:
  `moot_recall_effort_status` with no argument).
- **Sample:** `{"effort": "high"}` → `{"origin": "setting"}`.
- **Conformance:** `AriaV2RecallSettingsTests.swift`,
  `rust/tests/aria_v2_recall_settings_tests.rs`.

#### `moot_recall_effort_status`

- **Purpose:** Show the server's recall effort in force (ARIA_MCP_SPEC
  § 8.5.1).
- **Input:** None; any argument is an invalid argument (`-32602`, correction
  `Call moot_recall_effort_status with an empty arguments object.`).
- **Behavior:** Reads the running kit / coordinator's settings and the
  estate's preferences table; changes neither. Effect `read`; in the frozen
  read set, so a frozen serve answers it, and the installer allows it.
- **Output:** `data: {effort, origin, persisted?}`, `effort` the level in
  force, `origin` `setting` or `default`, `persisted` what the preferences
  table holds (a level, or `refused`) only when that differs from the level in
  force (a command changed the row since serve start); text `Recall effort is
  <level> (<origin>).`, plus `The estate preferences hold <level>, which this
  server takes at its next start.` (or `The estate preferences are refused;
  this server keeps the value above.`) when `persisted` is present.
- **Errors:** Standard JSON-RPC errors only (§16.1).
- **Sample:** `{}` → `{"effort": "low", "origin": "default"}`.
- **Conformance:** As `moot_recall_effort_set`.

#### `moot_recall_candidate_pick_set`

- **Purpose:** Set how the server's cross-encoder re-ranker picks its
  candidates (ARIA_MCP_SPEC § 8.5.1).
- **Input:** Required `candidate_pick`: `score` (the retrieval score, the
  default) or `legacy` (the best rank in any lane, round robin).
- **Behavior:** As `moot_recall_effort_set`, on `recall.candidate_pick`
  (`setCandidatePick` / `set_candidate_pick`). Effect `write`; refused on a
  frozen serve.
- **Output (§3.5):** `data: {origin, persisted?}`, as
  `moot_recall_effort_set`; text `Candidate pick saved (<origin>).` plus the
  same `persisted` sentence.
- **Errors:** As `moot_recall_effort_set`; `allowed` lists `legacy` and
  `score`; the `recall_settings_unwritten` recovery names
  `moot_recall_candidate_pick_status`.
- **Sample:** `{"candidate_pick": "legacy"}` → `{"origin": "setting"}`.
- **Conformance:** As `moot_recall_effort_set`.

#### `moot_recall_candidate_pick_status`

- **Purpose:** Show how the server's cross-encoder re-ranker picks its
  candidates (ARIA_MCP_SPEC § 8.5.1).
- **Input:** None; any argument is an invalid argument.
- **Behavior:** As `moot_recall_effort_status`, on `recall.candidate_pick`.
  Effect `read`; answered on a frozen serve.
- **Output:** `data: {candidate_pick, origin, persisted?}`, as
  `moot_recall_effort_status`; text `Candidate pick is <pick> (<origin>).`
  plus the same `persisted` sentence.
- **Errors:** Standard JSON-RPC errors only (§16.1).
- **Sample:** `{}` → `{"candidate_pick": "score", "origin": "default"}`.
- **Conformance:** As `moot_recall_effort_set`.

#### `moot_jev_judge_set`

- **Purpose:** Turn the optional cloud fact judge (TypeSafe's Jev) off, clear
  its API key, or both (ARIA_MCP_SPEC § 8.5.2). Turning it on and setting the
  key are CLI-only (`mootx01 jev-judge`).
- **Input:** Optional `judge` (`off` only) and `clear_key` (boolean); at least
  one of `judge: off` and `clear_key: true`.
- **Behavior:** Writes the served estate's `fact_judge_jev.switch` row and
  removes its `fact_judge_jev.key` row on a clear
  (`EstatePreferenceTable.setJevJudge` / `set_jev_judge`, which audits each
  row written), then reads the setting back. Effect `write`; a mutation
  (`ToolMutationInventory` / `tool_mutation_inventory`): the installer asks
  and a frozen serve refuses it (`estate_frozen`). Turning the judge off or
  clearing the key stops it at once in a running server.
- **Output (§3.5):** `data: {origin, judge?, key_set?}` read back
  after the write, values as in `moot_jev_judge_status`: `judge` if omitted,
  `key_set` if `clear_key` was omitted. Text `Jev judge saved (<origin>).`,
  then ` Jev judge is <on|off>.` when `judge` is present, ` A key is set.` or
  ` No key is set.` when `key_set` is present, then ` Turning the judge off or clearing the key stops it at once in a running server; turning it on takes effect when the server next builds its fact extractor (at its start, or when fact extraction is turned on).`
- **Errors:** invalid argument (`-32602`): `judge: on`
  (`turning the Jev judge on is CLI-only`, `allowed` `off`, correction
  `Run mootx01 jev-judge on (with --key-stdin to set the key) in a terminal; this tool can only turn the judge off or clear its key.`),
  any other `judge` (`judge must be off`, `allowed` `off`), a `key` argument
  (`Unknown argument 'key'.`, `allowed` `clear_key`, `judge`; the value is
  never echoed), nothing named (`name judge off or clear_key true`, path
  `$`), a wrong type or any other key (shared fixture
  `aria_v2_argument_error_parity.json`). Typed operational refusal
  `jev_judge_unwritten` (the table could not store the rows; recovery:
  `moot_jev_judge_status` with no argument).
- **Sample:** `{"judge": "off", "clear_key": true}` → `{"origin": "setting"}`.
- **Conformance:** `AriaV2JevJudgeTests.swift`,
  `rust/tests/aria_v2_jev_judge_tests.rs` (including the catalog-wide test
  that no operation takes a key-shaped argument).

#### `moot_jev_judge_status`

- **Purpose:** Show whether the Jev judge is on and whether its key is set
  (ARIA_MCP_SPEC § 8.5.2).
- **Input:** None; any argument is an invalid argument (correction
  `Call moot_jev_judge_status with an empty arguments object.`).
- **Behavior:** Reads the served estate's Jev judge rows
  (`jevJudgeState` / `jev_judge_state`); never the key's value. Effect
  `read`; in the frozen read set, so a frozen serve answers it, and the
  installer allows it.
- **Output:** `data: {judge, origin, key_set}`: `judge` `on` or `off`,
  `origin` `setting`, `default` (no row) or `refused` (the row names nothing;
  the judge stays off), `key_set` whether a key row is set.
- **Errors:** Standard JSON-RPC errors; an unreadable table is the typed
  refusal `jev_judge_unavailable` (retryable).
- **Sample:** `{}` → `{"judge": "off", "origin": "default", "key_set": false}`.
- **Conformance:** As `moot_jev_judge_set`.

#### `moot_fact_quality_level_set`

- **Purpose:** Set one fact kind's quality level, a Jev confidence level
  (ARIA_MCP_SPEC § 8.5.3).
- **Input:** Required `kind` (string, one of the 39 fact kinds:
  `FactQualityLevelSetting.kinds` / `FactQualityLevelSetting::KINDS`) and
  required `level` (string, one of `95`, `90`, `85`, `80`, `75`).
- **Behavior:** Writes the served estate's `fact_extraction.level.<kind>` row
  (`EstatePreferenceTable.setQualityLevel` / `set_quality_level`), then reads
  that kind back. Effect `write`; a mutation (`ToolMutationInventory` /
  `tool_mutation_inventory`): the installer asks and a frozen serve refuses it
  (`estate_frozen`). The level takes effect when the server next builds its
  fact extractor.
- **Output (§3.5):** `data: {origin, level?}` for the kind read back:
  `level` (the level in force) only when `origin` is not `setting`. Text
  `Fact quality level saved (<origin>).`, then ` Level in force: <level>.`
  when `level` is present, then ` A level takes effect when the server next builds its fact extractor (at its start, or when fact extraction is turned on).`
- **Errors:** invalid argument (`-32602`): an unknown `kind` (`kind must be a
  fact kind`, path `$.kind`, `allowed` the kinds, correction `Pass one of the allowed kinds; moot_fact_quality_level_status lists every kind with its level.`),
  a `level` outside the set or not a string (`level must be one of 95, 90, 85,
  80, 75`, path `$.level`, `allowed` the levels sorted, correction `Pass one of the allowed levels as a string; moot_fact_quality_level_status shows the current levels.`),
  a missing argument or any other key (shared fixture
  `aria_v2_argument_error_parity.json`). Typed operational refusal
  `fact_quality_level_unwritten` (the table could not store the row; recovery:
  `moot_fact_quality_level_status` with no argument).
- **Sample:** `{"kind": "age", "level": "80"}` → `{"origin": "setting"}`.
- **Conformance:** `AriaV2FactQualityLevelTests.swift`,
  `rust/tests/aria_v2_fact_quality_level_tests.rs`.

#### `moot_fact_quality_level_status`

- **Purpose:** Show every fact kind's quality level (ARIA_MCP_SPEC § 8.5.3).
- **Input:** None; any argument is an invalid argument (correction
  `Call moot_fact_quality_level_status with an empty arguments object.`).
- **Behavior:** Reads the served estate's quality level rows
  (`qualityLevelRows` / `quality_level_rows`). Effect `read`; in the frozen
  read set, so a frozen serve answers it, and the installer allows it.
- **Output:** `data: {levels: [{kind, level, origin}]}` for every kind in kind
  order: `origin` `setting`, `default` (no row; `level` 90) or `refused` (the
  row names no level; `level` 90, and fact extraction stays off until it is
  set); text `Every fact kind is at 90 (default).` or `Every fact kind is at 90 (default) except: <kind> <level>, ….` (a refused kind reads `<kind> refused (fact extraction stays off until it is set)`), then the sentence on when a level takes effect.
- **Errors:** Standard JSON-RPC errors; an unreadable table is the typed
  refusal `fact_quality_level_unavailable` (retryable).
- **Sample:** `{}` → `{"levels": [{"kind": "age", "level": "90", "origin": "default"}, …]}`.
- **Conformance:** As `moot_fact_quality_level_set`.

#### `moot_dataset_stats`

- **Purpose:** Per-column dataset statistics.
- **Input:** Required `dataset_id` (UUID) and optionally one `column`.
- **Behavior:** Behavioral contract: [ARIA_MCP_SPEC.md](ARIA_MCP_SPEC.md).
- **Output:** Live reply text, both ports, pinned by the shared fixture (case
  `dataset_stats.default`): `Dataset statistics are available.` The structured
  `data` is a JSON object with the keys of the catalog output schema
  (`Catalog/operations/dataset_stats.json`, `output_schema.properties.data`):
  required `dataset_id`, `handle_memory_id` and `stats`. `stats` holds, per
  column, `count`, `distinct_count`, `null_count`, `min` and `max`; `min` and
  `max` carry the cell value text of `moot_dataset_query` (§11.9).
  Open defect, `BUG K-159`, both ports: timestamp extrema have the unresolved
  calendar/range difference of the query values; the F3 ruling is pending (§17).
  BUG K-162
  (aggregates): this entry promises a count, a null count, a distinct count and
  numeric min, max, mean and stddev per column under the §11.9 stats grammar.
  The catalog output schema has no `mean` or `stddev`, so the reply does not
  carry them. The promise stays the contract until 1.2 (§8.10, §11.9, §17).
- **Errors:** Standard JSON-RPC errors only (§16.1).
- **Sample:** Stats grammar in §11.9.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

#### `moot_vault_status`

- **Purpose:** Vault configuration and posture.
- **Input:** Required `vaultPath`. No `estate_id`.
- **Behavior:** Behavioral contract: [ARIA_MCP_SPEC.md](ARIA_MCP_SPEC.md).
  Manifest: the tool reads `.moot/export-manifest.json` through <!-- external -->
  VaultKit's codec (`VaultExportManifest.read(vaultURL:)`; Rust
  `VaultExportManifest::read(vault_path)`), which returns `Ok(None)` (Swift
  `nil`) when the vault has no manifest. `note_count` is
  the manifest's entry count, from every writer. `last_export` is the instant
  of the last merge by any writer: an export, a reconcile apply or VaultKit's
  resident service.
- **Output:** Live reply text, both ports, pinned by the shared fixture (case
  `vault_status.default`): `Vault manifest status is available.` The structured
  result is the vault configuration and posture report.
- **Errors:** The call fails when the manifest path is a symbolic link or not
  a regular file, when `.moot` is not a directory inside the vault, or when
  the manifest cannot be decoded. Otherwise standard JSON-RPC errors only (§16.1).
- **Sample:** None recorded in this document.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

### 10.3 Tier 3: Operations

#### `moot_drain_status`

- **Purpose:** Poll registered drains without claiming work.
- **Input:** No arguments beyond `estate_id` (§3.2).
- **Behavior:** Distinguishes no drain from an idle drain. Lanes include
  `dreaming` (the recall-event dreaming queue, a genuine queue drain,
  paid down out-of-band; the benchmarker's encode barrier denylists it)
  and `fact_extraction` (always listed: `pending` is the runnable,
  retrying and blocked work owed to the active recipe, bit 28 clear,
  paid down by the coordinator's bounded batch or the `drain` finisher's
  settle loop; a source the recipe rejected is settled and reported in
  `rejected`, never in `pending`; `state` is `draining` while any drawer
  is owed and `idle` once none are; the benchmarker's encode barrier
  denylists it, and a caller settles an estate on this lane reaching
  `idle`); and `span_encode` (listed whenever the estate's
  embedding provider is `encoder`, loaded or not: `pending` is the count
  of drawers whose bit 27 is clear, so an owed estate never reads as
  idle; detail, when an encoder is registered, `model: <id>` plus
  ` on <unit>` (and ` (fallback: <reason>)` off the requested unit) where
  the encoder reports its placement, or ` on <bulk unit> (bulk lane, not
  loaded)` when the bulk lanes use their own encoder and none is held; otherwise
  `encoder not loaded` when an active encoder is recorded and its model
  did not load, `encoder off: no active encoder recorded` when the
  estate's `encoder_models` registry holds no active row, and `encoder
  off: active encoder record unreadable` when that registry cannot be
  read, and `encoder off: <cause>` when a supplied or loaded encoder
  failed (a load, bulk load or encoding that overran its bound or reported
  the model dead; the cause reads `<step> deadline exceeded (<text>)`,
  `<step> model dead (<text>)` or `<step> failed (<text>)`), the same in both
  ports and read first; the two recorded-row `encoder off` values mean the
  lane is off: there is no substitute encoder and nothing is encoded until an
  active encoder is recorded; a dead lane stays off, reading `encoder off:
  <cause>`, until the estate reopens;
  paid down by the dreaming cycle's bounded batch, which
  attempts encoder activation itself when none is registered, reading the
  recorded row and never seeding one); and
  `facts.vectors` (named by the recall signal id; listed under exactly the
  `span_encode` condition, same detail: `pending` is the count of active
  facts whose kg-fact bit 14 is clear, the facts still owed their two span
  vectors; paid down by the same batch after its drawers); and, while a
  Corpus is registered, the four derived-signal lanes `retrain_basis` (LSA
  basis with RI), `wing_lexicon` (PPMI), `room_topics` (NMF) and
  `lattice_score`, each with a `signal:` detail. `retrain_basis` is asked
  of the Corpus on each call; `wing_lexicon`, `room_topics` and
  `lattice_score` report the duty queue's last census of that debt and its
  age (`signal: ppmi wing lexicon, census 12s ago`), or `pending` 0 and
  `, census pending` before the queue has counted it on this open, so a
  status call never loads the wing and room cohorts.
  Drains are listed in GeniusLocusKit's report order, never re-sorted.
  The same lanes, with the same detail and in the same order, appear in
  `moot_estate_status`'s `drains`.
  A rebuild is not a drain, so it never appears here
  (see `moot_rebuild_status`).
- **Output:** Drain report: `drains: [{name, state, pending, detail?, rejected?}]`.
  `detail` is the lane's kit detail (outcome counts, model, missing
  extractor) and `rejected` the rows the lane settled by rejecting them;
  both are omitted when absent (5.4.0).
- **Errors:** Standard JSON-RPC errors only (§16.1).
- **Sample:** None recorded in this document.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

#### `moot_rebuild_status`

- **Purpose:** The derived-state rebuild operation status.
- **Input:** No arguments beyond `estate_id` (§3.2).
- **Behavior:** Covers reindex backfill and basis retrain plus re-embed,
  whoever triggered it, on both ports (5.11.0: the Rust retrain opens the
  span too). A rebuild is not a drain, so it never appears in
  `moot_drain_status`.
- **Output:** `state: running | idle`; while a basis retrain runs,
  `progress` (additive, absent otherwise): `phase`
  (`training` | `re-embedding` | `publishing`), `model_id` (the trainable
  model ids, comma-joined), `done`, `total` (documents). Same bytes both
  ports; schema in `aria_v2_output_schemas_core.json`.
- **Errors:** Standard JSON-RPC errors only (§16.1).
- **Sample:** None recorded in this document.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

#### `moot_vault_export`

- **Purpose:** Start/execute a vault export.
- **Input:** Required `vaultPath`; optional `scope` (string).
- **Behavior:** Concurrency and completion rules per the
  `moot_vault_import` entry (§6.1).
  Manifest: the export stamps exactly the paths it wrote and merges
  those stamps into `.moot/export-manifest.json` through VaultKit's codec <!-- external -->
  (`VaultExportManifest.merge(_:stampedAt:vaultURL:)`; Rust
  `VaultExportManifest::merge(stamps, stamped_at_epoch_seconds, vault_path)`): read, merge and write
  under `.moot/export-manifest.json.lock`, through a temporary file and a <!-- external -->
  rename. A merge replaces a stamped path's entry whole and keeps every other
  entry, including other writers' entries with their `drawerID`, and every
  unknown top-level key. A legacy manifest (no `version`) is not merged: the
  export writes its notes, leaves that manifest unchanged, and the completed job
  reports the manifest's own `exportedAt`. Each stamp carries the lowercase hex SHA-256 of the file's bytes
  and no `drawerID`, so VaultKit's resident service treats a stamped path by
  the restart classification for stampless paths, not as a certified row
  stamp ([VAULTKIT_SPEC.md](VAULTKIT_SPEC.md) B-7 and the restart classification). The completed job's `note_count` is the number of paths
  this export stamped, not the manifest's entry count. The job checks the
  existing manifest before it writes any note.
- **Output:** Live reply text, both ports, pinned by the shared fixture (case
  `vault_export.default`): `Vault export job <job_id> is running.`, where
  `<job_id>` is the job's lowercase hyphenated UUID, the ID `moot_vault_job`
  polls. `data` (§3.5): `job_id`, `status` (as for
  `moot_vault_import`), and `scope` if omitted. The companion CSV this job
  writes takes its cell text from the value text of §11.9 (pinned
  by `Tests/Conformance/dataset_value_text_parity.json`): a whole float keeps
  `.0` (`1.0`), an exponent float reads `1e+16`, a uuid is lowercase and
  hyphenated, a timestamp is whole seconds ending `Z`, and a blob, json, hlc,
  fingerprint or array cell is an empty field.
  Open defect, `BUG K-159`, both ports: companion-CSV timestamp text has an
  unresolved calendar/range difference at ancient dates and range extremes;
  the F3 ruling is pending (§17).
- **Errors:** The export is refused, and writes nothing, when the manifest's
  `version` is above 2, when the manifest path is a symbolic link or not a
  regular file, when `.moot` is not a directory inside the vault, or when the
  manifest cannot be decoded. Swift: the job fails and writes no note;
  `moot_vault_job` reports it failed, with the error "The requested
  data-mobility operation is unavailable in the selected estate."; the cause
  goes to stderr only. Rust: the call returns
  `isError: true`, code `mobility_unavailable`, writes no note and records no
  job. Otherwise standard JSON-RPC errors only (§16.1).
- **Sample:** None recorded in this document.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

#### `moot_vault_job`

- **Purpose:** Poll a vault job.
- **Input:** Required `job_id` (UUID). No `estate_id`.
- **Behavior:** Behavioral contract: [ARIA_MCP_SPEC.md](ARIA_MCP_SPEC.md).
- **Output:** Live reply text, both ports, pinned by the shared fixture (cases
  `vault_job.running`, `vault_job.complete` and `vault_job.failed`):
  `Vault job <job_id> status is available.` for every state; the state is in
  the structured result, which is running, complete or failed with elapsed
  time, counts, or error.
- **Errors:** Unknown `job_id` returns `isError: true`. A failed Swift export
  or import job reports the error "The requested data-mobility operation is
  unavailable in the selected estate."; the cause goes to stderr only.
- **Sample:** None recorded in this document.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

#### `moot_vault_reconcile`

- **Purpose:** Reconcile vault state against the estate.
- **Input:** Required `vaultPath`; optional `apply` (boolean).
- **Behavior:** Behavioral contract: [ARIA_MCP_SPEC.md](ARIA_MCP_SPEC.md).
  Manifest: the tool reads `.moot/export-manifest.json` through <!-- external -->
  VaultKit's codec. An apply on a manifest that has a `version` merges stamps for the imported paths, stamped
  with the call's instant, by the same merge as `moot_vault_export`, and with
  no `drawerID`, so the resident service treats them by the same restart classification,
  as for an export; a dry run writes nothing. `deleted` lists the manifest paths missing from disk. A
  merge removes no entry from a version 2 manifest, so that list can include
  paths stamped by an earlier export or by another writer; an apply leaves a
  legacy manifest (no `version`) unchanged, so its notes are candidates again on
  the next reconcile. A manifest
  certifies when its `version` is 2 or above. A manifest whose `version` is
  above 2 is read, so a dry run works, but an apply fails before it imports
  anything, leaving the estate, the vault and the manifest unchanged. An
  apply queues the drawers' encode jobs and replies before they are encoded;
  encoding runs in the background. Both ports.
- **Output:** Live reply text, both ports, pinned by the shared fixture (cases
  `vault_reconcile.ready` and `vault_reconcile.applied`): `Vault
  reconciliation complete.` `data` (§3.5): the reconciliation report
  without `applied`: `added`, `modified`, `deleted`, `missing`,
  `import_set_count`, `candidate_count`, `missing_count` and `candidates`
  (the review set, present in a dry run and in an apply), and, only when an
  apply ran the import, `import_report`: `drawers_written`,
  `drawers_updated`, `items_skipped`, `tunnels_created`, `fdc_classified`,
  `fdc_unclassified`, `drawers_skipped_unchanged` and
  `drawers_skipped_tombstoned`.
- **Errors:** The call fails when the manifest path is a symbolic link or not
  a regular file, when `.moot` is not a directory inside the vault, or when
  the manifest cannot be decoded. An apply fails before it imports
  anything, leaving the estate, the vault and the manifest unchanged, when the
  manifest's `version` is above 2. When the vault has no
  `.moot/export-manifest.json`, a dry run or an apply returns `isError: true`, <!-- external -->
  code `vault_manifest_missing`, "No export manifest is available; run
  moot_vault_export first.", not retryable. Otherwise standard JSON-RPC errors
  only (§16.1).
- **Sample:** None recorded in this document.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

#### `moot_read_journal`

- **Purpose:** Read recent entries of this server's own diary, under the fixed
  agent identity `mcp-agent` (both ports; no input selects another agent).
- **Input:** Optional `limit`, `before` and `after`; `before` and `after` are instants (accept set, §16.1, no fractional seconds: `YYYY-MM-DDTHH:MM:SS`, fixed-width fields, then `Z`, `+hh:mm`, `+hhmm` or `+hh`).
- **Behavior:** Behavioral contract: [ARIA_MCP_SPEC.md](ARIA_MCP_SPEC.md).
- **Output:** Live reply text, both ports, pinned by the shared fixture (cases
  `read_journal.empty` and `read_journal.one`): `Read N authorized journal
  entries.`, N the entry count (the fixture pins 0 and 1). The structured
  result is the recent diary entries. Each entry's `written_at` is an output instant, UTC
  whole seconds (§ 2.3).
- **Errors:** An `estate_id` naming another estate returns `isError: true`, code `invalid_argument`, "The requested estate is not available to this caller.", not retryable (§ Knowledge and journal refusals). Otherwise standard JSON-RPC errors (§16.1).
- **Sample:** None recorded in this document.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

#### `moot_write_journal`

- **Purpose:** Append one session-continuity entry to this server's own diary,
  under the fixed agent identity `mcp-agent` (both ports; no input selects
  another agent).
- **Input:** Required `content`; optional `entry_time`, an instant
  (accept set, §16.1, no fractional seconds: `YYYY-MM-DDTHH:MM:SS`, fixed-width fields, then `Z`, `+hh:mm`, `+hhmm` or `+hh`), and `tags`.
- **Behavior:** Behavioral contract: [ARIA_MCP_SPEC.md](ARIA_MCP_SPEC.md).
- **Output:** Live reply text, both ports, pinned by the shared fixture (case
  `write_journal.default`): `Wrote journal entry.` `data` (§3.5):
  `agent_name`, and `written_at` (the filing time, an output instant, UTC
  whole seconds, § 2.3) if `entry_time` was omitted.
- **Errors:** An `estate_id` naming another estate returns `isError: true`, code `invalid_argument`, "The requested estate is not available to this caller.", not retryable (§ Knowledge and journal refusals). Otherwise standard JSON-RPC errors (§16.1).
- **Sample:** None recorded in this document.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

#### `moot_timing_report`

- **Purpose:** Report timing/benchmark instrumentation.
- **Input:** No arguments beyond `estate_id` (§3.2).
- **Behavior:** Present where the generated surface includes it.
- **Output:** Timing/benchmark report.
- **Errors:** Standard JSON-RPC errors only (§16.1).
- **Sample:** None recorded in this document.
- **Conformance:** Covered by the §16.2 and §16.3 suites.

## 11. Shared result formats

Decision basis: the retrieval-shape optimization register (R1–R16).
Behavioral semantics: Spec § 8. This section owns every literal grammar.

### 11.1 Row-grammar rules

These rules apply to S1 (ranked candidate), S2 (unranked memory), S4
(fact), and S5 (edge) rows and make them stable presentation. Machine
parsing uses `structuredContent` (§ 11.10); the text is the AI surface and
audit fallback.

1. **Separator.** The three-character sequence ` · ` (space, U+00B7,
   space). The renderer guarantees it never occurs inside a value: each
   value is normalized one Unicode scalar at a time: CR and LF each become
   one space, a literal `·` (U+00B7) inside a value is replaced with `-`,
   each run of Unicode White_Space collapses to one U+0020, and leading and
   trailing White_Space is trimmed. (S6 tabular values are exempt:
   § 11.9.)
2. **Fixed columns.** Every row shape has a fixed column count. An absent
   optional value renders `-` occupying its whole column: on the S1 row, a
   best span byte-identical to the subject and an absent SSC (Semantic
   Search Candle) each render `-`. A literal `-` inside a real value is
   unambiguous because the placeholder only ever occupies a whole column.
3. **Best span.** The best-span column holds one of two texts. On a span row (the recall surface's match carries a
   `SpanRerankHit` for the drawer) it holds the content's own text over the
   hit's word range [`bestSpanStart`, `bestSpanEnd`), capped at 60 words:
   the renderer hands GeniusLocusKit's span-text accessor (`SpanText.cut`,
   Rust `span_content_version::span_text`) the range `bestSpanStart` ..
   min(`bestSpanEnd`, `bestSpanStart` + 60), the accessor widens the cut to
   whole grapheme clusters, and the text is normalized (rule 1) with no
   other cut. A row whose body the privacy projection withholds (raw
   provenance sensitivity other than 0 or 16; an undeclared raw decodes as
   secret by the fail-closed decode, LOCUSKIT_SPEC:1261, and is presented
   exactly as a secret row) carries no span text. A row
   with no span hit, or whose hit the accessor refuses (content version
   empty or stale, or bounds outside the content's words), holds the body's
   first sentence: after normalization (rule 1), the text through the first
   `.`, `!` or `?` that is followed by a space or ends the value (the whole
   value when there is none), capped at 120 grapheme clusters with no
   ellipsis; a trailing space the cap leaves is dropped. Rule 2's `-` for a
   best span byte-identical to the subject applies to either text. Selected
   source evidence (`moot_recall_shaped`) and composed-recall rows
   (`moot_recall_composed`) carry the whole admitted body instead; this rule
   does not apply to them. Subject: ≤120 by capture contract.
4. **Timestamps** are ISO-8601 with trailing `Z`. **Scores** are `%.4f`,
   never absent on a ranked row, never zero for a genuinely ranked hit.
5. **Ordering.** S1: score-descending under the tie-group contract. S2
   memory list: newest event first at whole milliseconds, ties by memory_id
   ascending. S2 batch get: request order, exactly one
   line per requested id in its request position; a request with a duplicate
   id is refused (`moot_memory_get` Input, §5.3). S4: ordinary path filing-time order, oldest first; canonical
   pages keep their query order (stored source ID, then fact ID). S5: edge filing order.
6. **Caps** append one line ONLY when hit, naming the cap and the
   narrowing argument (e.g. `listing capped at 200 — narrow with room`).
   Open defect, `BUG K-183`, both ports: no surface emits a cap line (§17).
7. **Empty results** render the surface's zero-count header plus at most
   one actionable `hint:` line; never diagnostics.

### 11.2 Canonical candidate text (S1)

```text
found N candidate memories, one per line
<uuid> · <subject> · <best span | -> · <SSC facts | -> · <event time> · <score %.4f>
```

Open defect, `BUG K-181`, both ports: no live reply writes this grammar. The
live S1 text is the count header `found N candidate memory|memories` with any
answer and control lines; the rows are not written as text lines and reach the
text block only inside the serialized-JSON block (Spec § 8, serialized-payload
invariant). The grammar here is the contract until the 1.2 composer (§17).

Singular header: `found 1 candidate memory, one per line`. Behavioral
contract and Sample: Spec § 8.3. Emitted identically by memory search and
precise, shaped, connected, temporal, and walk recall: steering is
scoring, never shape. Federated search renders one section per estate:

```text
estate: <name> [<uuid>]
found N candidate memories, one per line
<rows>
```

Vague recall renders two S1 sections:

```text
found N vague summaries, one per line
<rows>
found M hydrated originals, one per line
<rows>
```

Distilled recall follows each row with text computed inline from its source
content. The continuation is indented by four spaces. Every returned row
has an inline rendering.

```text
found 1 candidate memory, one per line
30B1B3B0-945D-4C07-AE57-53D9FFC9B543 · Evaluation follow-up · Review the proposal on Friday. · - · 2026-01-01T00:07:52Z · 0.5687
    Review the proposal on Friday.
```

The v2 compact text for the same result is `Returned 1 distilled recall
result(s).` followed on the next line by the savings display line. For
this row the distilled rendering equals the content, so the line reads
`🌱 Distilled: ~7 tokens returned vs ~7 original · ~0 saved (0%)` (the
estimator gives 7 for the 30-byte, five-word body).

No acknowledgment or contract-change notice ever precedes results.

`explain: true` on `moot_memory_search` follows each row with the recall
engine's explanation block, two-space indented, before the control lines.
The block is the `RecallHit.explanation` array rendered one line each, in
both ports: the sorted candidate-supply sources (`none` when empty), the
non-zero score columns to two decimals (`final=` when every column is
zero), the effective mode and scoring, a `why:` sentence built from the
query type and the active signals, and, when the dense lane voted, the
signal ids that voted. The structured twin is unchanged by `explain`.

```text
found N candidate memories, one per line
<S1 row>
  sources: <candidate-supply sources>
  score: <contributing score columns>
  mode: <mode> | scoring: <scoring>
  why: <query and active-signal explanation>
```

Encoder evidence is included when the span stage contributes. Retired
record-vector families do not appear in the default build.

Both ports assert the block's lines against the shared vector
`GeniusLocusKit/Tests/Conformance/recall_explainer_fixture.json`.

### 11.3 Control lines (deviation-only, fixed grammar, after the rows)

```text
discrimination: low — top results are within epsilon; treat as effectively unranked. Prefer moot_recall_precise / moot_memory_search (ordering: byRelevanceDesc) for precision, or widen the query.
discrimination: medium — partial separation.
temporal: <window-mode> (<source>, <grab>) window <from>..<to>[ ±Nd]
temporal: loose date-seeking — real-dated memories first; read the answer from each row's event_time
walk: stage=<stage> stoppedEarly=<yes|no>
retrieval: degraded — <stage>[, <stage>…]
```

The degradation line names the ranking stages the recall director recorded as unavailable or cut short (`GLKRecallResult.degradedStages`, for example `unionBest.mmrBudget` when the post-hydration diversity pass hit its body budget, `unionBest.rrf` for the rrf door's scoring fallback, `corpus.embed` when the query could not be embedded), comma-separated in the order recorded; `capabilities.degraded` carries the same names as a JSON array. The line and the array are absent when no stage degraded.

The discrimination line renders only at low/medium. A `high` level renders
no line; it is capped to `medium` when the dense lane was dark for the
query AND the estate has no span encoder registered (the ranking is
then lexical-only; `RecallDiscrimination.denseLaneDark(status:spanRerankRegistered:)`,
§ 14.3). With a span encoder registered the span column is scored for
every candidate (an atomic column the Ranker's formulas read,
GENIUSLOCUSKIT_SPEC 4.28.0), so `high` stands. The degradation line
renders when the dense lane did not contribute for a reason other than an
empty query OR any pipeline stage was skipped: at most once; stage names
and lane vocabulary never render (they are log-side). Connected recall
renders NO text control line: per-result provenance is structured
(§ 11.10).

Live state, checked against production source in both ports: `moot_memory_search`
writes the `discrimination: low` and `discrimination: medium` lines
(`AriaV2MemoryOperations+Search.swift:96`, `rust/src/v2/core_memory/execute_memory_search_under.rs:94-99`), and
writes the `retrieval: degraded` line when a stage degraded
(`AriaV2MemoryOperations+Search.swift:107`, `rust/src/v2/core_memory/execute_memory_search_under.rs:111`). The
Swift and Rust low lines are the contract text above, byte for byte
(`RecallDiscrimination+ResultLine.swift:43-45`, `rust/src/recall_discrimination/result_line_base.rs:15-17`).

Open defect, `BUG K-185`, both ports: no live reply writes the `temporal:`
line, since neither port has a text writer for it. `RecallDiscrimination` also
composes a `discrimination: not_found — …` text and a `(semantic lane dark — …)`
caveat, and neither appears in the grammar above. The `walk:`, `note:` and
`hint:` lines come from the shared composer's `controlLines`
(`ResultComposer+ControlLines.swift:16-50`, `rust/src/result_composer/control_lines.rs:7-37`);
which live tools reach them is not verified here. §17 carries the row.

**Total trailing-line order** (each line optional, this order absolute):

```text
<rows>
discrimination: …
temporal: … | walk: …        (tool-specific; at most one exists per tool)
retrieval: degraded — …
note: additional results share this score …
hint: …
```

The non-determinate-tie line is unchanged:

```text
note: additional results share this score on a non-deterministic tie; refine the query
```

### 11.4 Synthesis document

```text
grounded_synthesis: N drawer(s)
query: <normalized cue terms, comma-separated>
<composed summary paragraph — plain prose, no label>
found N candidate memories, one per line
<rows>
```

The `query:` line carries the normalized extracted cues and is absent in
the whole-estate form. No `summary:`, `patterns:`, `successRate:`, or
`recommendations:` fields exist.

Open defect, `BUG K-186`, both ports: no live `moot_synthesize` reply writes
this document. Its reply text is the fixed completion line in the
`moot_synthesize` Output entry (case `synthesize.default`); the normalized
`cues` and the `summary` travel in the structured data (§11.10) and in the
serialized-JSON block of the last text block (Spec § 8, serialized-payload
invariant). This grammar stays the contract until the 1.2 composer (§17).

### 11.5 Unranked memory rows (S2)

memory list:

```text
listing N memories in <wing> / <room> — filing order, unranked
<uuid> · <subject | -> · <best span | -> · <SSC facts | -> · <event time>
```

Debt mode (`filter: missing_subject`):

```text
listing N memories missing subjects — ids only
<uuid>
```

Exportable mode (`filter: exportable`) uses the memory list grammar above. Its
rows keep the unfiltered shape and carry no exportability field.

Batch memory get (`ids` + `depth: subject | distilled`):

```text
resolved N of M requested memories, in request order
<S2 row>
not found: <uuid>
```

The header counts resolved-of-requested; exactly one line per requested id
in request position. `depth: distilled` adds the indented continuation per
§ 11.2. The header verb `listing`/`resolved` versus `found … candidate` is
how a consumer tells enumeration from ranking.

Open defect, `BUG K-182`, both ports: no live memory-list or batch memory-get
reply writes these rows. The live text is the count line in the
`moot_memory_list` Output entry (`Enumerated N authorized memories from a
complete current inventory.`, cases `memory_list.*`), and for `moot_memory_get`
the `Fetched N authorized memories.` line or the skim blocks in its Output
entry. The rows reach the structured data and the serialized-JSON block that
carries it in the last text block (Spec § 8, serialized-payload invariant).
This grammar stays the contract until the 1.2 composer (§17).

### 11.6 Full record (S3): single-id memory get, `depth: full`

Base field spellings are pinned by renderer readback (`fullRecordLines`,
2026-08-25). The `subject:` line appears only when the drawer carries one;
Tunnel lines are
confirmed-active edges only, arrow gives direction, cap 50; verbatim content
follows the `content:` label untruncated.

```text
memory 30B1B3B0-945D-4C07-AE57-53D9FFC9B543
room: recruiting  wing: Agentic Memory
subject: Entelo follow-up decided at TechFest
filed_at: 2026-01-02T10:15:00Z
event_time: 2026-01-01T00:07:52Z
state: active
trust: verbatim
sensitivity: normal
exportability: exportable
confirmation: unconfirmed
lineage: 9D1E6B30-4C77-4A28-B5F0-2E83A1D97C60
tunnels: 2
  → E70A5761-152D-4ABB-B16A-964B06A09404  [relates]
  ← 931F2411-95B7-4DE9-9B96-CF96DF66175E  [precedes]
content:
user: I'll definitely look into Entelo further. Sarah from Google walked me through it at TechFest and it fits the sourcing workflow we discussed.
```

Full hydration contains no adornment block.

Open defect, `BUG K-182`, both ports: no live single-id get writes this full
record. The live `depth: full` text is `Fetched 1 authorized memories.` (the
`moot_memory_get` Output entry, case `memory_get.full`). The record reaches the
structured data and the serialized-JSON block that carries it in the last text
block (Spec § 8, serialized-payload invariant). This grammar stays the contract
until the 1.2 composer (§17).

A gated or absent single id returns the standard not-found tool error.

### 11.7 Fact rows (S4)

fact search: fixed six columns, `-` for a freestanding assertion's
absent source:

```text
found N facts, one per line
<fact ID> · <subject> · <predicate> · <object> · <source drawer UUID | -> · <filedAt>
```

fact timeline: the time-major variant, fixed seven columns:

```text
fact timeline: N facts in filing order (active and retired)
<filedAt> · <lifecycle> · <fact ID> · <subject> · <predicate> · <object> · <source drawer UUID | ->
```

Lifecycle values: `active`, `retired(B)`, `retired(C)`, `unknown(<raw>)`.
Cap line when hit: `timeline capped at 200 rows — narrow with entity` (open
defect: not emitted, see §17).

Open defect, `BUG K-183`, both ports: no live reply writes the S4 grammar. The
live fact-search text is `Found N authorized facts.` and the live timeline text
is `Read N authorized facts.` (the `moot_fact_search` and `moot_fact_timeline`
Output entries; cases `fact_search.*`, `fact_timeline.*`), not the headers
above. The cap line is not emitted by either port. The fact coaching hint keys
on the header `found 0 facts` (`Sources/AriaMCP/CoachingEngine.swift:64-68`,
`rust/src/coaching_engine/hint.rs:75-79`), which no live reply writes, so the hint
never fires. The S4 headers and the cap line are the contract until the 1.2
composer (§17).

### 11.8 Edge rows (S5)

```text
found N outgoing connections, one per line
<tunnel ID> · <kind/label[ (lifecycle)]> · <far endpoint: uuid · subject · best span | - · SSC facts | - · event time>
```

connection map is identical with the header word `incoming`. The far
endpoint renders the S2 pick fields (no score); lifecycle renders only
when not active. `moot_connection_proposals` returns the same edge rows, each
with lifecycle `proposed`. In the structured data every edge row carries the
`lifecycle` key, in both ports. Open defect, `BUG K-184`, both ports: no live
reply writes the header above. The live text is `Found N authorized
connections.` for `moot_connection_search` and `Mapped N authorized
connections.` for `moot_connection_map` (the Output entries; cases
`connection_search.*`, `connection_map.*`), written by both ports
(`Sources/AriaMCP/AriaV2KnowledgeJournalService+Connections.swift:8`, `:14`;
`rust/src/surface/knowledge_journal_route.rs:17-18`). Connection coaching
(`Sources/AriaMCP/CoachingEngine.swift:58`, `:79`;
`rust/src/coaching_engine/hint.rs:67`, `:103`) keys on the headers `found 0 outgoing`
and `found 0 incoming`, which no live reply writes, so the hint never fires.
§17 carries the row.

### 11.9 Tabular rows (S6)

dataset query:

```text
dataset <uuid> "<name>": returned N of M matching rows (limit N, ordered by <col> <dir>)
<col> · <col> · <col>
<value rows in caller order>
```

dataset stats:

```text
dataset <uuid> "<name>": N rows, M columns
<col> · count=N · nulls=N · distinct=N[ · min=… · max=… · mean=… · stddev=…]
```

Open defect, `BUG K-162`, both ports: no live dataset reply renders this
grammar. `moot_dataset_query` and `moot_dataset_stats` write the short texts
of their Output entries (cases `dataset_query.default`, `dataset_stats.default`)
and the JSON data objects whose keys the catalog output schema declares
(`Catalog/operations/dataset_query.json` and `dataset_stats.json`,
`output_schema.properties.data`). The stats reply carries no `mean` or
`stddev`: the catalog output schema has no such keys. The promise of those two
keys stays open under this label. This grammar stays the contract until the 1.2
composer (§17).

Encoding: S6 values are user-owned data, and the § 11.1 `·`→`-` replacement
never applies. Quoting and escaping are decided per Unicode scalar, and Swift
and Rust write the same bytes. The display is not an exact round-trip: a
backslash is never escaped, so inside quotes a line break and a literal
backslash followed by `n` both display as `\n` and cannot be told apart. A
value with a line break is always quoted; a value with only a literal backslash
and `n` is quoted only when another trigger below applies. The rules are:

- a value is double-quoted when it contains the separator sequence ` · `,
  a `"`, a LF or a CR, or a leading or trailing U+0020; inside the quotes
  each `"` is doubled to `""`;
- a CRLF pair and a lone CR each render as the two-character escape `\n`,
  as a LF does, inside quotes (one result row is always one presentation
  line);
- NULL = empty unquoted field; empty string = `""` (open defect: see §17);
  booleans = `true`/`false`; numerics = shortest exact decimal, written as
  Swift `String(Double)` writes a float, so a whole float keeps `.0` (`1.0`,
  `-0.0`, `1000000000000000.0`), an exponent form reads `1e+16` and `1e-05`,
  and a non-finite float is `nan`, `inf` or `-inf`; a uuid is lowercase and
  hyphenated; timestamps = ISO-8601 whole seconds ending `Z`; a blob, json,
  hlc, fingerprint or array value is an empty field in the companion CSV and
  the string `<blob>`, `<json>`, `<hlc>`, `<fingerprint>` or `<array>` in the
  JSON reply. The pinned cases are `Tests/Conformance/dataset_value_text_parity.json`
  (version 1), read by both ports. Scope of the pin: the S6 helper's value
  text is pinned for booleans, integers, bitmaps, floats and text only; the
  fixture gives no S6 value for a uuid, timestamp or non-scalar cell, so the
  uuid, timestamp and non-scalar rules bind the companion CSV and the JSON
  reply alone.

The total-matching count `of M` is optional: when computing it would
require a separate full scan it is omitted, never silently paid.

### 11.10 Structured recall: base schema plus surface extensions

Every S1 surface declares the shared output schema. Base row schema:

```json
{
  "type": "object",
  "required": ["results"],
  "properties": {
    "results": {
      "type": "array",
      "items": {
        "type": "object",
        "required": ["id"],
        "properties": {
          "id": { "type": "string" },
          "subject": { "type": "string" },
          "bestSpan": { "type": "string" },
          "sscFacts": { "type": "string" },
          "eventTime": { "type": "string" },
          "score": { "type": "number" },
          "room": { "type": "string" },
          "content": { "type": "string" }
        }
      }
    },
    "capabilities": { "type": "object" }
  }
}
```

The shared composer uses the result data supplied by each surface.
`adornment` and `adornments` are absent from the schema and all results.

Surface extensions (additional per-row properties):

| Surface | Extension properties |
|---|---|
| connected recall | `retrievalSource`: `"anchor"` \| `"walk"` \| `"both"` |
| scoped recall | `retrievalSource`: `"hit"` \| `"fact"` \| `"fact-match"` \| `"tunnel"` |
| composed recall | own `data` schema, below: `retrievalSource`: `"composed"`, `unit`, `scores`, `replacedBy` |
| distilled recall | `distilled` (string), `representation`: `"distilled"` |
| vague recall | `tier`: `"summary"` \| `"original"` |
| federated recall | own `data` schema: `source_estate_id`, `requester_estate_id`, `grant_id` (UUIDs) and `results` rows (`memory_id`, `event_time`, `fetch`; optional `subject`, `excerpt`, `score`, `provenance`, `context`) |
| memory get | `content` at the depths where the text carries it |
| lens concepts / associations | `extentDrawerIDs` / `exemplarDrawerIDs`: full drawer-UUID arrays (the text preview caps at count + first 3; the structured arrays are complete) |

Top-level `capabilities` object mirrors the control lines: keys:
`discrimination` (`"low"` \| `"medium"`), `walk` (`{ "stage": string,
"stoppedEarly": boolean }`), `temporal` (`{ "mode": string, "source":
string, "grab": string, "from": string, "to": string, "widenedDays":
integer }`), `degraded` (`true`), and, on `moot_recall_distilled` only,
`distillation` (the savings object: `returnedTokens`, `originalTokens`,
`savedTokens`, `savedPercent`, `estimated`, `estimator`, optional `skim`
(`{ "omittedTokens": integer }`), and `display`; `additionalProperties:
false`). The measurement covers only the rows actually emitted carrying a `distilled` field, after the row cap and the privacy projection; the v2 surface sums per-row `originalTokenCount` and `tokenCount` from the recipe and calls the CognitionKit measurement. Each legacy key except `distillation` is ABSENT when its control line
does not render; `distillation` is always present on `moot_recall_distilled`
and always absent on every other operation. Synthesis adds top-level `cues`
(string array, the normalized terms) and `summary` (string).

`moot_recall_distilled` declares its own `data` schema: `results` (the
shared memory-row array) plus a required `capabilities` object in which
`distillation` is required and `discrimination` and `compression` are optional.
`compression` is an array of per-source receipts for opt-in learned requests
when the recipe produced receipts; deterministic requests omit it. Only receipts
for emitted source bodies survive privacy projection. Required receipt keys are
`sourceID`, `sourceRevision`, `attribution`, `status`, `strategyApplied`,
`requestedTokens`, `actualTokens`, `tokenizerBudgetID`, `retainedSpans`;
`reason` and `providerIdentity` are optional. Each retained span has
`startScalar`, `endScalar`, `startUTF8Byte`, `endUTF8Byte`. Status uses
`compressed`, `unchanged`, `compression_skipped`, `budget_unmet`, `unavailable`.
The current consumer's `unicode-whitespace-with-separators-v1` counts budget
units, distinct from WordPiece model tokens and legacy savings estimates.
The shared
capabilities schema of all other recall and lens operations is unchanged.

`moot_recall_composed` declares its own `data` schema: `results`, rows with
`id`, `subject`, `bestSpan`, `sscFacts`, `eventTime`, `room`,
`retrievalSource` (`"composed"`), `unit` (integer >= 0), `scores` (an object of
numbers keyed by signal name) and `replacedBy` (integer >= 0); `id`,
`eventTime`, `retrievalSource`, `unit` and `scores` are required and no other
key is admitted. It carries no `capabilities`; its stage counts ride the
envelope `meta.composed` (§5.2).

Structured tabular results (S6): `columns` (array of `{ "name": string,
"type": "text" | "int" | "float" | "bool" }`) and `rows` (array of arrays
of typed values, null for NULL): values travel typed and exact.

Contract rules: one entry per rendered text row, same order, same cap; an
optional field is ABSENT when the text column renders `-`: never null,
never empty-string; `score` is absent on S2; redaction parity per Spec
§ 8.9; consumption rule per Spec § 8.9 (machine MUST structured; AI and
presentation-shape experiments MAY text).

### 11.11 Erasure results

The reply says "tombstoned", never "erased" (5.46.0): the record is kept as a
tombstone with its content zeroed. Outcome `tombstoned`:

```text
Tombstoned memory.
```

or, outcome `tombstoned_partially`:

```text
Partially tombstoned memory; <N> sibling(s) kept: ever accepted, an id that is not a UUID, or refused by the audit gate; <K> record(s) above the caller's unlock skipped; <P> record(s) that are not public skipped.
```

Each clause after the head appears only when its count is non-zero (`<N>` refused
siblings, `<K>` records skipped above the caller's unlock, `<P>` records skipped
as not public to an exportable-only caller). When nothing was tombstoned (the
target itself was skipped), outcome `nothing_tombstoned`, with the same
clauses:

```text
Tombstoned nothing for memory; <K> record(s) above the caller's unlock skipped.
```

The refused ids are in `structuredContent.data.refused_sibling_memory_ids`; the
counts are `structuredContent.meta.tombstonedCount`,
`structuredContent.meta.skippedAboveUnlock` and
`structuredContent.meta.skippedNotExportable`. No erase text names the
memory. Both ports print it through their erase builder (Swift
`AriaV2MemoryMutationConfirmation.eraseText`, Rust
`V2MemoryMutationConfirmation::erase`).

### 11.12 Sensitivity advisory placement

The advisory does NOT render in search/get payloads. Its text lives in:

- the `moot_memory_search` and `moot_memory_get` tool descriptions in
  `tools/list`;
- the `moot_estate_status` body and its teachme orientation guide; and
- onboarding documentation.

The sentence (search form):

```text
sensitivity_advisory: a sensitivity tier gate is in effect — run `mootx01 unlock private` to include restricted memories, `mootx01 unlock secret` for secret memories.
```

The estate-status form inserts `on this estate` after `in effect`.
`moot_estate_ping` never carries it. Presence in estate_status depends only
on grant state, never on estate contents.

Open defect, `BUG K-187`, both ports: no surface carries the advisory. The
sensitivity-advisory feature that fixes it is separate and is not built by this
change. Neither port's `moot_memory_search` or `moot_memory_get` description in
`tools/list` contains it, and neither the `moot_estate_status` body nor an orientation
guide renders it; no code or comment in either port carries it; §17.

## 12. Session interface

### 12.1 Status protocol block

Every `moot_estate_status` response includes the block below. Open defect,
both ports: the block is defined (Swift `ARIASessionProtocol` and
`modesStatusSection`, `Sources/AriaMCP/SessionProtocol.swift:22`, `:42`; Rust
`ARIA_SESSION_PROTOCOL` and `modes_status_section`,
`rust/src/session_protocol/aria_session_protocol.rs:7`, `rust/src/session_protocol/modes_status_section.rs:12`) but no status reply appends it, and the
defined text differs from the literal below: the first line ends differently
and both ports carry a fifth line, on modes, that the literal lacks (§17).

```text
protocol:
  — Call moot_estate_status with teachme:true for a full orientation guide.
  — Call moot_list_lenses to see available cognition tools.
  — Add teachme:true to any tool to learn it before using it.
  — Watch for hint: lines in responses — they contain coaching for better results.
  — File memories: moot_file_memory (content + subject + location required).
  — Search memories: moot_memory_search (query required).
  — Write journal entries: moot_write_journal after meaningful sessions.
  — Store structured facts: moot_file_fact (subject + predicate + object).
```

### 12.2 Sync vocabulary

| Backend | State | Token |
|---|---|---|
| no engine | n/a | `local-only` |
| none | disabled | `none (idle)` |
| none | enabled | `none (enabled, zone: <zone>)` |
| none | syncing | `none (syncing, direction: <d>)` |
| none | error | `none (error: <e>)` |
| CloudKit | disabled | `cloudkit (idle)` |
| CloudKit | enabled | `cloudkit (enabled, zone: <zone>)` |
| CloudKit | syncing | `cloudkit (syncing, direction: <d>)` |
| CloudKit | error | `cloudkit (error: <e>)` |
| Federation | disabled | `federation (idle)` |
| Federation | enabled | `federation (in-process, zone: <zone>)` |
| Federation | syncing | `federation (syncing, direction: <d>)` |
| Federation | error | `federation (error: <e>)` |

The field key is `sync:` (open defect, both ports: the status reply renders
no `sync:` text line; the token travels only in the `data` key `sync_state`,
`local-only` when no sync engine is wired; §17). The tokens come from
GeniusLocusKit's sync engine (`SyncEngineAPI.swift`, `sync_state_token`).
`status: connected` is not part of this vocabulary. Trace-read failure renders
`trace_rows: unavailable`, not zero (open defect, both ports: no `trace_rows:`
line is rendered, and a trace-read failure omits `recall_trace_count` from
`data` instead: Swift `Sources/AriaMCP/AriaV2GeniusLocusEstateDiagnosticsProvider+Orientation.swift:73`,
`Sources/AriaMCP/AriaV2EstateStatusData+JSON.swift:32`, Rust
`rust/src/v2/estate_diagnostics_provider/selected_estate_diagnostics_authority_estate_diagnostics_authority.rs:86-87`; §17). Drawer-derived
aggregates use the bulk-exportable sensitivity ceiling.

`frozen:` follows `sync:` (open defect, both ports: the status reply
renders neither text line, §17) and renders `true` when the
serving process was started with `mootx01 serve --frozen` or `MOOTX01_FROZEN=1`,
else `false`. It is a property of the serve process, not of the estate. A
frozen serve classifies every tool it can dispatch into exactly one of three
sets, held in `AriaMCP.ToolMutationInventory` /
`aria_mcp::tool_mutation_inventory` and pinned by a completeness test in each
port under every combination of `MOOTX01_VAULT` and `MOOTX01_MEMORY_TOOL`:

- the read set (`frozenReadTools` / `FROZEN_READ_TOOLS`), let through unconditionally;
- the refused set (additive writes, mutations, and erasure), refused
  by name with the `isError` text `estate is frozen (serve --frozen): <tool> is
  a mutating tool and was refused`. The gate reads this set and never the
  operation's `meta.effect`. The catalog reads it too: `tools/list` advertises
  `readOnlyHint: true` exactly for the read set and `readOnlyHint: false` for
  every refused tool, and every refused tool's catalog effect (`meta.effect`,
  and the `meta.effect` const of its output schema) is `write`, including
  `moot_hunt_contradictions`, `moot_migration_run` and `moot_vault_export`.
  The capability digest hashes the effect, so it changes when this set does.
  `FrozenPostureTests` / `frozen_posture_tests` assert both equalities against
  the shared fixture below. A test in each port dispatches one
  decodable call per refused tool and per read tool on a frozen dispatcher
  (shared fixture `Tests/Conformance/aria_v2_frozen_refusal_calls.json`) and
  asserts every refused tool is refused and no read tool is;
- the command-classified set (`frozenReadCommands` / `FROZEN_READ_COMMANDS`):
  `memory`, whose `command` argument decides per call. `view` proceeds; every
  other command, and a missing or unknown one, is refused with the `isError`
  text `estate is frozen (serve --frozen): memory command <command> is not a
  read command and was refused` (`(missing)` when the argument is absent).

Both refusals fire before any runner and before session state records the
call, so a refused call leaves no side effect; the `memory` adapter itself is
posture-blind. A frozen serve also runs `moot_memory_search` with internal
recall origin and writes no reward mark on dereference. The refused-set refusal
applies on every lane that serves the tool, the first-party provider included,
in both ports, through one gate: Swift `EstatePosture.frozenRefusal(tool:)`,
Rust `EstatePosture::frozen_refusal`.

### 12.3 Optional advisories

`version_skew:` appears only when injected plugin/binary mismatch text exists.
`update_available:` appears only when the host's cached provider reports a newer
release. A resident provider uses a 24-hour cache, bounds a probe to roughly
four seconds, caches failures as silence, and respects
`MOOTX01_NO_UPDATE_CHECK`.

### 12.4 Modes public types

```swift
public enum MootMode: String, CaseIterable, Sendable {
    case recall = "Recall"
    case filing = "Filing"
    case lenses = "Lenses"
    case vault = "Vault"
    case curator = "Curator"
}

public enum RecallVariant: String, CaseIterable, Sendable {
    case auto = "Auto"
    case rows = "Rows"
    case answer = "Answer"
}

public struct ModeDeclaration: Sendable, Equatable {
    public let modeName: String
    public let variant: String?
    public init(modeName: String, variant: String?)
    public static func parse(_ raw: String) -> ModeDeclaration
    public var recognizedMode: MootMode? { get }
    public var recognizedRecallVariant: RecallVariant? { get }
    public var unknownHint: String? { get }
}

public struct CoachingSnapshot: Sendable, Equatable {
    public let totalCalls: Int
    public let toolCounts: [String: Int]
    public let bigramCounts: [String: Int]
    public let modeAttributionCounts: [String: Int]
}

public actor ModeSessionState: Sendable {
    public init()
    public var stickyEnabled: Bool { get set }
    public var coachingCallsX: Int
    public var stickyRecallAnswerMode: String? { get }
    public func recordCall(toolName: String, mode: ModeDeclaration?) -> Int
    public func shouldCoach() -> Bool
    public var snapshot: CoachingSnapshot { get }
}
```

Coaching snapshots carry total calls, per-tool counts, bigram counts, and mode
attribution. `PeriodicCoach` renders the deterministic block pinned by
`Tests/Conformance/modes_coaching_fixture.json`.

### 12.5 Coaching triggers

| Tool | Trigger |
|---|---|
| `moot_memory_search` | no query, query over 200 characters, or zero memories |
| `moot_file_memory` | content over 4,000 characters or duplicate result |
| `moot_erase_memory` | confirmation absent or false |
| `moot_migration_confirm` | disqualified branch result |
| `moot_link_memories` | unresolved IDs |
| any lens | zero results |

Hints never attach to error results (`isError: true` results pass through
unmodified). The first matching trigger wins and exactly one hint fires per
call.

#### Hint slot

When a trigger fires the v2 envelope gains two additions:

- `structuredContent["hint"]`: a string value, sibling of `data` and `meta`,
  present only when a trigger fires and absent otherwise. Consumers that read
  `structuredContent` programmatically use this field.
- A `"\nhint: <text>"` line appended to `content[0].text`. The append happens
  **after** the 512 Unicode-scalar clamp of the operation body; the hint line
  itself is never clamped.

The periodic coaching block (§12.4) is appended to `content[0].text` **after**
any hint line already present, so hint-then-block ordering is guaranteed.

**Trailing serialized block (5.8.0).** After the hint line and the coaching
block, every v2 result whose envelope has `structuredContent` carries one
more `content` text block: the serialized JSON of `structuredContent`
(sorted keys, slashes unescaped), appended by the final egress transform
after redaction, on refusals too. `content[0].text` is unchanged; the new
block is always the last one. Clients that read `structuredContent`
(Claude Code) see nothing new; clients that read only the text blocks
(Claude Desktop) now receive the payload. Both ports, byte-identical.

#### Lens scope

The "any lens" row in the trigger table applies to every operation decoded
as the recall-lens request (Swift `AriaSurfaceRequest.recallLens`, Rust
`SurfaceRequest::Recall`; `Sources/AriaMCP/AriaV2Coach.swift:62-63`,
`rust/src/v2/coach/coaching_hint.rs:41`): `moot_recall_precise`, `moot_recall_temporal`, `moot_recall_connected`,
`moot_recall_scoped`, `moot_recall_composed`, `moot_recall_shaped`,
`moot_recall_distilled`, `moot_recall_vague`, `moot_recall_walk`, and the 23
`moot_lens_*` tools. The `moot_federated_recall`,
`moot_memory_recall_transcript`, `moot_recall_similar`, `moot_list_lenses`
and `moot_list_recipes` tools map to separate enum variants
(`FederatedRecall`, `TranscriptRecall`, `SimilarRecall`; the two catalog
listings to Swift `.listLenses` / `.listRecipes`,
`Sources/AriaMCP/AriaSurfaceRequest.swift:44-45`, and Rust
`SurfaceRequest::CognitionCatalog`, `rust/src/surface/surface_request.rs:16-19`) and
never receive the zero-results hint. This is an intentional boundary: federated and transcript recalls are
read-only inspection tools whose zero results carry no actionable filing
guidance.

## 13. Auxiliary HTTP endpoints

### 13.1 Read endpoints

```text
GET /api/graph
GET /api/lattice
GET /api/admin/estates
```

All accept no body and ignore query strings for routing.

`GET /api/graph` serves the default estate's topology snapshot. The contract is
that the governor stores that snapshot, and its fingerprint, under the estate id
in uppercase hyphenated form (the canonical `UUID.uuidString` text, for example
`6BA7B810-9DAD-11D1-80B4-00C04FD430C8`), and that the read uses the same key in
both ports. The store compares the key case-sensitively: a row stored under
another case, such as lowercase, is not read, and the reply is the
pending-structure reply described in Spec § 12.2. Both governors write under that
key; `BUG K-580` is closed. A row a Rust host wrote under the lowercase id
before that fix is not read and is not re-keyed: the ruling of 2026-10-25
retires the `mootx01 upgrade` re-key step, because the uppercase write where the data
enters is the whole remedy. Such a row holds a recomputed snapshot; the next snapshot
is written under the uppercase key with no previous persisted snapshot to fold
against, so the map re-folds once. No read checks both cases.

**Graph response**

```json
{
  "nodes": [
    {
      "id": "<drawer UUID>",
      "nounType": 0,
      "communityId": 3,
      "centrality": 0.42,
      "anomaly": false,
      "lastActiveTs": "<ISO-8601>",
      "createdTs": "<ISO-8601>",
      "tombstonedTs": null
    }
  ],
  "edges": [
    {
      "source": "<drawer UUID>",
      "target": "<drawer UUID>",
      "edgeType": "tunnel",
      "weight": 1.0,
      "decayedWeight": 1.0,
      "createdTs": "<ISO-8601>",
      "tombstonedTs": null
    }
  ],
  "structurePending": false,
  "communities": [
    { "id": 3, "size": 17, "dominantUdcCode": "652" }
  ],
  "generatedTs": "<ISO-8601>"
}
```

`edgeType` is `tunnel`, `kgFact`, or `lattice`. A pending response has empty
arrays and omits `generatedTs`.

**Lattice response**

```json
{
  "addresses": [
    { "code": "006.6", "count": 12 }
  ]
}
```

A lattice read failure, a quiesced or draining estate included, is HTTP 503
with `{"error":"lattice read failed","degraded":true}` in both ports; Rust
reads the lattice through GLK's coordinator.

**Hosted-estates response**

```json
{
  "hosted": [
    {
      "backend": "SQLite",
      "dutyState": "running",
      "estateName": "<name>",
      "estateUUID": "<UUID>",
      "kind": "GLK",
      "mountState": "mounted"
    }
  ]
}
```

Both ports write the 200 bodies of `GET /api/lattice` and `GET /api/admin/estates`
with sorted object keys and `/` unescaped; the 503 lattice body is the fixed
literal above, with its keys unsorted. Rust writes `estateUUID` in lowercase and
Swift in uppercase; every other byte of the 200 bodies is the same in both ports.
The shared vector `AriaMcpKit/Tests/Conformance/aria_read_snapshot_bytes.json`
pins those bytes for both routes, with an estate name that holds a `/`.
Each entry has exactly the keys `backend`, `dutyState`, `estateName`,
`estateUUID`, `kind` and `mountState`. `kind` is `GLK`. `backend` is `SQLite`,
`PostgreSQL` or `InMemory` while the estate is open, and `closed` once it is
not. `mountState` is the GeniusLocusKit mount state of an open estate: `mounted`,
`quiesced` or `draining`; it is `closed` once the estate is not open. `unmounted`
is a permitted value that no port emits. `dutyState` is the state of the
`EstateHost` that serves the estate in this serve: `notStarted`, `starting`,
`running` or `stopped` (§ 14.2.1). It is `unhosted` when no host in this serve
serves it. Unknown GET paths return HTTP 404 `{"error":"not_found"}`.

The listed set is the default estate first, then the estates registered with the
dispatcher and the estates in this serve's host roster, deduplicated by UUID and
sorted ascending by the port's own UUID text (Swift uppercase, Rust lowercase).
The ports may therefore order the non-default entries differently, and no other
estate is listed. A serve without a host roster (stdio, tests) lists every entry
as `unhosted`. Swift community mode, which has no tooling, keeps its 404.

An estate that is no longer open stays listed, with `backend` and `mountState`
both `closed`. This covers an estate closed by its host, a mount whose start
failed (the failed start closes it), and an estate closed under the dispatcher.
A caller-owned host whose start failed stays open, so its entry reads the kit's
backend and mount state with `dutyState` `stopped`.

The shape is pinned by the shared fixture
`packages/kits/AriaMcpKit/Tests/Conformance/aria_admin_estates_shape.json`, which
both ports' tests check against.

### 13.2 Sensitivity control

```text
POST /api/control/unlock
POST /api/control/lock
```

Unlock request:

```json
{ "tier": "restricted", "proof": { "ts": 1787670000000 } }
```

Legal tiers are `restricted` and `secret`. The user-facing CLI alias `private`
maps to `restricted`. `proof.ts` is the caller's clock in Unix milliseconds;
the daemon refuses a proof more than ten seconds old or more than five
seconds ahead of its own clock.

Unlock success, both ports (`expiresAt` is `null` when the grant has no
expiry):

```json
{ "ok": true, "tier": "restricted", "expiresAt": "<ISO-8601 UTC, whole seconds>" }
```

Lock takes no proof, drops every live grant, is idempotent, and replies:

```json
{ "ok": true }
```

Error statuses are 400 for a body that is not JSON (`invalid_json`), an unknown
tier, or a missing `proof.ts`, and 403 for a stale proof, each with an
`{"error": ...}` body whose text begins with the error name (`invalid_json`,
`invalid_tier`, `missing_proof`, `proof_stale`).

#### 13.2.1 Reads under a live grant

In a full-mode serve, under a live sensitivity grant, each read below serves
a restricted or secret drawer only after that drawer's read-under-grant audit
row is written. Normal and elevated drawers are never audited, and with no
live grant nothing is audited. Both ports (Spec § 12.4):

- `moot_memory_search` and `moot_memory_get`. At depth `full`,
  `moot_memory_get` serves a tunnel's far-endpoint id only after that
  drawer's row is written; the id of a drawer left out never appears.
- `moot_memory_recall_transcript`.
- The knowledge journal's fact rows and tunnel rows: `moot_connection_search`,
  `moot_connection_map`, `moot_connection_proposals`, `moot_fact_search`,
  `moot_fact_timeline`, the canonical fact query, and the source check of
  `moot_file_fact`, which runs before the fact is written.
- The data-mobility read: `moot_reclassify_fdc`.

`moot_recall_similar` reads only bulk-exportable drawers, so it never serves
a restricted or secret drawer and writes no row. The lenses do not yet write
the row. The derived-signal pass of `moot_reindex` and the imports serves no
drawer to the caller, so it is not a read under a grant: in both ports it
reads at elevated and below whatever grant is live and writes no row.

- A drawer whose audit row cannot be written is left out before the reply is
  built, as if the grant had not lifted it, whatever the cause. A drawer id
  the audit writer refuses, an id that is not a UUID included, is a failed
  write. On `moot_memory_search` the drawer is left out of the rows, the
  count (`found N candidate memories`), the packager's gate signals and the
  answer block. On `moot_memory_get` it reads as not found: a batch drops it
  from the rows, and a single id, or a request left with no memory, gets the
  `memory_not_found` refusal, as it does with no grant. The reply has the
  form the same read gives with that drawer gated.
- The server writes one stderr line per failed drawer, with no content and no
  error text: `[aria-mcp] sensitivity read-under-grant audit failed:
  estate=<estate> drawer=<drawer> grant=<grant or none>`. Every id is
  lowercase; `none` stands for a grant with no id.
- `moot_memory_get` audits its drawers in request order, the order its reply
  renders (§11.5), one row per distinct id. It does not rerun.
- The ranked reads, `moot_memory_search`, `moot_memory_recall_transcript`
  and the canonical fact query (`moot_fact_search` and `moot_fact_timeline`
  with a canonical selector), refill the reply by rerunning: each rerun is the
  same read without every failed id, and audits the restricted or secret
  drawers it brings in that were not audited before. No drawer is audited
  twice in one call. A read reruns at most 3 times (Swift
  `ReadUnderGrantAudit.maximumReruns`, Rust
  `read_under_grant_audit::MAXIMUM_RERUNS`); the last result is served with
  every restricted or secret drawer that did not pass removed.
  `moot_memory_search` recalls with degraded fallback allowed in both ports,
  so a rerun can rank differently if a lane degrades between passes.
- `moot_memory_recall_transcript` looks up each match's drawer by id in every
  spelling, with no sensitivity or liveness filter (Swift
  `AriaV2GeniusLocusTranscriptRecallBackend.admittedUnderGrant`, Rust
  `admit_transcript_matches`). A match whose lookup fails is a failed audit and
  is left out. A match whose id finds no drawer is served unaudited, as a fact
  with no source drawer is (Spec § 12.4).
- The canonical fact query audits each fact's source drawer: a fact whose
  restricted or secret source fails its audit is left out, and each rerun is
  the same query scoped to its source drawers without every failed source. A
  fact with no source drawer is served unaudited. The page served is the last
  query's own, with that query's `nextCursor`, `enumerationComplete`,
  `coverage` and `snapshotRevision`, holding only its admitted facts.
- If a rerun fails (on the transcript read, a rerun whose strict rerank is not
  applied fails too), the reruns stop and the reply is the last audited result
  with the failed drawers removed. The rerun's error is not returned, since it
  could show that a protected drawer matched; the per-drawer lines are still
  written, and one more line follows them: `[aria-mcp] sensitivity
  read-under-grant rerun failed: estate=<estate> grant=<grant or none>`.
- The other reads do not rerun. The knowledge journal's row reads and the
  data-mobility reads take rows or drawers in order until the limit counts
  served ones, so the next candidate takes a hidden drawer's place and no
  drawer after the limit is audited.
- A ranked read's reply holds fewer rows than the gated read would only after
  a failed rerun or at the rerun cap. No error, marker, field or count names a
  removed drawer.
- With `answer: always` or `auto`, Swift's grounded synthesis reads only
  elevated-or-below drawers and the restricted or secret drawers whose audit
  passed (`ReadUnderGrantAudit.synthesisFilter`). Rust composes no answer text
  on this tool, so it reads no drawer for one.

### 13.3 Hosted estates on the first-party lane

Swift only, because the authenticated first-party wire is Swift only (Spec
§ 13.2). The Rust port hosts no first-party server, so it has no
such method; on Rust the manager lane's hosted-estate listing is
`GET /api/admin/estates` (MOOT_MGR_SPEC § 17.1), served by mootx01's manager
lane when that lane is built. This is the declared shape of the surface, not a
parity gap.

The authenticated endpoint `POST /mcp/first-party` answers the lane method
`mootx01/host/hosted-estates` beside the stable provider. It is a lane method,
not a `tools/call` and not a provider operation (FIRST_PARTY_PROVIDER_INTERFACE.md
§ 2). It is absent from `tools/list`, the catalog, the discovery record and the
capability digest. Its sibling lane methods are
`mootx01/session/restrict-recall-to-exportable` and
`mootx01/manager/open-setup-window` (§ 13.4). The lane admits the call under
the same MAC, replay and descriptor rules as every lane call. A
`mootx01/session/restrict-recall-to-exportable` call with no `id` is a
notification: with or without params, on a restricted or unrestricted session,
it gets no reply, a sealed, empty HTTP 204, and the session is not restricted. Calls with an `id`, null included, keep their answers.

Request. A restricted (exportable-only) session is never served the listing.
The request, response and source text below describe an unrestricted session;
the Refusals table also gives the restricted cases. The method takes no params
and needs an `id`. The JSON-RPC body is:

```json
{"jsonrpc":"2.0","id":3,"method":"mootx01/host/hosted-estates"}
```

Response. The result is the listing of § 13.1, with the same entries, keys,
order and `dutyState` vocabulary as `GET /api/admin/estates`. One listing
function builds both paths.

```json
{"jsonrpc":"2.0","id":3,"result":{"hosted":[{"estateUUID":"<UUID>","estateName":"<name>","kind":"GLK","backend":"SQLite","mountState":"mounted","dutyState":"running"}]}}
```

Source. A serve with dispatcher tooling answers from the admin listing source
that `GET /api/admin/estates` reads. A serve without tooling answers from the
`HTTPServer.init` parameters `estateKit` and `estateHosts` (§ 14.2.1): the first
roster entry is the default estate, and its backend and mount state are read
through `estateKit`. A one-estate host therefore returns a one-row listing, not
a 404. Unlike `GET /api/admin/estates`, which keeps its 404 on a serve without
tooling (§ 13.1), this method does not depend on tooling. With neither source
the call is refused with -32603.

Refusals. Every case except the first and the last is a sealed JSON-RPC error.
A call with no `id` is a notification and gets no reply.

| Case | Result |
|---|---|
| Unauthenticated request | HTTP 401 `{"error":"unauthorized"}`, refused before the body is parsed |
| Restricted (exportable-only) session, request with an `id` | -32601, message `Method not found: mootx01/host/hosted-estates` |
| Unrestricted session, params present, with an `id` (null included) | -32602, message `Invalid hosted estates request` |
| Unrestricted session, `id` and no params, no listing source (no tooling and no `estateKit`) | -32603, message `Hosted estates unavailable` |
| No `id` (a notification), with or without params | no reply: a sealed, empty HTTP 204 (also for a restricted session) |

### 13.4 Manager lane surfaces

Swift only (`AriaMCP`). These are the pieces the daemon (mootx01) builds
moot-mgr's password-guarded manager lane from (MOOT_MGR_SPEC § 17.1).
The daemon owns the lane's port, password, verifier and port record; this kit
serves none of them. The behaviour is in Spec § 12.5.

**Rust.** The Rust daemon's manager lane is built by mootx01 on what this kit
serves (MOOT_MGR_SPEC § 17). The lane's port, password, verifier and port
record are mootx01's; this kit serves none of them, as in Swift.

- **The manager session's calls.** The lane hands each request to
  `Dispatcher::handle_authenticated` with an `AuthenticatedLane` from
  `AuthenticatedLane::manager_session(&capability)`, held at the no-grant policy
  whatever grant is live. The capability is the
  `ManagerLaneCapability` the serve hands the host (§ 14.1). The entry is
  `rust/src/dispatcher/handle_authenticated.rs:18` and the session is
  `rust/src/community_handler/authenticated_lane/authenticated_lane_impl.rs:19`.
  The router (`rust/src/dispatcher/route_authenticated.rs`) answers these methods:
  - `initialize`, with the provider's discovery record (`first_party_provider/discovery.rs:10`);
  - `tools/list`, listing the stable provider's 28 operations and the Community tools (`:18`);
  - `tools/call` (`:25`), which holds the estate's foreground gate for each call
    except `moot_dream` and `moot_reindex` (`holding_foreground_gate`) and leaves it on the wall
    clock through a drop guard, so a call that panics leaves it too, as the Swift manager lane does;
  - `ping`, answered `{}` when the request has an `id` (`rust/src/dispatcher/dispatcher_open_lane.rs:34`).
  A notification gets no reply.
- **The Community endpoint.** The host attaches its `CommunityToolHandler`
  (`rust/src/community_handler/community_tool_handler.rs:13`) with
  `Dispatcher::with_community_handler` (`rust/src/dispatcher/with_community_handler.rs:13`).
  Community tools are listed and dispatched only on `handle_authenticated`, never
  on the open lane. `attach_estate` (`community_tool_handler.rs:19`)
  hands the handler the served estate, so it is never opened twice.
- **The first-party provider.** The stable provider's operations are served only
  through `handle_authenticated`, through the same catalog, admitted tuples and
  admission order as Swift (`rust/src/first_party_provider/`). Rust has no
  first-party server and no `POST /mcp/first-party` wire.
- **The host seams.**
  - `runtime::run_mounted_with` (`rust/src/runtime/run_mounted_with.rs:101`) hands the host the served
    `Arc<Dispatcher>` and the serve's one `ManagerLaneCapability`
    (`rust/src/community_handler/manager_lane_capability.rs:28`) through
    `on_dispatcher`.
  - `Dispatcher::stop_signal` (`rust/src/dispatcher/stop_signal.rs:13`) closes when
    the open lane stops.
  - There are three read builders: `lattice_snapshot`, `admin_estates_snapshot` and
    `hosted_estates_listing` (`rust/src/dispatcher/lattice_snapshot.rs:12`,
    `admin_estates_snapshot.rs:13`, `hosted_estates_listing.rs:10`).
- **The read routes and the hosted-estates listing.** Rust's open lane answers
  `GET /api/lattice` and `GET /api/admin/estates` from the first two builders, so
  a host holding the dispatcher serves the same status and bytes. Rust writes each
  200 body with sorted keys and `/` unescaped, as Swift does; § 13.1 gives where
  the two ports' bodies still differ. This kit adds no Rust
  `mootx01/host/hosted-estates` method: the host answers it from
  `hosted_estates_listing`.

#### Manager session

```swift
public struct FirstPartyManagerLaneCapability: Sendable {}

public enum FirstPartyManagerLaneCapabilityError: Error, Sendable, Equatable {
    case alreadyIssued
}

extension FirstPartyAuthServer {
    public func managerLaneCapability() async throws -> FirstPartyManagerLaneCapability
}

extension ARIA_MCPDispatcher {
    public func managerLane(_ capability: FirstPartyManagerLaneCapability, foregroundGate: ForegroundGate) -> ARIA_MCPDispatcher
}
```

- `FirstPartyManagerLaneCapability` has no public initializer. It carries the
  identity of the `FirstPartyAuthServer` that issued it, read at issue. No
  public call builds a manager lane from the public identity alone.
- `managerLaneCapability()` issues the capability once per server. It marks
  the capability issued before it reads the installation root, so every later
  call throws `FirstPartyManagerLaneCapabilityError.alreadyIssued`, even when
  the first call failed. It reads the installation root through the server's
  root provider and fails closed: a credential fault throws that provider's
  `FirstPartyAuthError`, and no capability is issued.
- Code outside `AriaMCP` builds a `FirstPartyAuthServer` only through its
  Keychain entry, or the DEBUG-only SPI test entry (§ 14.5), so issuing a
  capability takes a server whose root reads. In release builds the bar is the Keychain entitlement: a caller without it cannot mint a manager session or lane. The @_spi(FirstPartyTestRoot) test entry supplies its own root and is build-gated, compiled out of release. It does not stop an in-process caller holding the Keychain
  entitlement, which can build its own server on the Keychain entry and take
  that server's capability (§ 14.5, item 1).
- `managerLane(_:foregroundGate:)` returns a copy of the dispatcher whose first-party
  identity is the capability's and whose call context is a manager session.
  `foregroundGate` is the estate's `ForegroundGate` (the GeniusLocusKit
  coordinator's). Each `tools/call` on the lane except `moot_dream` and `moot_reindex` holds it for
  the whole call and leaves it on the caller's wall clock.
  Its `handle(_:)` serves `ping`, Community `tools/call` and stable provider
  calls through the same admission and recall authorities as the first-party
  lane. The first-party tool handler is not reachable through
  it: its names answer -32601. It takes no context parameter, so a context
  minted elsewhere cannot be put into it.
- The manager session's recall policy is `.noGrant` (`.elevated`, `.any`),
  its sequence is 0, and its instance and estate identifiers are the
  capability's identity's. Each `managerLane(_:foregroundGate:)` call gives its lane a fresh
  16-byte session identifier. No parameter names a policy.
- Each call on the lane narrows the manager session's policy by the
  authority's: the lower sensitivity, and `.exportableOnly` if either side is.
  A live `mootx01 unlock private|secret` grant therefore leaves it at
  `.elevated`. The owner's and the LAN session's calls take their own
  policy restricted by the authority's (`FirstPartyRecallPolicy.restricted(by:)`).
- The copy answers neither `mootx01/host/hosted-estates` nor
  `mootx01/manager/open-setup-window`; `HTTPServer` answers those on the
  first-party lane. The daemon serves the hosted-estate list on the manager
  lane through `hostedEstatesListing` below.

#### Read builders

```swift
public struct AriaReadSnapshot: Sendable, Equatable {
    public let status: Int
    public let body: Data
    public init(status: Int, body: Data)
}

extension HTTPServer {
    public static func latticeSnapshot(
        kit: GeniusLocusKit,
        estate: EstateHandle
    ) async -> AriaReadSnapshot
    public static func adminEstatesSnapshot(
        kit: GeniusLocusKit,
        defaultEstate: EstateHandle,
        registeredEstates: [EstateHandle],
        estateHosts: [EstateHostStatus]
    ) async -> AriaReadSnapshot
    public static func hostedEstatesListing(
        kit: GeniusLocusKit,
        defaultEstate: EstateHandle,
        registeredEstates: [EstateHandle],
        estateHosts: [EstateHostStatus]
    ) async -> JSONValue
}
```

- `latticeSnapshot` returns what `GET /api/lattice` serves (§ 13.1): 200 with
  the lattice response, or 503 with
  `{"error":"lattice read failed","degraded":true}`. A quiesced or draining
  estate is a read failure, so it gets the 503 in both ports (SPEC, the
  quiesced-estate refusal; ADR 0252). Status: on develop the Rust snapshot
  answers 200 for it.
- `adminEstatesSnapshot` returns what `GET /api/admin/estates` serves (§ 13.1):
  200 with the hosted-estates response.
- `hostedEstatesListing` returns the `result` of
  `mootx01/host/hosted-estates` (§ 13.3): `{"hosted":[...]}`.
- A snapshot's body is always JSON (`application/json`). The routes call
  `latticeSnapshot` and `adminEstatesSnapshot` and serve their bytes as given.
  Each 200 body is encoded with sorted object keys and `/` unescaped.
- The builders take no request, dispatcher or credential, so they do not depend
  on transport or auth. 4242's `GET /api/lattice` and `GET /api/admin/estates`
  stay open and read-only. In a community-only composition those
  routes still answer HTTP 404 `{"error":"not_found"}`, because there is no
  tooling; the builders take a kit and estates directly.

#### Manager setup window method

```swift
extension ServingProfile {   // AriaMCPWire; ServingProfile is ServingLib's (SERVINGLIB_SPEC § 5)
    public static let mootx01: ServingProfile   // openManagerSetupWindowMethod "mootx01/manager/open-setup-window"
}

public struct ManagerSetupCode: Sendable, Equatable,
                                CustomStringConvertible, CustomDebugStringConvertible,
                                CustomReflectable {
    public let value: String
    public init(_ value: String)
}

public protocol ManagerSetupWindowOpener: Sendable {
    func openManagerSetupWindow() async throws -> ManagerSetupCode
}

public struct HTTPServer: Sendable {
    public let managerSetupWindowOpener: (any ManagerSetupWindowOpener)?
    public init(
        // … the parameters of § 14.1 and § 14.2.1 …
        managerSetupWindowOpener: (any ManagerSetupWindowOpener)? = nil
    )
}
```

The authenticated endpoint `POST /mcp/first-party` answers
`mootx01/manager/open-setup-window` when an opener is set. The
owner calls it from the signed app to open the one-time manager setup window.
It is a lane method beside `mootx01/host/hosted-estates`, admitted under the
same MAC, replay and descriptor rules. It is not an MCP tool: it is absent from
`tools/list`, the catalog, the discovery record, the provider roster and the
capability digest.

`ManagerSetupWindowOpener` is the daemon's seam. The daemon opens the window
and mints the code; window state, single use, expiry and the verifier are the
daemon's. `ManagerSetupCode`'s `description` and `debugDescription` are
`ManagerSetupCode(<redacted>)`, never the value, and its mirror has no
children, so `dump()` does not show the value. The code is never written to
a log.

Request. The method takes no params and needs an `id`:

```json
{"jsonrpc":"2.0","id":4,"method":"mootx01/manager/open-setup-window"}
```

Response. The sealed result carries the code the opener returned:

```json
{"jsonrpc":"2.0","id":4,"result":{"setup_code":"<string>"}}
```

Refusals. The plain (unauthenticated) MCP lane does not answer the method: it
returns -32601, message `Method not found: mootx01/manager/open-setup-window`,
and never calls the opener. On the first-party lane every case except the first
and the last is a sealed JSON-RPC error. A call with no `id` is a notification
and gets no reply. The opener is called only on the success path
and the row where the opener throws.

| Case | Result |
|---|---|
| Unauthenticated request | HTTP 401 `{"error":"unauthorized"}`, refused before the body is parsed |
| Restricted (exportable-only) session, request with an `id` | -32601, message `Method not found: mootx01/manager/open-setup-window` |
| No opener set (the application service, if any, is asked first), request with an `id` | -32601, message `Method not found: mootx01/manager/open-setup-window` |
| Params present, with an `id` (null included) | -32602, message `Invalid manager setup window request` |
| The opener throws | -32603, message `Manager setup window unavailable`; the error is neither logged nor echoed |
| No `id` (a notification), with or without params, on a serve with an opener set (also for a restricted session) | no reply: a sealed, empty HTTP 204; the opener is not called |

## 14. Public implementation types

### 14.1 Dispatcher and servers

```swift
public struct ToolDispatcher: Sendable {
    public let kit: GeniusLocusKit
    public let handle: EstateHandle
    public let contradictionReferences: AriaV2ContradictionReferences
    public init(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        buildSerial: String = Self.deriveBuildSerial(),
        serverIdentity: String = "aria-mcp-server",
        versionSkewAdvisory: String? = nil,
        updateAdvisoryProvider: (@Sendable () async -> String?)? = nil,
        monitoringControl: (any MonitoringControl)? = nil,
        environment: [String: String] = ProcessInfo.processInfo.environment,
        modeSessionState: ModeSessionState = ModeSessionState(),
        posture: EstatePosture? = nil,
        referenceExpansionLimits: ReferenceExpansionLimits? = nil
    )
    public func registering(_ additional: EstateHandle) -> ToolDispatcher
    public func withMonitoringControl(_ control: (any MonitoringControl)?) -> ToolDispatcher
    public static func deriveBuildSerial() -> String
    public func dispatch(name: String, arguments: JSONValue) async throws -> JSONValue
    public static func textResult(_ text: String) -> JSONValue
    public static func textResultBlocks(_ blocks: [String]) -> JSONValue
    public static func errorResult(_ text: String) -> JSONValue
}

public struct ARIA_MCPDispatcher: Sendable {
    public struct ServerInfo: Sendable {
        public let name: String
        public let version: String
        public init(name: String, version: String)
    }
    public let info: ServerInfo
    public private(set) var tools: [ProjectedTool]
    public let tooling: ToolDispatcher?   // nil in community-only mode
    public private(set) var foregroundGate: ForegroundGate?   // the estate's gate a tools/call holds; nil in community-only mode until managerLane(_:foregroundGate:) sets it
    public init(
        info: ServerInfo,
        tooling: ToolDispatcher,
        firstPartyRecallPolicyAuthority: any FirstPartyRecallPolicyAuthority
            = FirstPartyNoGrantRecallPolicyAuthority()
    )
    public init(
        info: ServerInfo,
        communityHandler: any CommunityToolHandler,
        firstPartyHandler: (any FirstPartyToolHandler)? = nil,
        firstPartyProvider: (any FirstPartyProvider)? = nil,
        firstPartyRecallPolicyAuthority: any FirstPartyRecallPolicyAuthority
            = FirstPartyNoGrantRecallPolicyAuthority(),
        communityRecallPolicyAuthority: (any FirstPartyRecallPolicyAuthority)? = nil
    )
    public func handle(_ request: JSONRPCRequest) async -> JSONRPCResponse?
}

public struct StdioServer {
    public let dispatcher: ARIA_MCPDispatcher
    public init(dispatcher: ARIA_MCPDispatcher)
    public func run(
        input: FileHandle = .standardInput,
        output: FileHandle = .standardOutput,
        maxFrameBytes: Int = 4 * 1024 * 1024
    ) async
    public func handleFrame(_ frame: Data, output: FileHandle) async
    public func write(_ response: JSONRPCResponse, to output: FileHandle)
}

public struct HTTPServer: Sendable {
    public let dispatcher: ARIA_MCPDispatcher
    public let port: UInt16
    public let maxBodyBytes: Int
    public let topologyReader: (@Sendable (String?) async -> Data?)?
    public let concurrencyGate: ConcurrencyGate
    public let sseConcurrencyGate: ConcurrencyGate
    public let firstPartyAuth: FirstPartyAuthServer?
    public init(
        dispatcher: ARIA_MCPDispatcher,
        port: UInt16 = 4242,
        maxBodyBytes: Int = 4 * 1024 * 1024,
        topologyReader: (@Sendable (String?) async -> Data?)? = nil,
        concurrencyGate: ConcurrencyGate = globalConcurrencyGate,
        sseConcurrencyGate: ConcurrencyGate = globalSSEConcurrencyGate,
        firstPartyAuth: FirstPartyAuthServer? = nil,
        applicationService: (any FirstPartyApplicationService)? = nil
    )
    public func run() async throws
    public func serve(withFD fd: Int32) async
    public func bind() throws -> (fd: Int32, port: UInt16)
}

// ServingLib (SERVINGLIB_SPEC § 4 item 4): ConcurrencyGate, GateLivenessFailure, GateLivenessMonitor
public final class ConcurrencyGate: @unchecked Sendable {
    public let maxConcurrent: Int
    public let maxQueued: Int
    public init(maxConcurrent: Int = 64, maxQueued: Int = 256)
}

extension ConcurrencyGate {
    @discardableResult
    public func installLivenessMonitor(_ monitor: GateLivenessMonitor) -> Bool
}

public struct GateLivenessFailure: Error, Sendable, Equatable {
    public let bound: Duration
    public let stalledFor: Duration      // now minus the stall's start, at the report
    public let maxConcurrent: Int
    public let maxQueued: Int
    public init(bound: Duration, stalledFor: Duration, maxConcurrent: Int, maxQueued: Int)
}

public final class GateLivenessMonitor: Sendable {
    public static let defaultBound: Duration      // .seconds(900)
    public let bound: Duration
    public init(
        bound: Duration = GateLivenessMonitor.defaultBound,
        clock: any ServingClock,
        report: @escaping @Sendable (GateLivenessFailure) -> Void
    )
    public func gateShed(maxConcurrent: Int, maxQueued: Int)
    public func gateAdmitted()
    public func requestCompleted()
}

// AriaMCP
@discardableResult
public func installGateLivenessReporter(
    _ reporter: @escaping @Sendable (GateLivenessFailure) -> Void
) -> Bool

public struct SystemServingClock: ServingClock {   // ServingClock is ServingLib's
    public init()
    public func now() -> ContinuousClock.Instant    // ContinuousClock.now
}

public struct StderrLogger: Sendable {
    public init()
    public func log(_ message: String)              // one line to stderr
}
extension StderrLogger: ServingLogger {}            // ServingLogger is ServingLib's
extension ARIA_MCPDispatcher: JSONRPCHandler {}     // JSONRPCHandler is ServingLib's (§ 2.2)
```

A `ConcurrencyGate` with a monitor installed calls `gateShed` on every refused
`tryEnqueue`, `gateAdmitted` on every accepted one and `requestCompleted` on
every `release`; the monitor applies the gate-liveness rule of
ARIA_MCP_SPEC.md § 6.2 and calls `report` once per stall. The first
`installLivenessMonitor` on a gate wins and returns `true`; a later one returns
`false` and changes nothing. `installGateLivenessReporter` installs a monitor
with the default bound and the real clock, `SystemServingClock` (ServingLib
reads no clock of its own), on `globalConcurrencyGate`, the gate
every `HTTPServer` uses by default, and returns that install's result. The
reporter runs on the accept thread and must not block. With none installed
nothing is called. The host installs it before it serves; the kit installs
none and never exits on a report.

`ARIA_MCPDispatcher.managerLane(_:foregroundGate:)`, `HTTPServer`'s
`managerSetupWindowOpener` parameter and its read builders are in § 13.4.

`globalConcurrencyGate` reads `MOOTX01_HTTP_MAX_CONCURRENT` (default 64, clamped
1–1024) and `MOOTX01_HTTP_MAX_QUEUED` (default 256, clamped 0–4096);
`globalSSEConcurrencyGate` reads `MOOTX01_HTTP_MAX_SSE` (default 16, clamped
1–256) and queues nothing.

`ToolDispatcher`'s optional `referenceExpansionLimits:` overrides the user's
reference-expansion settings; when nil, construction loads them once through
`MootProductIdentity.Settings.load(configurationDirectory: MootProductIdentity.Storage.configurationDirectory)`.
The keys are `context_distill.reference_expansion_max_bytes` and
`context_distill.reference_expansion_max_ratio` (defaults 8,388,608 and 64).
`registering(_:)` and `withMonitoringControl(_:)` retain the resolved value without
loading settings again. The typed memory service requires the caller's resolved
value in `AriaV2MemoryOperations.init(backend:context:referenceExpansionLimits:)`;
there is no default on that initializer. The limits reach the ContextDistillLib
initializer, but its intent-span converter does not read them: the distilled
memory rendering is unchanged. The selected recall authority likewise requires
the resolved value (§ 14.3). For `moot_recall_distilled`, it passes the dispatcher's
settings-built or injected limits and the existing request instant to CognitionKit's
`DistilledRecall.Input`.

`ToolDispatcher.contradictionReferences` is the dispatcher's own contradiction
analysis cache: the public initializer creates one, and the copies that
`registering(_:)` and `withMonitoringControl(_:)` return share it. An
`analysis_ref` minted through one dispatcher does not resolve through another.

**Rust community-tool hook** (`rust/src/community_handler/`, the twin of the
Swift `CommunityToolHandler` and `FirstPartyRecallPolicy`):

```rust
pub trait CommunityToolHandler: Send + Sync {
    fn attach_estate(&self, coordinator: Arc<Mutex<EstateCoordinator>>,
                     handle: EstateHandle) {}   // default: no-op
    fn is_community_tool(&self, name: &str) -> bool;
    fn community_tool_list(&self) -> Vec<serde_json::Value>;
    fn dispatch(&self, name: &str, arguments: &serde_json::Value,
                recall_policy: FirstPartyRecallPolicy)
        -> Result<serde_json::Value, JSONRPCError>;
}

pub struct FirstPartyRecallPolicy {
    pub maximum_sensitivity: AdjectiveSensitivity,
    pub exportability: FirstPartyRecallExportability,
}
pub enum FirstPartyRecallExportability { Any, ExportableOnly }

impl FirstPartyRecallPolicy {
    pub const NO_GRANT: Self;   // (Elevated, Any)
    pub fn new(maximum_sensitivity: AdjectiveSensitivity,
               exportability: FirstPartyRecallExportability) -> Self;
    pub fn restricted_by(&self, other: &Self) -> Self;
}

pub struct ManagerLaneCapability { /* private */ }   // not Clone, Copy or Default
impl ManagerLaneCapability {
    #[cfg(feature = "test-seams")]
    pub fn for_testing() -> Self;   // only with the `test-seams` feature
}

pub struct AuthenticatedLane { /* private */ }
impl AuthenticatedLane {
    pub fn manager_session(capability: &ManagerLaneCapability) -> Self;
    pub fn recall_policy(&self) -> FirstPartyRecallPolicy;
}

impl Dispatcher {
    pub fn with_community_handler(self,
        handler: Option<Arc<dyn CommunityToolHandler>>) -> Self;
    pub fn handle_authenticated(&self, request: &JSONRPCRequest,
        lane: &AuthenticatedLane) -> Option<JSONRPCResponse>;
    pub fn with_stop_signal(self, signal: aria_mcp::runtime::StopSignal) -> Self;
    pub fn stop_signal(&self) -> aria_mcp::runtime::StopSignal;
    pub fn foreground_gate(&self) -> &genius_locus_kit::ForegroundGate;
    pub fn lattice_snapshot(&self) -> aria_mcp::read_snapshot::ReadSnapshot;
    pub fn admin_estates_snapshot(&self) -> aria_mcp::read_snapshot::ReadSnapshot;
    pub fn hosted_estates_listing(&self) -> serde_json::Value;
}

// aria_mcp::read_snapshot
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadSnapshot {                      // twin of Swift `AriaReadSnapshot`
    pub status: u16,
    pub body: Vec<u8>,
}

// aria_mcp::runtime
pub struct StopSignal { /* private */ }        // Clone + Send + Sync
impl StopSignal {
    pub fn is_stopped(&self) -> bool;
    pub fn wait(&self);
    pub fn wait_timeout(&self, timeout: Duration) -> bool;
}
pub struct StopSignalCloser { /* private */ }  // `close`, or drop, closes its signal
impl StopSignalCloser {
    pub fn new() -> (StopSignalCloser, StopSignal);
    pub fn close(self);
}
```

`restricted_by` is the twin of Swift `restricted(by:)`; no Rust lane calls it.
`AuthenticatedLane::manager_session(&capability)` returns a new session at
`NO_GRANT` on each call, held there whatever unlock grant is live; one capability opens many sessions.

`ManagerLaneCapability` (`aria_mcp::community_handler`) is the right to open
manager sessions, which decide as the trusted user. Its field is private, it
is not `Clone`, `Copy` or `Default`, and it has no public constructor. The
serve's hand-off (`runtime::run_mounted_with`) issues exactly one per serve and
hands it to the `on_dispatcher` hook with the dispatcher. `for_testing()` is
compiled only with the `test-seams` feature. `test-seams` is dev-only and is
turned on only by aria-mcp's own dev-dependency. Another crate that needs
aria-mcp's package fixtures turns on `test-support` instead. In a build without
`test-seams`, outside aria-mcp the only capability is the one a serve hands
its host. The bar is that the type has no public constructor; the serve that
hands it out, `run_mounted_with`, is public (§ 14.2.1). It is the Rust twin of
Swift's `FirstPartyManagerLaneCapability` (§ 13.4) in shape: Rust has no
first-party authenticator, so the serve's hand-off issues one capability per
serve, where Swift's `FirstPartyAuthServer.managerLaneCapability()` issues one
per server; nothing calls the hand-off a second time, so Rust has no twin of
`alreadyIssued`. The bar differs: Swift issues only when the server's
installation root reads, which in release builds takes the Keychain
entitlement. Rust has no installation-root or entitlement check, so any
in-process caller of `run_mounted_with` receives that serve's capability.

On `handle_authenticated` the stable first-party provider is always present: it
needs no `ServerConfig` or runtime change. Its host's manager lane calls
`Dispatcher::handle_authenticated` with one `AuthenticatedLane` per connection.
The host takes the serve's dispatcher and its `ManagerLaneCapability` from the
`on_dispatcher` hook of `runtime::run_mounted_with` (§ 14.2.1): the hook is
called once, after the default estate and the mounts are open and the
community handler is attached, and before the open lane (HTTP or stdio)
serves, and it receives the same `Arc<Dispatcher>` the open lane serves. No lane in this kit calls
`handle_authenticated`; mootx01's manager lane does, through that hook. Rust
serves the provider only here, on the manager lane.

`Dispatcher` is `Send + Sync`. A host's manager-lane listener calls
`handle_authenticated(&req, &lane)` from its own threads, with one
`AuthenticatedLane::manager_session(&capability)` lane per connection,
concurrently with the open lane. The open
lane itself stays serialized, one call at a time.

`Dispatcher::stop_signal()` returns the dispatcher's `StopSignal`:
`is_stopped` reads it, `wait` blocks until it closes, and `wait_timeout`
returns `false` if it is still open when the timeout ends. A signal closes
when its `StopSignalCloser` closes: `StopSignalCloser::new()` returns a new
open signal with its closer, and `with_stop_signal` gives a dispatcher that
signal. The dispatcher `run_mounted_with` builds has its signal closed when the
open lane stops (stdio EOF, or the HTTP transport returning, which happens only
on a transport failure), before the estate hosts stop, so a manager-lane
listener can wind down with it. A dispatcher given no signal never closes it.
A `StopSignalCloser` closes its signal when `close` is called, or when it is
dropped.

`CommunityToolHandler::attach_estate` has a default body that does nothing. The
runtime calls it once, before the `on_dispatcher` hook, with the coordinator
and handle of the default estate it opened and serves, so a Community handler
works on that estate and never opens it a second time (parity with
Swift's one shared open).

The `on_dispatcher` hook, `StopSignal` with `StopSignalCloser`, and
`attach_estate` are Rust-only host seams: Swift shares the daemon's one
estate open and holds the dispatcher it serves in-process
(`apps/mootx01/Sources/MootCommunityDaemon/CommunityResidentMain.swift:215-224`,
the one open every coordinator shares; `makeCommunityDispatch`, `:506-572`;
`residentServe(dispatcher:)`, `:640-669`).

`lattice_snapshot`, `admin_estates_snapshot` and `hosted_estates_listing` are
Rust-only host seams too, the twins of Swift's `HTTPServer` read
builders (§ 13.4). `lattice_snapshot` and `admin_estates_snapshot` return the
status and body the open lane serves for `GET /api/lattice` and
`GET /api/admin/estates` (§ 13.1). `hosted_estates_listing` returns
`{"hosted":[...]}` with the same rows, keys and order as the admin snapshot.
Rust has no `mootx01/host/hosted-estates` method: the host answers it from this
listing, as mootx01's Swift `ManagerLaneAriaBackend` does with
`hostedEstatesListing`. On `handle_authenticated`, `ping` with an `id` answers
`{}`, as Swift's manager session does. A notification (no `id` key, `ping`
included) gets no reply: `handle_authenticated` returns `None`, as Swift's
manager session sends none. A request whose `id` is `null` is answered.

- `initialize` adds `serverInfo.first_party_provider`, the provider's five-key
  discovery record, and advertises no first-party wire capability.
- `tools/list` lists the 28 provider tools sorted by public name, each with
  its MCP `annotations`, then the handler's community tools.
- `tools/call` first applies the `schema_version` format gate (a mismatch is
  `-32602` with `schema_version '<value>' not accepted by this server`). A name
  the handler owns then goes to the handler with the lane's recall policy,
  unchanged. A provider name next passes the provider's admission: the call's
  `first_party_provider` tuple must equal an admitted tuple (`1.3.0` current;
  `1.2.0`, `1.1.0` and `1.0.0` each held to its own argument grammar), else
  `-32602` with `stable FirstPartyProvider calls require a matching
  first_party_provider compatibility record`. Any other name is method not
  found and never reaches the public v2 surface.
- Every provider call runs at `FirstPartyRecallPolicy::NO_GRANT` (Elevated,
  any exportability), pinned explicitly; a live unlock grant never lifts it.
  A refusal's meta carries `build_id` `1.3.0`, the provider's
  capability digest, the operation's effect and `completeness` `incomplete`.
  The provider decides as the trusted user only on a `NO_GRANT` call; under
  any other policy it refuses the user's decisions with
  `recall_policy_restricted` (§ Security boundaries for review, lenses, and
  memory reads). Every public `AuthenticatedLane` is a manager session at
  `NO_GRANT`, so no public Rust lane carries another policy.
- The provider's session state (memory-list cursors, the surfaced-recall
  ledger) belongs to one `AuthenticatedLane`. Each `manager_session(&capability)` call is a
  new session, so a host holds one lane per manager connection and reuses it
  for every call on that connection.
- A provider dereference (`moot_memory_get`, and `moot_update_memory`,
  `moot_withdraw_memory`, `moot_confirm_memory` and `moot_move_memory`) marks
  each memory that session's searches surfaced as used, as the public lane
  does (ARIA_MCP_SPEC § 7.3, the reward trace; the five verbs are in
  FIRST_PARTY_PROVIDER_SPEC § 3), at the host's posture. Swift's
  `FirstPartyProviderExecutor` does the same through
  `AriaV2SurfacedRecallUsageLedger`, at its own posture: the init's `posture:`,
  or when nil the one `MOOTX01_FROZEN` names, as the public dispatcher reads it
  when its host passes none. No host passes a posture to the Swift provider.
- Under the frozen posture the provider, in both ports, refuses every tool in
  the refused set (§12.2) with the public lane's refusal (`estate_frozen`, the
  same text, not retryable), right after argument validation and before its
  estate, session and policy checks; it writes nothing. It runs
  `moot_memory_search` with internal recall origin.

The provider module, `aria_mcp::first_party_provider` (the twin of Swift
`FirstPartyProviderCatalog`, `FirstPartyProviderExecutor` and
`FirstPartyProviderAdmission`), exports:

- `PROVIDER_NAME` (`"FirstPartyProvider"`), `CONTRACT_VERSION` (`"1.3.0"`) and
  `SUPPORTED_ARIA_VERSION` (`"v2"`);
- the older admitted tuples, each a contract version and its capability
  digest: `PREVIOUS_CONTRACT_VERSION` (`"1.2.0"`) and
  `PREVIOUS_CAPABILITY_DIGEST`, `PRIOR_CONTRACT_VERSION` (`"1.1.0"`) and
  `PRIOR_CAPABILITY_DIGEST`, `LEGACY_CONTRACT_VERSION` (`"1.0.0"`) and
  `LEGACY_CAPABILITY_DIGEST`;
- `capabilities()`, the 13 capability names, and `descriptors()`, the 28
  operation descriptors in catalog order;
- `capability_digest()`, computed with the shared v2 digest and equal to
  Swift's
  (`071b40ea4ca8c4f2df722d102e41ee643bc6c26a3bcdbb2b0a326a42f17c4e47`);
- `discovery()`, the five-key discovery record, and `compatibility()`, the
  three-key tuple (`contract_version`, `aria_supported_version`,
  `capability_digest`) a caller passes back;
- `admitted_contract_version(tuple)`, the admitted contract version a tuple
  object names exactly, or none;
- `validate_arguments(name, arguments, contract_version)`, which holds a
  call's arguments to that contract version's grammar.

The provider adds these public v2 items, each reached on the public lane only
with its neutral value:

- `v2::recall_lens::execute_precise_recall_under(coordinator, handle, request,
  now_millis, maximum_sensitivity: Option<AdjectiveSensitivity>)`:
  `execute_precise_recall` with an explicit ceiling; `Some` adds
  `SensitivityAtMost` to the recall filter, and `execute_precise_recall` passes
  `None`.
- `v2::lens_lower::CoordinatorRecallLensLower::with_maximum_sensitivity(self,
  Option<AdjectiveSensitivity>) -> Self`: the lower for a caller with an
  explicit ceiling; keystones then reads through the admission frame and drops
  every ranked drawer it hides. `new` leaves it `None`.
- `v2::knowledge_journal::V2FactSearchRequest.source_id_exact` and
  `.subject_exact` (`Option<String>`): the provider's exact source and subject
  selectors, literal and case-sensitive (`Some("")` selects sourceless facts).
  They are provider-only: the public decoder leaves both `None` and refuses
  either key as undeclared.

The contract is FIRST_PARTY_PROVIDER_SPEC.md and
FIRST_PARTY_PROVIDER_INTERFACE.md. Rust has no first-party server, no
`POST /mcp/first-party` wire and no in-process owner entry (§ 14.4).

`Dispatcher::handle` (stdio, the open HTTP loopback lane, the public v2 lane)
never lists or dispatches a community tool, even with a handler set, and never
reaches the provider: its `tools/call` serves the public v2 catalog under the
public grammar. No lane in the Rust runtime calls `handle_authenticated`: the
Rust community handler and provider are reached only through a host's manager
lane, which takes the dispatcher and the serve's `ManagerLaneCapability` from
`run_mounted_with`'s `on_dispatcher` hook.

### 14.2 Governor

The governor is NeuronKit's `AutonomicGovernor`, not a type of this package.
AriaMcpKit drives and adapts it: the Swift resident composition
(`AriaResident`, `Sources/AriaResident/AriaResident.swift` and its `AriaResident+*.swift` extensions) constructs it
with the base tick from `MOOTX01_BRAIN_TICK_MS` (default 5000 ms) and injects
the host seams (graph analytics, HNSW maintenance through
`EstateHNSWGraphMaintenance`, topology snapshots); the Rust serve runtime
(`rust/src/runtime.rs`) does the same and adapts its topology output through
`rust/src/governor_topology_adapter/stats_store_topology_sink.rs`.

```swift
// NeuronKit (packages/kits/NeuronKit/Sources/NeuronKit/Governor/AutonomicGovernor.swift)
public actor AutonomicGovernor {
    public init(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        baseTickMs: Int = 5000,
        // cadence, topology, graph-analytics, HNSW, pool and GC-sweep seams
        ...,
        clock: @escaping @Sendable () -> Date = { Date() }
    )
    public func run() async
    @discardableResult public func tick(now: Date) async -> GovernorReport
}
```

The Rust `AutonomicGovernor` (`neuron_kit::autonomic_governor`) owns its
serial-lane standing-signal scheduler and exposes registration
(`register_standing_signal`, `unregister_standing_signal`,
`register_default_standing_signals`), status (`signal_status`), open-count
(`open_signal_count`), request-fire (`signal_request_fire`), `tick` and
`run_loop`. Resident bootstrap registers the default signals once; stdio
does not.

### 14.2.1 Estate host and mounts

The per-estate host (`EstateHost`) and the mount composition. The behaviour is
in Spec § 11.7. This section gives the public surface, the duty state, the stop report and the
Swift-to-Rust mapping of the stop signal. Both ports carry the same contract:
one host per served estate, the default included.

Swift (`AriaResident`; `Sources/AriaResident/EstateHost.swift`,
`Sources/AriaResident/AriaResident+RunResidentDaemon.swift`):

```swift
public struct EstatePIDMarker: Sendable, Equatable {
    public let url: URL
    public let contents: String
    public init(url: URL, contents: String)
}

public enum MountProvenance: Sendable, Equatable {
    case recorded(name: String)          // recorded in the estate catalog; removed with `mootx01 db unmount <name>`
    case commandLine(argument: String, position: Int)
                                         // given as `--mount <argument>`, the `position`-th `--mount` (1-based, host-supplied,
                                         // not validated); a skip line shows it as `#<position> <argument, password redacted>`
    case recordedAndCommandLine(name: String, argument: String, position: Int)
                                         // recorded in the catalog's mount list and also given as `--mount <argument>`;
                                         // the skip line names `name` and both removals, the argument as `#<position> <redacted>`
}

public struct EstateMount: Sendable {
    public let handle: EstateHandle
    public let marker: EstatePIDMarker?
    public let provenance: MountProvenance?   // nil: a skip line names the estate UUID and carries no action
    public init(handle: EstateHandle, marker: EstatePIDMarker?, provenance: MountProvenance? = nil)
}

public enum EstateHostOwnership: Sendable, Equatable {
    case caller   // the default estate: never closed, writes no marker
    case host     // a mount: writes the marker on start; closes and removes it on stop
}

public struct EstateHostStopReport: Sendable, Equatable {
    public let workersJoined: Int
    public let liveWorkersAtClose: Int
    public let closed: Bool
    public let closeError: String?
    public init(workersJoined: Int, liveWorkersAtClose: Int, closed: Bool, closeError: String?)
}

public enum AriaResident {
    public static func runResidentDaemon(
        dispatcher: ARIA_MCPDispatcher,
        kit: GeniusLocusKit,
        handle: EstateHandle,
        config: ResidentConfig,
        now: Date,
        connectionSecret: String?,
        mounts: [EstateMount] = [],
        serve: (@Sendable ([EstateHostStatus]) async throws -> Void)? = nil,
        mountSkipReporter: (@Sendable (String) -> Void)? = nil
    ) async throws
    public static func parseHTTPPort(banner: String, raw: String?) -> HTTPPortSetting

    public enum HTTPPortSetting: Equatable, Sendable {
        case unset
        case port(UInt16)
        case refused(HTTPPortRefusal)
    }

    public struct HTTPPortRefusal: Equatable, Sendable {
        public let banner: String
        public let value: String          // the MOOTX01_HTTP_PORT value, unmodified
        public init(banner: String, value: String)
        public var message: String { get }
    }
}
```

`now` is the launch time every host it builds is given (`EstateHostConfig`'s
launch time): the served derived-accelerator rebuild runs at it, and the function
reads no clock for it. `connectionSecret` is the default PostgreSQL estate's
connection string, nil for a SQLite or in-memory default; it goes to the default
host only, and each mount host gets nil (Swift mounts are SQLite only). The default
host launches the derived-accelerator rebuild when `serve` is nil; with a caller
`serve` the kit launches none for the default estate. Every mount host launches it.
Under a frozen posture no host launches it; a dispatcher with no tooling counts as
not frozen. The rebuild runs in the background, logs
`derived accelerators rebuilt (background)` when it finishes, and on failure logs
`AriaResident derived accelerator rebuild failed: <error>` with the error passed
through PersistenceKit's `redactPostgresSecrets(_:connectionString:)` with the
host's `connectionSecret`.

With `serve` nil, `runResidentDaemon` binds the HTTP listener before any estate
host starts and runs the accept loop while the hosts start. A bind failure throws
before any host starts, so no host starts or stops and the caller still owns the
mount estates. With a caller `serve`, the closure is entered before the host starts
finish and receives the same live roster. The monitoring, metrics and vault tasks
start while the hosts start. The daemon returns only after the starts have finished
and the hosts have stopped, mounts first.

`AriaResident` has no redactor of its own. Its error lines, the duty failure line
and the estate host's start, stop, close and launch failure lines among them, pass
through PersistenceKit's `redactPostgresSecrets(_:connectionString:)`, and the
Rust lines pass through PersistenceKit's `redact_postgres_secrets`
(PERSISTENCEKIT_SPEC, connection-string redaction).

`parseHTTPPort(banner:raw:)` reads a `MOOTX01_HTTP_PORT` value: nil or empty is
`.unset`; ASCII digits only, leading zeros allowed, naming a port in 0–65535 is
`.port`; anything else, a sign included, is `.refused`, with `value` unmodified.
`HTTPPortRefusal.message` is
`<banner> fatal: MOOTX01_HTTP_PORT='<value>' is not a valid TCP port (0–65535).`
The caller prints it and exits 1. The Rust twin is `aria_mcp::runtime::parse_http_port`.

A given `mountSkipReporter` is called once per skipped mount, in mount order,
with exactly the line written to stderr (§ 2.8), and never when the admission
throws. When it is nil (the default), the kit writes the line to the unified log
(`Logging.osLog`) at warning level: the mount (its recorded name, its `--mount`
argument, or its UUID) and the action that repeats it are marked `privacy: .private`, and the
skip reason is marked `privacy: .public`. The kit redacts no paths itself; the
unified log shows the private parts as `<private>` unless private-data logging
is enabled on the device. A host that wants its own path handling in a platform
log passes its own Warning-level reporter.

The duty state and the host status (`AriaMCP`; `Sources/AriaMCP/EstateDutyState.swift`, `Sources/AriaMCP/EstateHostStatus.swift`).
The admin estates listing reads them. `AriaResident.runResidentDaemon` builds
the hosts before the HTTP server and passes the status of the default host and of
each mount to it through the `estateHosts:` parameter of `HTTPServer.init`, which
defaults to `[]`. `ToolDispatcher.registeredEstates` is a read-only list of the
estates registered with the dispatcher, the default included.

The lane method `mootx01/host/hosted-estates` (§ 13.3) reads the same listing on
a serve without dispatcher tooling. `HTTPServer.init` takes
`estateKit: GeniusLocusKit? = nil` beside `estateHosts:`. A resident that serves
the lane method passes both: with `estateKit` set, the first entry of
`estateHosts:` is the default estate, and its backend and mount state are read
through `estateKit`.

`runResidentDaemon`'s `serve` closure receives the host roster as its one
argument: the default host's `EstateHostStatus` first, then one per mount it did
not skip, in mount order, the same array the built-in HTTP server reads as `estateHosts:`. A caller
that serves through its own transport builds its `HTTPServer` inside the closure
and passes that roster as `estateHosts:`, so the listing and the lane method read
the live duty state of the hosts the daemon is starting or has started, with no
host of the caller's own; a host still starting reads `starting`. With `serve` nil the daemon builds the HTTP server itself and the argument
does not arise. Rust has no `serve` closure; it is unchanged.

```swift
public enum EstateDutyState: String, Sendable, Equatable, CaseIterable {
    case notStarted, starting, running, stopped, unhosted   // rawValue is the fixture word
}

public struct EstateHostStatus: Sendable {
    public let handle: EstateHandle
    public init(handle: EstateHandle, dutyState: @escaping @Sendable () -> EstateDutyState)
    public var dutyState: EstateDutyState { get }
}
```

Internal to `AriaResident`, not exported: `actor EstateHost` (`init(kit:handle:config:)`,
`start() async throws`, `stop() async -> EstateHostStopReport`,
`nonisolated var liveWorkerCount`, `nonisolated var dutyState`, `nonisolated var status`, `addTestWorker(_:)`); `struct EstateHostConfig`;
`final class EstateHostStopSignal`; `final class EstateHostWorkerLedger`;
`enum EstateHostError` (`stopped`, `mountsRefusedFrozen`,
`mountsRefusedNoPosture`, `markerWriteFailed(path:)`); `struct MountAdmission`
(`admitted: [EstateMount]`, `skipped: [MountSkip]`, both in mount order);
`struct MountSkip` (`estateUUID`, `provenance`, `reason`, `logLine`, a
`MountSkipLogLine`, and `message`, the skip line of § 2.8);
`struct MountSkipLogLine` (`privateMount`, `publicReason`, `privateAction`,
`text`, `writeToUnifiedLog()`); `enum MountSkipReason` (`defaultEstate`, `repeatsMount`);
`AriaResident.redactConnectionPassword(_:) -> String` (the `***` redaction of
§ 2.8); and
`AriaResident.admitMounts(_:defaultHandle:frozen: Bool?) throws -> MountAdmission`
(`frozen` is nil when the posture cannot be read).

`admitMounts` throws `mountsRefusedNoPosture` or `mountsRefusedFrozen` when
there is any mount and the posture is unreadable or frozen; nothing has started
then. Otherwise it admits the mounts in order and skips each whose estate is the
default's (`defaultEstate`) or an earlier admitted mount's (`repeatsMount`).
`runResidentDaemon` calls it before it builds any host, prints each skip's
`message` on stderr and hands the same line to `mountSkipReporter`, or with none
given writes its `logLine` to the unified log, builds hosts
for the admitted mounts only, and never closes a skipped mount's handle.

Rust (`aria_mcp`; `rust/src/estate_host.rs` and `rust/src/estate_host/`, `rust/src/runtime.rs` and
`rust/src/runtime/`, `rust/src/estate_registry.rs`):

```rust
pub enum EstateHostOwnership { Caller, Host }   // Debug, Clone, Copy, PartialEq, Eq

pub struct EstatePidMarker {
    pub path: PathBuf,
    pub contents: String,
}

pub struct EstateHostStopReport {
    pub workers_joined: usize,
    pub live_workers_at_close: usize,
    pub closed: bool,
    pub close_error: Option<String>,
}

pub struct GovernorPoolPaths {
    pub dir: PathBuf,
    pub table_artifact: PathBuf,
}

#[derive(Clone)]
pub struct EstateHostConfig {
    pub ownership: EstateHostOwnership,
    pub marker: Option<EstatePidMarker>,
    pub pool_paths: Option<GovernorPoolPaths>,
    pub duty_cadence_secs: u64,
    pub fast_cadence_secs: u64,
    pub slow_duty_secs: u64,
    pub anomaly_sweep_secs: u64,
    pub launches_matrix_refresh: bool,
    pub launch_now_ms: i64,
    pub connection_secret: Option<String>,
    pub stats_store: Option<Arc<observer_sink::StatsStore>>,
    pub settings_directory: Option<PathBuf>,
    pub duty_limits: DutyLimits,
}

impl EstateHostConfig {
    pub fn new(ownership: EstateHostOwnership, launch_now_ms: i64) -> Self;
    pub fn from_settings(
        ownership: EstateHostOwnership,
        settings: &moot_product_identity::settings::ProductSettings,
        settings_directory: Option<PathBuf>,
        launch_now_ms: i64,
    ) -> Self;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstateDutyState { NotStarted, Starting, Running, Stopped, Unhosted }

impl EstateDutyState {
    pub fn label(self) -> &'static str;   // the fixture word
}

#[derive(Clone)]
pub struct EstateHostStatus { /* private fields */ }

impl EstateHostStatus {
    pub fn estate_id(&self) -> uuid::Uuid;
    pub fn duty_state(&self) -> EstateDutyState;
}

pub struct EstateHost { /* private fields */ }

impl EstateHost {
    pub fn new(estate: OpenEstate, config: EstateHostConfig) -> Self;
    pub fn estate_id(&self) -> uuid::Uuid;
    pub fn live_worker_count(&self) -> usize;
    pub fn live_worker_counter(&self) -> Arc<AtomicUsize>;
    pub fn add_test_worker(&mut self, body: Box<dyn FnMut() -> ControlFlow<()> + Send + 'static>); // test seam; Break ends the worker
    pub fn set_launch_probe(&mut self, probe: Arc<dyn Fn(&LaunchStep) + Send + Sync>); // test seam (feature test-seams)
    pub fn set_line_sink(&mut self, sink: Arc<dyn Fn(&str) + Send + Sync>); // test seam (feature test-seams)
    pub fn start(&mut self) -> Result<(), String>;
    pub fn stop(&mut self) -> EstateHostStopReport;
    pub fn status(&self) -> EstateHostStatus;
}

// estate_host::launch_step (feature test-seams only)
pub enum LaunchStep { OrtLibraryRecorded, WorkerSpawned(String), MatrixRefreshLaunched }   // Debug, Clone, PartialEq, Eq

pub enum MountProvenance {
    Recorded { name: String },          // recorded in the estate catalog; removed with `mootx01 db unmount <name>`
    CommandLine { argument: String, position: usize },
                                        // given as `--mount <argument>`, the `position`-th `--mount` (1-based, host-supplied,
                                        // not validated); a skip line shows it as `#<position> <argument, password redacted>`
    RecordedAndCommandLine { name: String, argument: String, position: usize },
                                        // recorded in the catalog's mount list and also given as `--mount <argument>`;
                                        // the skip line names `name` and both removals, the argument as `#<position> <redacted>`
}

pub struct EstateMountSpec {
    pub estate: RuntimeEstate,
    pub marker: Option<EstatePidMarker>,
    pub provenance: MountProvenance,
}

impl EstateRegistry {
    pub fn open_mount(&self, estate: RuntimeEstate) -> Result<OpenEstate, String>;
    pub fn register_inmemory(&mut self, owner: &str) -> Uuid;
    pub fn register_inmemory_with(&mut self, owner: &str, opening: EstateOpening) -> Uuid;
    pub fn new_sqlite_for_maintenance_with_report_at(path: &str, owner: &str, now_millis: i64)
        -> Result<(Self, MigrationChainReport), String>;
    pub fn new_sqlite_for_maintenance_with(path: &str, owner: &str, opening: EstateOpening, now_millis: i64)
        -> Result<(Self, MigrationChainReport), String>;
}

pub fn run(banner: &str, version_skew: &str,
           update_advisory: Option<crate::dispatcher::UpdateAdvisoryProvider>,
           estate: RuntimeEstate, install_recall_settings: bool, now_ms: i64);
pub fn run_mounted(banner: &str, version_skew: &str,
           update_advisory: Option<crate::dispatcher::UpdateAdvisoryProvider>,
           estate: RuntimeEstate, install_recall_settings: bool,
           mounts: Vec<EstateMountSpec>, now_ms: i64);
pub fn run_mounted_with(banner: &str, version_skew: &str,
           update_advisory: Option<crate::dispatcher::UpdateAdvisoryProvider>,
           estate: RuntimeEstate, install_recall_settings: bool,
           mounts: Vec<EstateMountSpec>, now_ms: i64,
           community_handler: Option<Arc<dyn CommunityToolHandler>>,
           on_dispatcher: impl FnOnce(Arc<Dispatcher>, ManagerLaneCapability) + Send);
pub fn validate_mounts(mount_count: usize, http_mode: bool, frozen: bool)
    -> Result<(), String>;
pub fn install_mount_skip_reporter(reporter: fn(&MountSkipReport));
pub fn redact_connection_password(text: &str) -> String;
pub fn parse_http_port(banner: &str, raw: Option<&str>) -> HttpPortSetting;
pub fn install_serve_launch_probe(probe: Arc<dyn Fn(&LaunchStep) + Send + Sync>);   // feature test-seams only

// aria_mcp::runtime (rust/src/runtime/http_port_setting.rs, http_port_refusal.rs)
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HttpPortSetting { Unset, Port(u16), Refused(HttpPortRefusal) }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpPortRefusal {
    pub banner: String,
    pub value: String,                  // the MOOTX01_HTTP_PORT value, unmodified
}

impl HttpPortRefusal {
    pub fn message(&self) -> String;
}

// aria_mcp::runtime (rust/src/runtime/mount_skip_report.rs)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MountSkipReport {
    pub line: String,                   // private: the § 2.8 skip line, as written to stderr
    pub estate_uuid: Option<Uuid>,      // public: the repeated served estate's UUID; None for OpenFailed
    pub marker: Option<PathBuf>,        // private: the spec's marker.path; the skipped mount never writes it
    pub reason: MountSkipReason,        // public
}

// aria_mcp::runtime (rust/src/runtime/mount_skip_reason.rs)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MountSkipReason {
    ServedDirectory,                    // the estate directory is already served
    ServedFile,                         // the estate file is already served
    OpenFailed,                         // the open's error, the coordinator's UUID repeat included
}
```

The four cadence fields of `EstateHostConfig` are seconds between a duty
worker's claims, each used as at least 1 (Spec § 11.7, duty schedule):
`duty_cadence_secs` for the fact-extraction worker and the interval signal 14
is registered with at start (`from_settings` takes
`duties.fact_extraction_cadence_seconds`), `fast_cadence_secs` for span encode,
facts backfill and the basis retrain, `slow_duty_secs` for subject backfill,
lattice score, wing lexicon, room topics, chest re-bin and root rebuild, and
`anomaly_sweep_secs` for the anomaly sweep. `new` and `from_settings` set
`slow_duty_secs` to 300 and `anomaly_sweep_secs` to 86400. Swift's internal
`EstateHostConfig` carries the same two periods as `slowDutySeconds` and
`anomalySweepSeconds`, with the same defaults.

`launch_now_ms` is the instant, in epoch milliseconds, the host's matrix refresh
runs at; `new` and `from_settings` take it as a required argument, and the refresh
reads no clock of its own. `connection_secret` is the PostgreSQL connection string
of the estate the host serves, whether the default estate or a mount;
`run_mounted_with` sets it for each, and it is `None` for an estate that is not
PostgreSQL (`new` and `from_settings` set `None`). The matrix-refresh failure lines
are redacted against it with `redact_postgres_secrets`. A refresh logs
`derived accelerators rebuilt (background)` when it finishes, or
`warning: matrix refresh failed: <redacted error>` or
`warning: matrix refresh request failed: <redacted error>`. Test seam (feature
`test-seams` only): `EstateHost::set_line_sink` receives each matrix-refresh line
as it is written to stderr. Swift's internal `EstateHostConfig` carries the same
instant as `launchNow` and the secret as `connectionSecret`, and a `frozen` flag
with no default; a frozen host launches no derived-accelerator rebuild.

Every `EstateMountSpec` carries its `provenance`, set by the host: the skip line
of § 2.8 takes the mount's name and its action from it, for a SQLite, PostgreSQL
or in-memory mount alike. `redact_connection_password` is the `***` redaction
the line applies to a `CommandLine` or `RecordedAndCommandLine` argument.

`install_mount_skip_reporter` installs one process-wide reporter. `run_mounted`
prints each skipped mount's `report.line` to stderr, then calls the reporter
with the report, once per skipped mount, in mount order, and never for a fatal
refusal. The `line` is exactly the stderr line (a `CommandLine` or
`RecordedAndCommandLine` argument masked by the § 2.8 rule, no path redaction).
With none installed nothing is called. The kit does not parse an open's error
text, so an `OpenFailed` report has no `estate_uuid`, even for a byte copy of a
served estate refused by the coordinator inside the open. The report carries
`marker` so the host's exit can remove markers only for mounts the runtime
opened. A reporter that writes a platform log logs at Warning and keeps `line`
and `marker` private or redacted; `reason` and `estate_uuid` name no path and
no mount. A consuming host MUST install such a reporter; the kit installs none,
and no host is assumed to have one.

```rust
// serving_lib (SERVINGLIB_SPEC § 4 item 4)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateLivenessFailure {      // also Display and std::error::Error
    pub bound: Duration,
    pub stalled_for: Duration,        // now minus the stall's start, at the report
    pub max_concurrent: usize,
    pub max_queued: usize,
}

pub struct GateLivenessMonitor { /* private fields */ }

impl GateLivenessMonitor {
    pub const DEFAULT_BOUND: Duration = Duration::from_secs(900);
    pub fn new(bound: Duration,
               now: Arc<dyn Fn() -> Instant + Send + Sync>,
               report: Arc<dyn Fn(GateLivenessFailure) + Send + Sync>) -> Arc<Self>;
    pub fn bound(&self) -> Duration;
    pub fn gate_shed(&self, max_concurrent: usize, max_queued: usize);
    pub fn gate_admitted(&self);
    pub fn request_completed(&self);
}

impl ConcurrencyGate {
    pub fn install_liveness_monitor(&self, monitor: Arc<GateLivenessMonitor>) -> bool;
}

// aria_mcp::http_server
pub fn install_gate_liveness_reporter(reporter: fn(GateLivenessFailure)) -> bool;
```

These are the Rust twins of the Swift gate-liveness declarations (§ 14.1), with
the same behaviour: a gate with a monitor installed calls `gate_shed` on every
refused `try_enqueue`, `gate_admitted` on every accepted one and
`request_completed` on every `release`, and the monitor applies the
gate-liveness rule of ARIA_MCP_SPEC.md § 6.2. The first
`install_liveness_monitor` on a gate wins and returns `true`; a later one
returns `false` and changes nothing. `install_gate_liveness_reporter` installs
one process-wide reporter: the first call wins and returns `true`, a later one
returns `false` and changes nothing. `run_http_loop` builds its gates through
`http_gates_from_env` (not public API; exposed only through `test_seams`, § 15.2), which reads the
installed reporter and, when there is one, installs a monitor (`DEFAULT_BOUND`,
`Instant::now`, the reporter) on the request gate, so `run_http_loop` and
`run_mounted` serve with it. The host installs it before `run_mounted`. The
reporter runs on the accept thread and must not block. With none installed nothing is called. The kit installs
none and never exits on a report.

`run_mounted` refuses the whole serve, before any estate opens, on the stdio
transport with mounts and under the frozen posture with mounts (exit 1, § 2.8).
It opens the default estate (exit 1 when that fails), then each mount in order.
A mount whose SQLite directory, compared after symlinks are resolved, is the
default's or an earlier mount's is skipped before it opens; so is a mount whose
`estate.sqlite` is the default's or an earlier mount's database file by identity
(the same canonical path or, on Unix, the same device and inode, either match
counting; canonical path only on Windows; a file that does not exist yet has no
identity); a detected file repeat is skipped without opening it. The
directory is checked before the file. A mount whose
`open_mount` returns `Err`, the coordinator's repeated-estate refusal included,
is skipped with that error as its message. A skip prints the mount skip line of
§ 2.8, hands its `MountSkipReport` to the installed reporter, and leaves every other estate open;
only the admitted mounts get an `EstateHost`. Open defect (§ 17): a mount the
coordinator refuses as a repeated estate has its `estate.sqlite` changed inside
`open_mount` before the refusal. `open_mount` refuses a SQLite mount whose
manifest the refresh would refuse before it creates anything (§ 2.8). Open
defect (§ 17): an `open_mount` that fails after the store is created can leave
the files it created.

`validate_mounts` is pure and opens nothing. When `mount_count` is not zero it
returns the whole-serve refusal for a stdio serve (`http_mode` false) or a
frozen one, in the texts of § 2.8; otherwise `Ok`. A repeated estate UUID is
not its concern: the coordinator refuses it at admission.

`EstateHost` implements `Drop`: a started host that is not stopped is stopped
and joined, except while unwinding from a panic (then only the stop is latched).
Rust `run` calls `run_mounted` with an empty mount list. Each of the three takes
`now_ms`, the launch instant in epoch milliseconds, which `run_mounted_with` gives
every host it builds as `EstateHostConfig.launch_now_ms`. `run_mounted_with` is
`run_mounted` with a community handler (§ 14.1) that it sets on the serve's
`ServerConfig`, and an `on_dispatcher` hook. After the default estate and the
mounts are open, it calls the handler's `attach_estate` once (when a handler
is set) with the default estate, then the hook once with the `Arc<Dispatcher>` the open lane serves
and the serve's one `ManagerLaneCapability`, before that lane (HTTP or stdio)
serves; it closes that dispatcher's stop signal when the open lane stops,
before the estate hosts stop (§ 14.1). `run_mounted` passes `None` and a hook
that ignores both arguments, so its serve's capability is dropped unused and
that serve opens no manager session.

**HTTP port setting.** `parse_http_port(banner, raw)` reads a `MOOTX01_HTTP_PORT`
value: `None` or an empty string is `Unset`; a value of ASCII digits only, leading
zeros allowed, that names a port in 0–65535 is `Port(u16)`; anything else, a sign
included, is `Refused(HttpPortRefusal { banner, value })`, with `value` unmodified.
`HttpPortRefusal::message()` is
`<banner> fatal: MOOTX01_HTTP_PORT='<value>' is not a valid TCP port (0–65535).`
`run_mounted_with` calls it right after its starting line, before the frozen guard
and before any estate opens, and on a refusal prints the message and exits 1. Swift's
twin is `AriaResident.parseHTTPPort(banner:raw:)` (§ 14.2.1, Swift), with the same
grammar and the same message.

**Launch steps (feature `test-seams` only).** `EstateHost::set_launch_probe` hands
a host a probe that start calls once per `LaunchStep`: `OrtLibraryRecorded` after it
records the ONNX Runtime library path, `WorkerSpawned(name)` after each worker
thread spawns, with the thread's name, and `MatrixRefreshLaunched` after the matrix refresh thread spawns, only for
a host whose config has `launches_matrix_refresh`.
`install_serve_launch_probe(probe)` installs one process-wide probe, and a later
install replaces an earlier one. `run_mounted_with` reads it when an HTTP serve
builds its hosts and sets it on the default host and every mount host before any
starts, so the probe sees every step of those hosts. A stdio serve builds no host and
reports nothing. An install reaches only serves that build their hosts after it.

**At-rest posture on the SQLite open.** `EstateRegistry::open_mount` refuses a
SQLite estate whose requested at-rest posture (the `EstateManifestEncryption::for_config`
of the `encryption_config` the `RuntimeEstate::Sqlite` arm carries) contradicts the estate file, before any
write, except in the encryption-pending state, which § 2.8 admits. The manifest
recheck after the open (§ 2.8) can refuse a mismatch that appears in the
meantime, before `estate.json` is written. The refusal is the `Err` String.
Interface § 2.8 states the two refusal texts and the admitted cases, the
encryption-pending state among them; this paragraph states neither the texts
nor the case list.

**Duty state and the host status.** A host's duty state is `notStarted` before the
first start, `starting` from the top of a start until the start succeeds,
`running` after a successful start, and `stopped` after `stop` and after a failed
start (a failed start runs the stop). `unhosted` is never a host's own state: the
admin listing reports it for an estate that no host of this serve owns. Both ports
keep the state in a cell shared with the host, so a status is readable from any
thread without awaiting or borrowing the host, and a Rust status stays readable
after the host moves to the startup thread. An `EstateHostStatus` carries the
estate handle, name and backend label, so the listing can name an estate that is no longer open. The Rust status
also holds the coordinator, which the listing reads for an open estate's backend
and mount state.

The Rust dispatcher takes the roster through `Dispatcher::with_estate_hosts`
(`rust/src/dispatcher/dispatcher_builders.rs`). `ServerConfig` (`rust/src/server/server_config.rs`) carries the roster
in the field `estate_hosts` that `dispatcher_from_config` (`rust/src/server/dispatcher_from_config.rs`) passes to it. `runtime.rs` fills that field
from the resident hosts before the HTTP serve starts, so the roster is in place
before the hosts move to the startup thread. `ServerConfig` also carries
`community_handler: Option<Arc<dyn CommunityToolHandler>>` (§ 14.1), `None`
from `for_estate` and `default_inmemory`, which `dispatcher_from_config` passes
to `Dispatcher::with_community_handler`.

The Rust dispatcher also exposes
`Dispatcher::with_reference_expansion_limits(self, limits: ReferenceExpansionLimits) -> Self`.
`Dispatcher::new` builds the limits once from
`moot_product_identity::settings::load(&EstateCatalog::configuration_directory())`;
the builder overrides that settings-derived value for a host that supplies its own.
Selected distilled recall passes these resolved bounds and the existing epoch-millisecond
dispatch instant to CognitionKit's `run_distilled_recall_with_compression`; the direct
typed helper forwards the same arguments to `run_distilled_recall`.

**Stop report fields.** Both ports return the same four fields. `closed` is
true only when this stop closed the estate. A `caller` host attempts no close,
and an estate that was already not open is not closed by this stop: in both
cases `closed` is `false` and `closeError` is nil. Swift matches
`GeniusLocusKitError.estateNotOpen`; Rust matches
`GeniusLocusKitError::EstateNotOpen`.

| Field | Meaning |
|---|---|
| `workersJoined` / `workers_joined` | Worker loops joined. The governor and the matrix launch thread are not counted. |
| `liveWorkersAtClose` / `live_workers_at_close` | Worker loops still live when the close step ran. Zero after a clean join. |
| `closed` / `closed` | `true` only when this stop closed the estate and the close succeeded. |
| `closeError` / `close_error` | The close failure text when a close was tried and failed; nil or `None` otherwise. |

**Stop signal mapping.** The stop signal is the one piece with a twin across
the ports.

| Swift (internal) | Rust (`neuron_kit`) | Shared behaviour |
|---|---|---|
| `EstateHostStopSignal` (`Sources/AriaResident/EstateHostStopSignal.swift`): `stop()`, `isStopped`, `sleep(for:)` | `neuron_kit::autonomic_governor::GovernorStop`: `stop()`, `is_stopped()`, `wait_timeout(duration)` | One latched flag, shared by the governor and every worker. Stop wakes the sleepers and never interrupts a claim. The Swift type is modelled on NeuronKit's `GovernorStopRegistry`. |

**No open migrates (ADR 0203).** No open on this surface (serve, mount,
`new_sqlite`, `register_sqlite`, the PostgreSQL opens and the maintenance opens
below) converts an existing estate: none runs a migration chain, a capsule, a
store ladder or geometry normalization over it. An estate that is not at the
current format is refused, an older one with the text `estate format <found>
requires migration to <current>; run mootx01 upgrade with the estate stopped`.
A new estate takes the current layout (`create_current_layout`). Conversion is
GeniusLocusKit's upgrade routine, run by `mootx01 upgrade`.

**Maintenance open and the migration report (Rust).**
`new_sqlite_for_maintenance_with_report_at` opens an estate by path at the caller's
`now_millis` instant (epoch milliseconds) and returns `(registry, MigrationChainReport)`.
Semantic-recall wiring uses that instant; so does the store's open: a new estate's
manifest `created_at` and `last_modified` take it, and an existing estate's stamp is
not rewritten. The open reads no clock of its own. GeniusLocusKit's deferred
room-rollup recovery runs at that instant too: a non-frozen open of an estate whose
`merkle_rollup_pending` meta is `1` recomputes the room roots at it. This is the
maintenance open.
`new_sqlite_for_maintenance_with(path, owner, opening, now_millis) -> Result<(EstateRegistry, MigrationChainReport), String>`
is the maintenance open with the caller's opening (its encoder compute units and
install-key backup, used as given). `new_sqlite_for_maintenance_with_report_at(path, owner, now_millis)`
is this open with `EstateOpening::MAINTENANCE`.
Other SQLite and PostgreSQL open entries read the clock once at entry for the store's
open instant (a new estate's manifest `created_at` and `last_modified`; an existing
estate's stamp is not rewritten) and recall wiring. Charter seeding, when requested, reads its own clock.
The report is always the empty default, since the open converts nothing; its
`grant_unreadable_ids` list is empty. The Swift upgrade does not use an AriaMcpKit
maintenance open: `GLKMigrationCatalog.prepare(...)` returns a
`GLKMigrationPreparation` whose `grantUnreadableIDs` carries the ids of grants a
conversion left unconverted.

**Additional in-memory estates (Rust).** `register_inmemory_with(owner, opening)` opens
one more in-memory estate in the registry's coordinator under `opening`, enters it in the
registry's estate map (`extras`) and returns the UUID that keys it there. The default
estate is unchanged. Registration does not lift the default-estate gate: a tool call whose
`estate_id` names the added estate is refused like any foreign `estate_id`, "The requested
estate is not available to this caller.", retryable false, with the code `invalid_argument`
(`lens_unavailable` on a lens; Spec § 7.3). The selected surface reaches it in two roles,
both by its handle UUID (the coordinator's id for it, which `handle_uuid_for` returns for
the registry key), never by the registry key: `moot_lens_overlap` and `moot_lens_divergence`
accept it as `comparison_estate_id`, and `moot_federated_recall` reads it as the source for
the default estate, under an active grant it has issued to the default estate, when it is
the registry's only additional estate (with two or more, the call is refused
`orchestration_unavailable`). `GET /api/admin/estates` (§ 13.1) lists it. `opening.federate`
gives the estate an in-memory signing identity, so it can issue that grant;
`opening.seed_charters` seeds the seven default wings and their charter hints, and a
seeding failure is logged on stderr and does not fail the call. The semantic recall lanes
(BM25 and vector) are wired for every opening. The encoder compute units are the
registry's, set when it was constructed: `opening.encoder_compute_units` is not applied to
an additional estate. `register_inmemory(owner)` is the same call with
`EstateOpening::TRANSIENT`: no identity, no charters. Neither returns an error; a failed
open or wiring panics, as the in-memory constructors do. Their callers are the crate's
tests and the integration tests in `rust/tests/`. Rust only: Swift has no `EstateRegistry`;
a Swift host opens the additional estate through GeniusLocusKit and adds its handle with
`ToolDispatcher.registering(_:)` (§ 14.1). No wire or catalog surface is added.

**Install-key backup of an opening (Rust).** `EstateOpening.install_key_backup: Option<InstallKeyBackup>`
is the install-key backup a keyed SQLite open loads the key through. `None` uses the
platform default. `REGISTERED`, `TRANSIENT`, `MAINTENANCE` and `for_record` hold `None`;
tests and harnesses pass `Some(InstallKeyBackup::Directory(<scratch>))`. In-memory and
PostgreSQL opens ignore it. `EstateOpening` is `Clone`, not `Copy`.

**Residency hint of an opening (Rust).** `EstateOpening.residency_hint: persistence_kit::ResidencyHint`
is the residency the estate's store opens with. `REGISTERED`, `TRANSIENT` and `MAINTENANCE`
hold `ResidencyHint::RamResident`, and `for_record` keeps the named opening's hint. A SQLite
open passes it into `EstateConfiguration.residency_hint`. A PostgreSQL open ignores it, as it
ignores the install-key backup, and the in-memory open, which builds no
`EstateConfiguration`, ignores it too. Swift has no `EstateOpening`.

**ONNX Runtime path (Rust).** `aria_mcp::runtime::configure_onnx_runtime_from_settings(config_dir: Option<&Path>)`
(`rust/src/runtime/configure_onnx_runtime_from_settings.rs`, beside `configure_mootai_child_from_settings.rs`) reads `config.json`
in `config_dir`, or in the product configuration directory when `config_dir` is `None`.
It resolves `recall_compression.ort_library` through the same resolver the recall
compression builder uses: the selected profile's value when a profile is selected, else
the block's value. When no profile is selected (mootdd and the low-memory auto choice)
or the selected profile is unusable, the block's value applies. It calls OnnxRuntimeLib's
`configure_library_path` with that value whether or not recall compression is enabled.
It loads nothing.

With no `ort_library`, a non-string value, or absent or unreadable settings, it
configures nothing and fails nothing, and `ORT_DYLIB_PATH` stays the last source the
library consults. A repeated call replaces the configured path and loads nothing. Once
a runtime is loaded, a call changes nothing.

Callers, by process:

- The serve, `aria_mcp::runtime::run_mounted` (stdio and HTTP alike), calls it with the
  default estate's settings directory before it opens the default estate: when an ONNX
  span encoder is provisioned, the open builds it, which loads the library. Mounts open
  after this call. The stdio serve starts no estate host, so this is its only call.
- Each estate host the HTTP serve starts then calls it again at launch (`launch`),
  after its estate opened and before the learned scorers are activated, with that
  estate's settings directory. The recorded path is process-wide, so a host whose
  settings name another library changes it for every served estate, while no runtime
  is loaded.
- The one-shot dream runner, `aria_mcp::dream_runner::run_one_dreaming_cycle_with_after_open`
  runs in
  its own process (`mootx01 dream`), where no serve or estate host runs. It calls it
  before it opens its estate.

Recall compression still accepts `ORT_DYLIB_PATH` as its own fallback. No wire or
catalog surface is added.

Swift has no twin. OnnxRuntimeLib is Rust-only (its manifest states that the Swift build
runs Core AI), so the Swift port has no ONNX Runtime path to configure. The `aria-mcp`
crate takes a direct, non-optional dependency on `onnx-runtime-lib`. No runtime is linked
by it: that library loads ONNX Runtime dynamically (`ort` with `load-dynamic`).

**Dream run errors (Rust).** `aria_mcp::dream_runner::run_one_dreaming_cycle_with_after_open(estate_path: &str, owner: &str, opening: EstateOpening, encryption_config: EstateEncryptionConfig, now_epoch_secs: f64, session_id: &str, after_open: impl FnOnce() -> Result<(), String>) -> Result<DreamRunResult, DreamRunError>` runs the one-shot dream cycle. `encryption_config` is the at-rest configuration the store opens with: the one the caller resolves (GeniusLocusKit `EstateOpenPosture::resolve`), or `EstateEncryptionConfig::plaintext()` when it resolves none. After the estate-file exists test and before the open, the run applies the at-rest posture check of § 2.8; a refusal is `EstateOpen` with the same text. An `off()` config loads no key and refuses a file that is not plaintext with `EstateOpen`; a full-database config opens the file with its own key, ahead of `db.key`, and a wrong key is refused with `EstateOpen`. `after_open` is the caller's one step after the estate opens and before the REM cycles. It takes no arguments (a closure captures what it needs), runs once while the open registry is held and the coordinator lock is free, and does not run when the estate file is absent (`nothing_ran`) or the open fails (`EstateOpen`). An error it returns ends the run with `AfterOpen`, and no REM step runs. `DreamRunError` has eight variants:

- `EstateOpen(String)`: the estate does not open.
- `AfterOpen(String)`: the caller's after-open step fails; carries its error text. Display: `dream: after-open step failed: <text>`. No REM step runs.
- `EstateNotOpen { estate_uuid, step }`: the estate is closed, never opened or mid-close when the call named by `step` reaches it: the run's dreaming policy read (`step` "policy restore"), a REM reader (`step` "dreaming cycle"), a duty pass label, "lattice score", "fact extraction cycle" or "fact-extraction preference read" (GeniusLocusKit's `EstateNotOpen`). Display: `dream: <step> failed: estate not open: <uuid>`.
- `CoordinatorLockPoisoned(String)`: the estate coordinator's lock is poisoned.
- `FactExtractionPreferenceRead(String)`: the fact-extraction preference read fails other than by a closed estate.
- `DutyRefused(DreamDutyRefusal)`: GeniusLocusKit's HLC refuses a duty stamp (`GeniusLocusKitError::CounterExhausted`).
- `LatticeScorerActivation(String)`: the lattice scorer fails to activate while the estate is open.
- `LatticeDuty(GeniusLocusKitError)`: the lattice-score enqueue or drain fails with an
  error other than a refusal.

`DreamDutyRefusal` is public: `kind: DutyKind` and `error: GeniusLocusKitError`; its
Display is `<wire name> duty refused: <error>`. The run order is the after-open step (step label `after open`), then the REM cycles, then the
model batches (the fact-extraction preference read, duty limits, the fact-extraction batch,
recall compression, the lattice score), then the duty pass (subject backfill, chest re-bin,
anomaly sweep, wing lexicon, room topics, span encode). The REM cycles run in the shared
table's order: ALPHA when the dreaming queue has pending jobs, THETA on its 24 h cadence,
BETA on its 7 day cadence (no reader; skipped when the run's policy read failed, below), OMEGA on its 14 day cadence. A REM reader (ALPHA,
THETA or OMEGA) that finds the estate not open ends the run with `EstateNotOpen`, step
"dreaming cycle": no later cycle or step runs. Any other REM reader error prints a warning
line and skips that cycle only; the later cycles and the batches still run and the run ends
Ok.
The run's one dreaming policy read comes before the cycles. A closed estate there ends the run with `EstateNotOpen`, step "policy restore", and no cycle runs. Any other read error prints `mootx01 dream warning: policy restore failed: <cause> — using spec defaults`, the cycles run on spec defaults, and a due REM-BETA prints `mootx01 dream warning: REM-BETA policy restore failed: <cause> — REM-BETA skipped` and does not run.
A refusal passes up from the fact-extraction batch, the lattice-score batch and the
six-kind duty pass, and the run stops at it. A closed estate at a batch or the duty pass
ends the run the same way, with that step. A failed fact-extraction preference read, a
failed lattice scorer activation and a lattice-score error other than a refusal also end
the run, as Swift's `payModelBatches` does. A fact-extraction error other than a refusal or
a closed estate and every other duty-pass error are logged, and the pass goes on. The fact
batch comes from a `TypedFactExtractionCycle`, which
returns `aria_mcp::runtime::FactExtractionCycleError` (`CounterExhausted` for a refused
stamp, `EstateNotOpen { estate_uuid, step }` for a closed estate, where `step` is
"fact extraction cycle" for every call of the cycle, its own per-call preference read included
(the dream's separate pre-batch preference read is not a cycle call: it gives
"fact-extraction preference read" as `DreamRunError::EstateNotOpen`), and its Display stays
GeniusLocusKit's `EstateNotOpen` Debug text, `Failed(text)` for every other failure).
`build_fact_extraction_cycle`, `build_fact_extraction_settle_cycle` and
`build_observed_fact_extraction_settle_cycle` each return `Option<TypedFactExtractionCycle>`.
`build_fact_extraction_cycle(coord, handle, config_dir, secret: Option<&str>)` takes the
estate's PostgreSQL connection string last, and its coordinator and preference error lines
pass through PersistenceKit's redactor with it; `None` is passed for an estate with no
connection string. The test-seams `estate_host::rebuild_fact_cycle(coord, handle, config_dir,
slot, secret)` takes it last the same way.
`aria_mcp::dream_runner::pay_dream_duties(coord: &Mutex<EstateCoordinator>, gate: &ForegroundGate, handle: &EstateHandle, kinds: &[DutyKind], now_ms: i64)`
(feature `test-seams`) returns `Result<(), DreamRunError>`: `DutyRefused` or
`EstateNotOpen` ends the pass at once. It enqueues each kind under the
coordinator lock and drains it through `drain_duty_split`, so the lock is not
held while a batch runs.
`aria_mcp::drain_duty_split(coord: &Mutex<EstateCoordinator>, gate: &ForegroundGate, handle: &EstateHandle, kind: DutyKind, now_ms: i64) -> Option<Result<DutyDrainReport, GeniusLocusKitError>>`
drains one batch of `kind`: it claims under the coordinator lock, runs the
claimed work with the lock released, handing it `gate`, and commits under the
lock; a claim that finds nothing to run returns its settled report. It returns
`None` when the coordinator lock is poisoned.
Both ports' `mootx01 dream` run the four REM cycles, ALPHA, THETA, BETA and OMEGA: Rust in
`run_rem_cycles`, Swift in the mootx01 command (`DreamCommand+RemCycles.swift`).
`aria_mcp::activate_and_build_extraction_cycle`, which the crate's tests call with a stub
extractor, returns `Option<TypedFactExtractionCycle>`; it is re-exported from the crate
root for integration tests and is not gated by the `test-seams` feature.
An estate host's anomaly-sweep worker reports a refused carry-forward stamp on its
"AriaResident duty anomaly-sweep failed" line, as the Swift duty worker logs the refusal
`drainDuty` throws. A closed estate ends the resident workers (duty drain, anomaly sweep,
fact worker) with no log line, in both ports.

### 14.3 Supporting types

```swift
public enum DiscriminationLevel: Sendable, Equatable {
    case single, high, medium, low, notFound
}

public enum RecallDiscrimination {
    public static func classify(_ scores: [Double]) -> DiscriminationLevel
    /// True when no span rerank stage is registered on the estate
    /// (`GeniusLocusKit.isSpanRerankRegistered(for:)`): the cap's condition
    /// (3.3.0; the span stage is the one dense provider).
    /// Rust: `recall_discrimination::dense_lane_dark(span_rerank_registered)`.
    public static func denseLaneDark(spanRerankRegistered: Bool) -> Bool
    public static func resultLine(
        for level: DiscriminationLevel,
        denseLaneDark: Bool = false
    ) -> String
}

public protocol MonitoringControl: Sendable {
    func read() async -> Bool?
    func set(_ enabled: Bool) async
}

public enum SensitivityTier: String, Sendable, Equatable, CaseIterable {
    case restricted
    case secret
}

public enum ClassificationScheme: String, Sendable, CaseIterable {
    case udc
    case mdcc
}

public enum Logging {
    public static let osLog: Logger
    public static let stderr: StderrLogger
}

/// Server-side string constants shared between the `AriaMCP` producer and
/// `AriaMCPWire`-only consumer targets (e.g. `MootCommunityGateway`).
/// Declaring them in `AriaMCPWire` lets a consumer that links only
/// `AriaMCPWire` reference the same value the composer emits without risk
/// of silent divergence through a duplicated literal.
///
/// `ResultComposer.noSubjectMarker` (in `AriaMCP`) forwards to this constant;
/// the compiler enforces parity between the producer and all consumers.
public enum ARIAServerConstants {
    /// The subject value the server places on an opaque (gated or unhydrated)
    /// search row. Consumers must filter rows whose subject equals this marker
    /// before showing them in any UI surface.
    ///
    /// Value: `"(no subject)"`
    public static let noSubjectMarker: String
}

/// The selected recall authority. `now` is required: it is the request
/// instant, read once by the constructing surface (the dispatch bench clock on
/// the dispatch path, or the first-party executor's call clock on the Swift
/// first-party provider path). The authority reads no clock of its own; it
/// passes `now` to `ShapedRecall`, `ShapedRecall.runAssisted`, `WalkRecall` and
/// `DistilledRecall.Input`. `referenceExpansionLimits` is also required: the
/// constructing surface supplies its resolved settings-built or injected bounds,
/// which distilled recall passes unchanged to `DistilledRecall.Input`.
public struct AriaV2GeniusLocusRecallLensAuthority: AriaV2RecallLensAuthority {
    public let kit: GeniusLocusKit
    public let handle: EstateHandle
    public let authorizationFilter: LocusKit.Filter?
    public let now: Date
    public let referenceExpansionLimits: ReferenceExpansionLimits
    /// Creates the authority with the constructing surface's request instant and
    /// resolved reference-expansion bounds (settings-built or injected).
    /// Both values are required and passed to `DistilledRecall.Input` for distilled recall.
    public init(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        authorizationFilter: LocusKit.Filter? = nil,
        now: Date,
        referenceExpansionLimits: ReferenceExpansionLimits
    )
}

extension EstatePosture {
    /// The host's refusal of `--frozen` with `--http` (§2.8 refusal table):
    /// `host` followed by ` fatal: --frozen / MOOTX01_FROZEN=1 cannot be combined
    /// with --http / MOOTX01_HTTP_PORT — …`, the same bytes in both ports.
    /// Rust: `EstatePosture::frozen_http_refusal_line(host)`.
    public static func frozenHTTPRefusalLine(host: String) -> String
}
```

Rust:

```rust
// aria_mcp::v2::dream
/// Mints one dream session id: a fresh random UUID in the lowercase
/// hyphenated 8-4-4-4-12 form. The access surface mints it once per
/// admitted `moot_dream` call, so the start and end markers of one
/// cycle share an id and every call gets a new one.
pub fn mint_session_id() -> String;

// aria_mcp::v2::orchestration
/// The lower-kit seam of the orchestration operations. `now_millis` on every
/// method is the dispatch instant in Unix epoch milliseconds, supplied by the
/// access surface; no implementor reads the wall clock.
pub trait V2OrchestrationProvider: Send + Sync {
    fn synthesize(&self, request: V2SynthesizeRequest, selected_estate_id: Uuid, now_millis: i64) -> Result<V2SynthesisData, V2OrchestrationFailure>;
    fn run_migration(&self, request: V2RunMigrationRequest, selected_estate_id: Uuid, now_millis: i64) -> Result<V2MigrationData, V2OrchestrationFailure>;
    fn confirm_migration(&self, request: V2ConfirmMigrationRequest, selected_estate_id: Uuid, now_millis: i64) -> Result<V2MigrationConfirmationData, V2OrchestrationFailure>;
    fn federated_search(&self, request: V2FederatedSearchRequest, selected_estate_id: Uuid, now_millis: i64) -> Result<V2FederatedSearchData, V2OrchestrationFailure>;
}

// aria_mcp::vault_tools
/// Milliseconds on a monotonic clock. The ledger reads it when a job starts
/// and at each poll; elapsed time is the difference.
pub type VaultJobClock = Arc<dyn Fn() -> u64 + Send + Sync>;

/// Typed terminal snapshot of a completed vault job.
pub struct VaultJobSnapshot {
    pub job_id: uuid::Uuid,
    pub kind: VaultJobKind,
    pub vault_path: String,
    pub result: VaultJobResult,
    /// Milliseconds from the job's start to this snapshot, on the ledger's
    /// clock; 0 when the clock reads below the start.
    pub elapsed_millis: u64,
}

/// Bounded in-process ledger of completed vault jobs: 100 entries, oldest
/// evicted first. Each entry keeps its job's start time on the ledger's clock.
pub struct VaultJobLedger { /* private fields */ }

impl VaultJobLedger {
    /// An empty ledger on a monotonic clock whose epoch is this call.
    pub fn new() -> Self;
    /// An empty ledger that reads `clock` for job start and poll times.
    pub fn with_clock(clock: VaultJobClock) -> Self;
    /// Reads the clock once: the start time to pass to `record_started`.
    pub fn start(&self) -> u64;
    /// Records a completed job that started at `started_millis` on the
    /// ledger's clock; evicts the oldest entry when the ledger holds 100.
    pub fn record_started(&self, record: VaultJobRecord, started_millis: u64);
    /// Records a completed job whose start is the moment of recording.
    pub fn record(&self, record: VaultJobRecord);
    /// The job's record, or `None` when no such id is recorded.
    pub fn get(&self, job_id: &str) -> Option<VaultJobRecord>;
    /// The job as typed data, with the time from its start to this call.
    pub fn snapshot(&self, job_id: uuid::Uuid) -> Option<VaultJobSnapshot>;
}
```

`moot_synthesize`, `moot_migration_run`, `moot_migration_confirm` and
`moot_federated_recall` therefore read the dispatch instant, not the wall clock,
in Rust as in Swift.

The `vault_tools` names are Rust-only public names. Swift's `VaultJobRegistry`
and `VaultJobSnapshot` (`Sources/AriaMCP/VaultJobRegistry.swift`) are internal
and have no clock seam: the job keeps `startedAt` (:146), and
`snapshot(for:now:)` measures `elapsedSeconds` (a `TimeInterval`, :220) at each
poll. The behaviour matches: both ports measure from the job's start at each
poll, and the result reaches the wire as `moot_vault_job`'s `elapsed_ms`
(Swift `Sources/AriaMCP/AriaV2VaultLifecycleAuthority.swift:90`, Rust
`rust/src/surface/vault_lifecycle_data.rs:226`).

`aria_mcp::interface_tools::queue_unqueued_encode_owed(coord_arc, handle,
now, drain_wait_budget: Option<Duration>) -> Result<usize, ReindexSweepError>` is a
Rust-only public name. It queues the drawers that have neither index state
nor an encode job, then, on a small delta, runs the sweep's drain wait.
`drain_wait_budget` bounds that wait: `None` retries each wait that ends in
a drain timeout until the queue drains or the estate closes; `Some` returns
the last drain timeout once the budget is spent. `mootx01 drain` calls it
inline and passes a budget; the tool paths (`moot_reindex`, the JSON import
tail) run the same sweep detached, outside this function, and pass `None`.
`ReindexSweepError` has two variants: `EstateNotOpen { estate_uuid }` and `Failed(String)`.
A not-open estate (closed, never opened or mid-close) met by the drawer sweep, the Merkle rollup
or the fact pass is `ReindexSweepError::EstateNotOpen`; every other failure is `Failed` with its text.

`aria_mcp::estate_host::enqueue_signal_duty(coord, handle, kind) -> Result<i64, String>` queues
`kind` for its duty worker and answers 0; it answers 0 for a closed estate too. Swift's
`AriaResident.enqueueSignalDuty` does the same.

### 14.4 In-process first-party entry

Swift only. The stable first-party provider (FIRST_PARTY_PROVIDER_INTERFACE.md)
has, besides the authenticated `POST /mcp/first-party` endpoint, a transport-free
caller for the process that owns the estate.

Hosts constructing the shared executor may use
`FirstPartyProviderExecutor.init(referenceExpansionLimits: ReferenceExpansionLimits? = nil, posture: EstatePosture? = nil)`.
The optional override is retained for the provider's lifetime; nil loads the user's
settings once through the same loader as `ToolDispatcher` (§ 14.1). `posture` is the
serve's posture; nil takes the environment's (`MOOTX01_FROZEN`).
`FirstPartyProviderExecutor()` remains a valid construction. Its selected recall
authority receives the same resolved bounds and the call's existing request instant,
and passes both to `DistilledRecall.Input` (§ 14.3).

```swift
public actor FirstPartyInProcessProvider {
    public static var discovery: FirstPartyProviderDiscovery
    public static var compatibility: JSONValue
    public init(estateSession: FirstPartyProviderEstateSession) async
    public func callTool(
        name: String,
        arguments: JSONValue,
        compatibility: JSONValue?
    ) async throws -> JSONValue
}
```

- `discovery` is the provider's discovery record. `compatibility` is the three-key
  tuple (`contract_version`, `aria_supported_version`, `capability_digest`) a caller
  passes back to `callTool`; it is not the five-key discovery record.
- `init(estateSession:)` takes the open estate the caller owns and mints the owner
  call context once for the instance. `FirstPartyProviderCallContext` has no public
  initializer, so a caller cannot build an owner context or widen one; no argument
  chooses the recall policy. `FirstPartyProviderCallContext` has no public
  minter either: a manager lane's session comes only through `managerLane(_:foregroundGate:)`
  with a `FirstPartyManagerLaneCapability` (§ 13.4).
- `callTool` runs the authenticated `tools/call` provider admission. A name outside
  the provider catalog throws `methodNotFound`. A `compatibility` that is nil or
  matches none of the admitted tuples throws `invalidParams` with the message
  `stable FirstPartyProvider calls require a matching first_party_provider
  compatibility record`. Each older admitted tuple (`1.0.0`, `1.1.0` and `1.2.0`)
  is held to its own argument grammar. The recall policy starts at `.noGrant` and is narrowed
  by `FirstPartyNoGrantRecallPolicyAuthority`, so the sensitivity unlock grant does
  not lift it. The refusals and their data shape are in
  FIRST_PARTY_PROVIDER_INTERFACE.md § 2, "In-process owner entry (Swift)".
- The entry is not an MCP tool. `tools/list`, the selected catalog and the
  capability digest are unchanged, and the provider's contract version is 1.3.0.
- The Rust port hosts no first-party server and has no counterpart (Spec § 13.2).
  The Rust provider is served only on the authenticated entry (§ 14.1).
- The lane method `mootx01/host/hosted-estates` (§ 13.3) is not a `callTool` name
  and this actor does not answer it. The authenticated lane answers it, so this
  entry's surface and refusals are unchanged. The method is Swift only (§ 17).

### 14.5 Building the first-party authenticator (Swift only)

The `firstPartyAuth: FirstPartyAuthServer?` parameter of `HTTPServer.init`
(§ 14.1) takes any `FirstPartyAuthServer`. Code outside `AriaMCP` builds one
only through the two entries below:

```swift
// AriaMCP
public struct DataProtectionKeychainRootProvider {
    public init(accessGroup: String, credentialGeneration: UInt64 = 1)
    public var query: [String: Any] { get }
    public let credentialGeneration: UInt64
    public func installationRoot() async throws -> [UInt8]
}
extension FirstPartyAuthServer {
    public init(keychainRoot: DataProtectionKeychainRootProvider, descriptor: FirstPartyDescriptor,
                serverName: String, now: @escaping @Sendable () -> UInt64,
                randomBytes: @escaping @Sendable (Int) -> [UInt8])
    #if DEBUG
    @_spi(FirstPartyTestRoot)
    public init(testRoot: [UInt8], credentialGeneration: UInt64 = 1, descriptor: FirstPartyDescriptor,
                serverName: String, now: @escaping @Sendable () -> UInt64,
                randomBytes: @escaping @Sendable (Int) -> [UInt8])
    #endif
}
```

- `init(keychainRoot:…)` is the daemon's entry. Its root always comes from the
  provider's read of the data-protection Keychain under the calling process's
  access-group entitlement.
- `init(testRoot:…)` exists only in DEBUG builds, and only to callers that
  import with `@_spi(FirstPartyTestRoot) import AriaMCP`.
- Both entries delegate to an internal initializer. The
  `DataProtectionKeychainRootProvider` lookup (`ItemLookup` and the `lookup:`
  initializer) is internal; `installationRoot()` stays public.
- What these entries do not stop:
  1. A process holding the Keychain entitlement can read the same root
     directly, or build a server on it through the Keychain entry, which reads
     the access group the caller names; whoever reaches the entry holds the
     real root.
  2. In a DEBUG build, any module can opt into the SPI test entry: `@_spi`
     marks visibility; it is not access control.
  3. Neither entry checks the descriptor: the server trusts the descriptor as
     the caller verified it, so its digest gates the challenge and its fields
     make the reported identity. `republish(descriptor:)` takes its descriptor
     the same way; only a holder of the server can call it.
- `FirstPartyDescriptor.init` (`ServingLib`) stays public. Clients build the
  descriptor from what they decode and check its MAC under the root before they
  use it, and the publisher builds and seals it. Closing the init would break
  those clients, while the authority to serve the lane comes from the root,
  which the entries above hold.
- Rust: no counterpart. The Rust port hosts no first-party server (Spec § 13.2).

## 15. Package and dispatch map

### 15.1 Swift

`packages/kits/AriaMcpKit/` (`Package.swift`) ships three library products:
`AriaMCPWire` (Aria's own wire constants and mootx01's host profile, which a
consumer can link without the server), `AriaMCP` (the server core, which
re-exports `AriaMCPWire`) and `AriaResident` (the resident-daemon composition
above the core). It has no executable target. The JSON-RPC envelopes, the
wire value, the shedding gate and the first-party protocol types are
ServingLib's (`packages/libs/ServingLib`, SERVINGLIB_INTERFACE), and
AriaMcpKit declares ServingLib in both ports. Principal locations:

| Location | Responsibility |
|---|---|
| `Sources/AriaMCPWire/ARIAServerConstants.swift` | result-composer constant shared with wire-only consumers |
| `Sources/AriaMCPWire/ServingProfile+Mootx01.swift` | mootx01's host profile, `ServingProfile.mootx01` (SERVINGLIB_SPEC § 5; Rust `rust/src/mootx01_serving_profile.rs`) |
| `Sources/AriaMCP/ARIA_MCPDispatcher.swift` (+ `ARIA_MCPDispatcher+*.swift`), `Sources/AriaMCP/StdioServer.swift` | dispatcher and stdio server |
| `Sources/AriaMCP/FirstPartyInProcessProvider.swift` | the in-process owner entry to the stable first-party provider (§14.4; Swift only) |
| `Sources/AriaMCP/HTTPServer.swift` | loopback HTTP and auxiliary endpoints |
| `Sources/AriaMCP/ARIA_MCPDispatcher+JSONRPCHandler.swift`, `Sources/AriaMCP/StderrLogger+ServingLogger.swift`, `Sources/AriaMCP/SystemServingClock.swift` | the conformances to ServingLib's `JSONRPCHandler`, `ServingLogger` and `ServingClock` (the real clock the gate's liveness monitor reads) |
| `Sources/AriaMCP/EstateDutyState.swift`, `Sources/AriaMCP/EstateHostStatus.swift` | the estate duty state and the host status the admin estates listing reads (§ 14.2.1; Rust twin `rust/src/estate_host/estate_duty_state.rs` and `rust/src/estate_host/estate_host_status.rs`) |
| `Sources/AriaResident/AriaResident.swift` (+ `AriaResident+*.swift`) | resident composition and the governor hookup (§14.2) |
| `Sources/AriaResident/EstateHost.swift`, `Sources/AriaResident/EstateHostStopSignal.swift` | the per-estate host, its stop signal and worker ledger (§14.2.1) |
| `Sources/AriaResident/MountSkip.swift`, `Sources/AriaResident/MountSkipLogLine.swift` | a skipped mount and its skip line, split for the unified log (§ 2.8, §14.2.1) |
| `Sources/AriaResident/Observer.swift`, `Sources/AriaResident/ServerMetricsTelemetry.swift` (with `reportProcessResourceMetrics.swift` and `reportLatencyMetrics.swift`), `Sources/AriaResident/EstateHNSWGraphMaintenance.swift` | observer, transport telemetry, HNSW maintenance seam |
| `Sources/AriaMCP/ToolProjection.swift` | tool descriptors served by `tools/list` |
| `Catalog/` (`catalog.json`, `operations/`, `fragments/`, `generate.py`, `generated/`) and `Sources/AriaMCP/Generated/AriaCatalog+<Lane>.swift` | the catalog source and its generated lanes (§ 4.4) |
| `Sources/AriaMCP/AriaCatalog.swift`, `AriaCatalog+MCPLane.swift`, `AriaCatalog+FirstPartyLane.swift`, `AriaCatalogLane.swift` (+ `AriaCatalogLane+Descriptor.swift`) | the embedded lanes, parsed into descriptors |
| `Sources/AriaMCP/AriaV2SelectedCatalog.swift`, `Sources/AriaMCP/AriaV2OperationDescriptor.swift`, `Sources/AriaMCP/AriaV2EffectiveRegistry.swift`, `Sources/AriaMCP/AriaV2CapabilityDigest.swift` | the v2 selected catalog (the MCP lane's descriptors), operation descriptor type, capability digest |
| `Sources/AriaMCP/ToolDispatcher.swift` (+ `ToolDispatcher+*.swift`) | estate routing and the v2 dispatch path |
| `Sources/AriaMCP/AriaOperation.swift`, `Sources/AriaMCP/AriaSurfaceRequest.swift`, `Sources/AriaMCP/AriaSurfaceDecoder.swift`, `Sources/AriaMCP/AriaV2ArgumentDecoder.swift` | typed request decode and the shared argument decoder |
| `Sources/AriaMCP/AriaV2CallChain.swift`, `Sources/AriaMCP/AriaV2ChainPositions.swift`, `Sources/AriaMCP/ariaV2PreDecodeRegistrations.swift`, `Sources/AriaMCP/ariaV2ProductionRegistrations.swift` | transform, record and egress hooks |
| `Sources/AriaMCP/RecipeTools.swift` | recipe tools |
| `Sources/AriaMCP/AriaV2RecallLensRequest.swift`, `Sources/AriaMCP/AriaV2RecallLensService.swift`, `Sources/AriaMCP/AriaV2LensLower.swift` | recall verbs and reasoning lenses |
| `Sources/AriaMCP/VaultTools.swift` | vault tools |
| `Sources/AriaMCP/DatasetTools.swift` | dataset tools |
| `Sources/AriaMCP/TeachmeGuides.swift` | static guides (absent: teachme open defect, §3.2, §17) |
| `Sources/AriaMCP/AriaV2Coach.swift`, `Sources/AriaMCP/PeriodicCoach.swift` | deterministic hints and the periodic coaching block |
| `Sources/AriaMCP/MemoryToolAdapter.swift` | optional Anthropic adapter |
| `Tests/AriaMCPTests/`, `Tests/AriaResidentTests/`, `Tests/Integration/`, `Tests/Validation/` | Swift conformance tests (unit, integration and validation groups) |
| `Tests/Conformance/` | cross-port conformance fixtures both ports read |
| `Tests/ServingConformance/` | the serving-conformance-v1 cases ServingLib's conformance harness runs against this server in both ports |

The `aria-mcp` executable entry point is
`apps/aria-mcp-server/Sources/aria-mcp/AriaMCPMain.swift` (Rust:
`apps/aria-mcp-server/rust/src/main.rs`); it links this library.
The shipped macOS runtime is the `mootx01` executable under `apps/mootx01`.
`ProxyCommand.swift` implements the stdio-to-HTTP bridge.

Native source migration: `AriaV2ArgumentDecoder.storageIdentitySpellings`
and `AriaV2ArgumentDecoder.matchingStorageIdentity` are removed. Use
`LocusKit.LocusID.spellings(_:)` for lookup spellings and `LocusID.key(_:)`
for identity comparisons, or `StoragePredicate.idEq` / `idIn` when building
a storage predicate. These are LocusKit's public interfaces, not AriaMcpKit
wrappers. No replacement MCP tool is added.

`AriaV2TrustedUser` (`Sources/AriaMCP/AriaV2TrustedUser.swift`) is public with
an internal initializer, so no code outside AriaMCP can make one.
`AriaV2MemoryOperationContext`'s public initializer carries no trusted user;
only a context carrying one decides as the user (§ Security boundaries for
review, lenses, and memory reads).

### 15.2 Rust

`packages/kits/AriaMcpKit/rust/` is the wire-contract peer: package
`aria-mcp`, library `aria_mcp` (`rust/src/lib.rs`), with no FFI to the Swift
port. Important modules include `dispatcher.rs`, `server.rs`, `surface.rs`,
`dispatch.rs`, `estate_registry.rs`, `tool_list.rs`, `interface_tools.rs`,
`recipe_tools.rs`, `dataset_tools.rs`, `vault_tools.rs`, `memory_adapter.rs`,
`http_server.rs` (its routes, readers and writers; the guards, gate, frames
and MCP framing are serving-lib's), `mootx01_serving_profile.rs` (the mootx01
`ServingProfile` builder, § 2.2), `runtime.rs`, `estate_host.rs` (the per-estate host, §14.2.1),
`community_handler/` (the community-tool hook, §14.1), `first_party_provider/`
(the stable first-party provider on the authenticated entry, §14.1), `governor_topology_adapter.rs`,
and the v2 surface under `rust/src/v2/` (`catalog.rs`, `registry.rs`,
`codec.rs`, `render.rs` and one module per operation family; `catalog.rs`
reads the generated MCP lane through `catalog/mcp_descriptors.rs`, § 4.4). Three of those
modules carry public surface: `v2/dream.rs` exports `mint_session_id()`
(§14.3), which mints the `moot_dream` session id, and the wire pair type
`V2DreamedTunnelPair` (Swift `AriaV2Dream.DreamedTunnelPair`);
`v2/orchestration.rs` exports the `V2OrchestrationProvider` trait (§14.3), whose
methods take the dispatch instant as `now_millis: i64`; and `vault_tools.rs`
exports the vault job ledger (`VaultJobLedger`, its clock type `VaultJobClock`
and `VaultJobSnapshot`, §14.3). `dream_runner/dream_run_result.rs`'s
`DreamRunResult`, the `mootx01 dream` runner's result, carries `cycle_ran`,
`proposals_emitted` (always 0), `candidates_considered`,
`dreamed_tunnel_pairs` and `suppressed_duplicates` (both 0 when ALPHA did not
run), `theta_ran` and `theta_proposals_emitted`; Swift has no twin type, as the
Swift `mootx01 dream` command reads NeuronKit's report directly. The governor is
NeuronKit's `neuron_kit::autonomic_governor` (§14.2), not a module of this
crate. `test-support` compiles `process_model_runtime::native_package_fixtures` (`PEAK`, `write_tiny_package`, `write_receipt`, `judge_package`) and `process_model_runtime::judge_route_test_seams`, which holds `arctic_selector_runtime::{judge_package, judged}` and `fact_finders_runtime::test_package`. `test-seams` turns on `test-support`. The `test-seams` feature (off by default, enabled only by the crate's own dev-dependency) also compiles `http_server::test_seams` (`serve_http`, `spawn_http_server`, `HttpServerHandle`, `HttpGates`, `http_gates_from_env`) and, in the same way, these test-only modules (additive): `child_launch_test_seams` (the recall builder; `ScratchDir` on unix; `fixture_at` with `native-recall-compression`; the lattice builder with `native-classifier`), `process_model_runtime::in_process_manager` (`in_process_manager()`, the dev-only process manager over the in-process factory that the live receipt tests load through; not product API) and, on unix only, `runtime::mootai_install_test_support` (`scenario_root`, `assert_installed_sibling_child`, `write_mootai_fixture`; `write_lattice_config` with `native-classifier`) and `build_serial::test_process` (`HANG_BACKSTOP`, `run_test_child`), and the estate host's launch probe (`EstateHost::set_launch_probe`, `estate_host::launch_step::LaunchStep`, which tests use to observe that launch records the ONNX Runtime library path before it spawns the duty workers, and that a host with `launches_matrix_refresh` reports `MatrixRefreshLaunched` once after its matrix refresh thread spawns), the serve's launch-probe install (`runtime::install_serve_launch_probe`, one process-wide probe that an HTTP serve sets on the default host and every mount host before start, which tests use to see the matrix step of a real serve), the estate host's line sink (`EstateHost::set_line_sink`, which receives each matrix-refresh line, which tests use to read the redacted failure line), the estate host's anomaly-sweep pass (`estate_host::anomaly_sweep_pass`, one pass of the anomaly-sweep worker, which tests use to see the refusal it returns when GeniusLocusKit's `EstateCoordinator::set_dreaming_hlc_for_testing` forces a refused HLC stamp), the estate host's signal 14 spec-build latch (`estate_host::FactExtractionResolveLatch`, which tests use to drive the rebuild gate: one rebuild per entry into the unregistered state, never one per tick), the estate host's fail-closed step (`estate_host::fail_closed_runtime_signals`, which unregisters every preference-managed signal and which tests use to take signal 14 out as an unreadable preference does), the estate host's signal 14 rebuild (`estate_host::rebuild_fact_cycle`, one reconciler rebuild of the fact-extraction cycle, which tests use to see that a rebuild that finds no extractor unregisters the earlier one and empties the fact duty worker's slot), the estate host's signal 14 startup closure (`estate_host::startup_fact_extraction_signal`, which returns the enqueue-only closure that launch registers as signal 14 when the fact-extraction preference is on and a fact cycle was built, otherwise `None`; tests use it to see that the closure queues the fact-extraction duty, answers `Ok(0)` and never runs the cycle), the dream runner's duty payment (`dream_runner::pay_dream_duties`, which enqueues and drains each duty kind, and which tests use to see that a refused HLC stamp, forced with the same coordinator method, stops it and is returned), the dream runner's model batches (`dream_runner::pay_model_batches`, which runs the fact-extraction preference read, the fact-extraction batch, recall compression and the lattice score, and which tests use to see a closed estate met at the preference read, a refused fact-extraction stamp and a failed lattice scorer activation returned as `DreamRunError`), the dream runner's HLC seam (`dream_runner::set_dream_hlc_for_testing`, which parks an `HLCGenerator` that the next `run_one_dreaming_cycle_with_after_open` on the same thread that opens its estate installs as its estate's dreaming HLC right after the estate opens, so tests can see the cycle return the refusal), the dream runner's REM reader fault seam (`dream_runner::set_dream_reader_fault_for_testing(cycle, error)`, which parks one `VerbDispatchError` for one REM cycle on this thread: the next reader build for that cycle fails with it instead of reading the estate, and a build for another cycle leaves it parked), the dream runner's step log (`dream_runner::take_dream_steps_for_testing`, which returns the step labels this thread's dream runs recorded since the last take, in order, and empties the log), the dream runner's REM-ALPHA window (`dream_runner::take_alpha_window_for_testing() -> Option<(String, String)>`, which returns the `(since, now)` recall-trace window that the ALPHA arm of this thread's latest dream run recorded before it opened the ALPHA reader, so a run whose queue gate skips ALPHA records it too, and empties the slot), and the registry's over-store constructor (`EstateRegistry::new_inmemory_over_store`, which opens the default in-memory estate over a caller's `DrawerStore` and the `NewEstateDatabase` token classified on its storage, so the read-under-grant audit row lands in that storage). All are test support for the crate's tests, not product surface; `http_server::run_http_loop` is the product entry.

**test-support** (dev-only, not product API). It turns on `arctic-selector` and
`fact-extraction-kit-providers/test-support`. It publishes the finder selector package writer
(`process_model_runtime::judge_route_test_seams::fact_finders_runtime::test_package`, which returns the package
folder and its template digest) and the judge package writer
(`process_model_runtime::native_package_fixtures::judge_package`). It turns on no other aria-mcp seam and not
GeniusLocusKit's test-seams. Use it from another crate's `[dev-dependencies]`.

`process_model_runtime::product_backend` refuses a judge whose descriptor fails
ModelRuntimeKit's `validate_identity` as `unsupportedPackage`, before the judge
registry is asked. Otherwise it loads, in this process and after the
judge, each package `backend_registrations()` matches: under `native-classifier`
the lattice classifier through LatticeLib's registration (the FGZ form,
`fdc-lattice-gliclass-onnx`, the one the product builds, from
`fact_extraction.classifier_onnx_asset`; a Candle lattice package,
`fdc-lattice-gliclass-candle`, matches no registration and is
`unsupportedPackage`), and under `native-recall-compression` LLMLingua-2
(`llmlingua2-mbert-onnx`, `llmlingua2-xlmr-onnx`) through ModelRuntimeKit's
`llmlingua_host_registration` with CorpusKit's engine check; a package two
registrations match is `unsupportedPackage`; `child_hosts` says which packages
the mootai child hosts (FactExtractionKit's hosted set and the ONNX lattice
classifier); `backend_registrations` returns LatticeLib's
`onnx_lattice_classifier_registration` under `native-classifier` and
`llmlingua_host_registration(Some(engine check))` under
`native-recall-compression`;
`arctic_selector_runtime::selected_library_digest` returns the standalone
selector package's template-library digest in a selected-Tiny adapter
version.
The lattice package's derived id changes once, so the latticeScore duty scores each drawer
again. The mootai child is ModelRuntimeKit's `MootAIChild`.

Under `arctic-selector`, `process_model_runtime::member_descriptors(package: &FactFinderPackage) -> Result<Vec<(String, ModelPackageDescriptor)>, RuntimeFailure>` returns, for
each member of the finder package in order, the member's name and the model package descriptor built from its
installed files (the Gliclass or Arctic member file set), the same descriptors the package's validation and selected
extractor use; a Gliclass member without its runtime seed is `unsupportedPackage`, and the first member whose files or
descriptor fail returns that `RuntimeFailure`. This item and `judge_descriptor` (below) are public so that `mootai
compile` builds its descriptors through them (ADR 0094).

Under `arctic-selector`, `process_model_runtime::judge_descriptor(directory: &Path, selector: Option<&Path>) ->
Result<(ModelPackageDescriptor, String), String>` loads the judge package installed at `directory` against the template
library of the finder package at `selector`, and returns the judge's model package descriptor and the library's
template digest. With no selector it refuses with "a judge package needs the finder package installed first"; a refused
library returns "the finder package's template library is refused: <reason>"; a judge package that does not load (for
example, its template_sha256 differs from the library digest) returns that load reason without the error kind; a
descriptor that cannot be built returns "the judge package is refused (<runtime failure name>)". It does no budget
check: `validate_installed_package` applies `require_fits_budget` to the returned descriptor for a `judge` package.

Native mutation integrations in `aria_mcp::v2::memory_mutations` preserve the
admitted drawer's stored id text. `V2MemoryMutationAuthority::resolve_memory`
and `resolve_memory_identity` return `Result<String, V2MemoryMutationError>`;
the arguments remain `(&self, &V2MemoryMutationAdmission, Uuid)`. The
`V2MemoryMutationLower` signatures are:

```rust
fn mutate(&self, admission: &V2MemoryMutationAdmission, stored_id: &str, mutation: &V2UpdateMutation, note: Option<&str>) -> Result<(), V2LowerFailure>;
fn withdraw(&self, admission: &V2MemoryMutationAdmission, stored_id: &str, reason: Option<&str>) -> Result<(), V2LowerFailure>;
fn erase(&self, admission: &V2MemoryMutationAdmission, stored_id: &str, confirmation: bool, reason: Option<&str>) -> Result<V2EraseLowerOutcome, V2LowerFailure>;
fn move_memory(&self, admission: &V2MemoryMutationAdmission, stored_id: &str, wing: &str, room: &str) -> Result<(), V2LowerFailure>;
fn link(&self, admission: &V2MemoryMutationAdmission, request: &V2LinkMemoriesRequest, source_stored_id: &str, target_stored_id: &str) -> Result<Uuid, V2LowerFailure>;
fn review(&self, admission: &V2MemoryMutationAdmission, tunnel_id: Uuid, decision: V2TunnelDecision, note: Option<&str>, reviewer: &V2CallerBinding) -> Result<V2TunnelReviewReceipt, V2LowerFailure>;
```

`V2MemoryMutationAdmission.caller_binding` is a
`aria_mcp::v2::caller_binding::V2CallerBinding`, `User(TrustedUser)` or
`Named(String)`: `is_user()` is true only for `User`, and `audit_name()` is
the name the caller's audit records carry (`USER_REVIEWER`, `"user"`, for the
user; the name for `Named`). `Named("user")` is not the user.
`aria_mcp::v2::trusted_user::TrustedUser` has one private field and is
`Debug`, `Clone`, `PartialEq` and `Eq`; it is made only by the crate's
`pub(crate) issue()`, and by `for_testing()`, compiled only with the
`test-seams` feature.

The stored strings are the authority's resolved ids, not UUIDs re-formatted by
the lower. Rust callers use `locus_kit::id_binding` for spellings and comparison
keys; there is no AriaMcpKit spelling-list helper. These source changes do not
alter tool names, input/output schemas or the capability digest.

### 15.3 Dispatch order

Both ports, on the public lane:

```text
teachme pre-check (not implemented in either port: open defect, §3.2, §17)
  → arguments must be a JSON object (else invalidParams)
  → `memory` adapter intercept (opt-in; frozen serve: `view` only)
  → catalog admission (else methodNotFound `Unknown tool: <name>`)
  → transform phase: mode declaration, global modifiers stripped
  → typed decode (argument faults are invalidParams)
  → frozen gate (mutation inventory; `estate_frozen`)
  → record phase (session call count)
  → the v2 operation (a refusal gains its meta)
  → egress: hint, periodic coaching block, trailing serialized block
```

Swift admits the name against the catalog before the transform phase; Rust
admits it inside the typed decode, after the transform. The reply to an
unknown name is the same in both ports.

The Swift authenticated first-party HTTP lane routes its community and
provider tools before this order; the public lane never reaches them. The
Rust `Dispatcher::handle_authenticated` routes community tools to its handler
and provider tools through the provider's admission, and answers any other
name with method not found, so it never enters this order; no lane in this kit
calls it, and a host's manager lane reaches it with the dispatcher and the
`ManagerLaneCapability` that `run_mounted_with`'s `on_dispatcher` hook hands
it (§ 14.1).

## 16. Errors and conformance

### 16.1 Error boundary

Protocol faults are JSON-RPC errors. Runner failures are `tools/call` results
with `isError: true`. `toolDispatchFailure` remains an internal marker and is
not a public wire code.

A `subject` on `moot_file_memory` is checked at decode, before any runner
call, in both ports, after trimming whitespace. An empty, oversize or missing
subject is a JSON-RPC `invalidParams` error, code `-32602`, not an `isError`
result. An empty or oversize subject (over 120 grapheme clusters) is refused
at `$.subject` with the count-free message `exceeds the subject length
contract`, and the correction is `provide at most 120 grapheme clusters`
(ruled 2026-10-05), so the model compresses the subject and
retries rather than trimming to a number. An empty subject gets the same refusal
as an oversize one. A missing subject is
`Missing required argument 'subject'.`. `moot_file_fact` refuses an empty or
oversize subject at decode too, as a `-32602` error at `$.subject` with
`Argument 'subject' must contain 1–120 characters.`; its `isError` form is `BUG K-179`, held, and this text does not fix it.

On `moot_update_memory` (`mutation=set_subject`) the subject is trimmed first, and
an empty subject, or one over 120 grapheme clusters after trimming, is refused at
decode as a JSON-RPC `invalidParams` error at `$.subject`, in both ports; a
missing subject there is the entry's own `mutation 'set_subject' requires
'subject'.`

**Refusal meta (ruling R5 A).** Every v2 refusal (`isError: true` with
`structuredContent.error`) carries `structuredContent.meta`, in both ports,
with exactly four members: `build_id` and `capability_digest` (the serve's,
the values its `moot_help` reports), `effect` (the tool's catalog effect) and
`completeness` (`incomplete`). The frozen refusal is included. A client can
compare `capability_digest` with its cached catalog. JSON-RPC errors and the
`memory` adapter's text results carry no `meta`. The shared fixture
`Tests/Conformance/aria_v2_refusal_meta_parity.json` pins 66 refusal vectors:
a frozen refusal, each operation's own read and write refusals, arguments refused
after decode, and the foreign-estate refusals of the memory verbs (`moot_file_memory`,
`moot_memory_get`, `moot_memory_search`, `moot_memory_list`, `moot_hunt_contradictions`,
`moot_propose_contradictions`), the nine ordinary recalls,
the 23 lenses and the seven memory-mutation verbs (§7), with its precedence over
the user-only `accept` refusal on `moot_update_memory`.

An argument the shared decoder rejects is a JSON-RPC `invalidParams` error
(`-32602`) whose top-level `message` is the data `message`, in both ports.
`data` carries `code` (`invalid_argument`), `path`, `message`, `allowed` (the
declared keys or values, sorted) when there is a closed set, and `correction`
when one applies. The shared decoder's wording, both ports:

| Case | `message` | `correction` |
|---|---|---|
| unknown key (the first in UTF-8 byte order) | `Unknown argument '<key>'.` (with `allowed`) | `Remove the argument or use one of the declared keys.` |
| missing or null required value | `Missing required argument '<key>'.` | `Provide a non-null value for <key>.` |
| wrong JSON type | `Argument '<key>' must be a string.` / `a boolean.` / `an integer.` | `Provide <key> as a string.` (same article) |
| not a UUID | `Argument '<key>' must be a UUID.` | `Provide a valid UUID; accepted input casing is normalized on output.` |
| arguments not an object | `arguments must be a JSON object` (with `allowed`) | `Pass an object whose keys are declared by this tool.` |

`data.path` is JSONPath in both ports, as
DECISION_ARIA_IDENTIFIER_CONVENTIONS_2026-09-11 rules: `$.effort` for a
top-level argument, `$` for the arguments object, `$.signal.scope` for a
member of an object argument, and an index in brackets
(`$.discard_branch_ids[0]`). Swift writes the
`conflicting_arguments` path of a mutually exclusive pair as the RFC 9535 union
(`$['near','query']`), code `conflicting_arguments`, in both ports. A member
the caller named (an unknown key, an unknown `signal` field, an argument to a
status tool) is never parsed as path syntax: an ASCII identifier renders as
`$.key`, anything else in RFC 9535 bracket notation with `\`, `'` and control
characters escaped (`$['a|b']`, `$['$x']`, `$['']`, `$.signal['zz|yy']`). A
caller value or key quoted in a message is capped at 64 Unicode scalars and
`…`. An operation's own checks (an array, an element, a range, a closed set, a
mutually exclusive pair, a payload field) carry Swift's message, `allowed`,
`correction` and path in both ports, checked in Swift's order, so a call with
two faults reports the same one. The exceptions are the two dictionary walks,
the recall and lens family's per-key type loop and the members of
`moot_memory_search`'s `formula_params`: Swift walks them in dictionary order,
which it does not define, so between two faulty keys there neither port
promises which is named. An unknown tool name quoted in `Unknown tool: <name>`
is capped the same way. A missing or wrong-typed string, boolean, integer or
UUID argument is always the shared decoder's wording (missing array arguments
keep each operation's own wording). A key is declared only when its UTF-8
bytes equal a declared key's, in both ports: a canonically equivalent
spelling (`top\u{212A}`, the Kelvin sign, for `topK`) is an unknown key, not
the declared one. The first unknown key is chosen in UTF-8 byte order
(Unicode scalar order), so a key that is not in NFC sorts by its bytes. A nested object's fault names its full path: an element
of `moot_migration_run`'s `entries` or `plans` reports `$.entries[i]` (not an
object), `$.entries[i].key` (unknown, missing or wrong-typed key) and
`$.entries[i].tags[j]`, and `$.plans[i].key` likewise. An unknown memory on
`moot_memory_get` and on every memory mutation is `memory_not_found` with the
message `No authorized memory matched the requested reference.` in both ports.

**Caller instants (ruling R7 A).** Every caller-supplied instant is read
against one accept set, in both ports: `YYYY-MM-DDTHH:MM:SS` with every field
fixed-width ASCII digits (year 4, the rest 2), a day the month has, hour
00-23, minute and second 00-59; then, where fractions are allowed, `.` and
one or more digits (the first three kept as milliseconds); then `Z`, or an
offset `+hh:mm`, `+hhmm` or `+hh` (or `-`), offset hour 00-23 and minute
00-59, which is applied. Everything else is refused: single-digit fields,
other year widths, a sign, `z`, a lowercase `t` or a space, `GMT`, text after
the zone, hour 24, second 60, an out-of-range offset, a day the month does not
have (`2020-02-30`), and an instant without a zone. Fractions are allowed on
`moot_file_memory` `event_time`, the `start_date` / `end_date` instant bound
(a date-only bound is ten scalars, `YYYY-MM-DD`, read as a UTC day), the lens
instants (`splitAt`, `endingAt`, `windowStart`, `windowEnd`) and `moot_dream`
`now`; journal and fact dates (`moot_file_fact` `event_time`,
`moot_write_journal` `entry_time`, `moot_read_journal` `before` and `after`)
and `moot_recall_temporal` `from` / `to` (a second-resolution window) refuse
them. A `moot_recall_temporal` bound is a real `YYYY-MM-DD` day (expanded to
the day's start or end) or an instant, handed to temporal recall as
`YYYY-MM-DDTHH:MM:SSZ` in UTC with its offset applied (an offset that carries
it outside years 0000-9999 in UTC is refused); anything else is
`invalidParams` at `$.from` / `$.to`, `Argument 'from' must be an ISO-8601
date (YYYY-MM-DD) or instant (YYYY-MM-DDTHH:MM:SSZ).` A refused instant is the operation's existing argument error at
its JSONPath (`$.event_time`, `$.now`, ...); a refused window bound is the
`invalid_argument` refusal or error that section describes; a refused lens
instant is the lens's `lens_unavailable` refusal. Swift's
`ISO8601DateFormatter` is not used for caller instants. The shared fixture
`Tests/Conformance/aria_v2_instant_accept_set.json` pins the accepted
spellings (with their epoch milliseconds) and the refused ones in both ports.

An unknown tool name is
`-32601` with the message `Unknown tool: <name>` and no `data`, both ports.
The shared fixture `Tests/Conformance/aria_v2_argument_error_parity.json`
pins these errors in both ports, with one case per operation family
(contradictions, core memory, memory mutations, knowledge and journal, data
mobility, orchestration, recall, similar and transcript recall, help),
two-fault order cases, caller-named member paths, and the echo cap.

### 16.2 Swift

From the repository root, through make (the repository's build and test
entry point):

```sh
make test-one DIR=packages/kits/AriaMcpKit
```

Coverage includes JSON-RPC, framing, HTTP, projection, dispatch, memory, facts,
journal, multi-estate routing, recipes, lenses, vault, datasets, teachme,
coaching, modes, structured recall, and resident behavior. The teachme
coverage asserts only a refusal: an inactive tool name carrying `teachme` is
refused with `methodNotFound` (`Tests/AriaMCPTests/AriaSurfaceV2Tests.swift`, helper
`expectInactiveTeachmeRejected`, and `Tests/AriaMCPTests/AriaSurfaceV2Tests+RefusalsAndMonitoring.swift`, test
`inactiveNamesRejectBeforeClockAndSessionMutationEvenWithTeachme`; Rust
`rust/tests/surface_selection_tests/monitoring.rs`,
`v2_rejects_inactive_names_and_arguments_before_any_control_call`). No test exercises a teachme
guide, because teachme itself is an open defect (§3.2, §17); `Tests/AriaMCPTests/SessionProtocolTests.swift`
pins only the byte identity of `globalModifiersHelpText` (`:54`) and `modesStatusSection` (`:87`), and no test
covers the `ARIASessionProtocol` block or a teachme case.

### 16.3 Rust

```sh
make test-one DIR=packages/kits/AriaMcpKit/rust
make test-one-no-features DIR=packages/kits/AriaMcpKit/rust
```

The first builds with the crate's test features (`arctic-selector`, `native-classifier`, `native-recall-compression`).
`arctic-selector` adds no dependency feature; it compiles the Arctic ONNX
selector and the finders, GLiClass members included, on ONNX Runtime; the crate builds no Candle provider. `native-classifier` turns on
LatticeLib's `lattice-lib-providers` for the lattice classifier. The selector
unit tests live in feature-gated modules; the second builds the crate as its dependents do.

Coverage includes JSON-RPC, framing, dispatch, persistence, HTTP transport,
governor, dataset, structured recall, modes, the first-party provider on the
authenticated entry, and integration modules.

### 16.4 Construction example

```swift
import AriaMCP
import GeniusLocusKit

let dispatcher = ARIA_MCPDispatcher(
    info: .init(name: "aria-mcp", version: "1.0.0"),
    tooling: ToolDispatcher(kit: kit, handle: estate)
)

await StdioServer(dispatcher: dispatcher).run()
```

## 17. Source reconciliation

Transition record of the 2.0.0 consolidation: source material was
preserved without silently selecting among
conflicting snapshots:

| Source difference | Treatment |
|---|---|
| Tool counts differ across interface prose, verb taxonomy, changelogs, ports, and feature gates | Generated `tools/list` is the release census; prose is organized without a fixed total |
| `ARIA_VERB_FAMILIES.md` predates temporal, connected, walk, and later maintenance tools | Later additions are placed in the nearest ratified family/tier and remain explicitly named |
| Older dense-row vocabulary has five fields; later candidate-row contract has seven components | §11 carries the decided seven-column canonical row (fixed columns, R16); superseded renderings are conformance-backlog defects per Spec §13.3, not documented variants |
| Spec and Interface both describe endpoint behavior and wire forms | Behavioral rules moved to Spec §12; serialization stays here in §13 |
| Spec and Interface both describe tool semantics | Behavioral invariants moved to Spec; names/args/replies/follow-ups remain in §§5–10 |
| Main documents contain large historical changelogs | Histories externalized: ARIA_MCP_SPEC_CHANGELOG.md and ARIA_MCP_INTERFACE_CHANGELOG.md carry the full ladders |
| Source unlock response examples and implementation fixtures require reconciliation | Reconciled: §13.2 gives the unlock and lock replies both ports write (Swift `HTTPServer+ControlUnlock.swift` `controlUnlock`, Rust `rust/src/http_server/control_unlock.rs:13-88`) |
| Documented behaviour the code does not implement | Kept as the contract and marked "open defect" at the entry; one row each below |
| Port divergence: the estate check on SQLite opens of Swift `mootx01 serve` (§2.8, Spec § 7.3) | The Rust serve open, mount open and `new_sqlite`, and Swift `aria-mcp`'s SQLite open (`checkedSQLiteStorage`), admit an existing file, classify it and refuse one with no schema ledger (the same not-an-estate reason), no stamp or a non-current stamp before geometry normalization, before the store opens and before any migration write (§2.8). Swift `aria-mcp` and Rust print the same pre-ledger line and the same no-stamp line for a file with a schema ledger and no stamp. The Swift serve open of the `mootx01` host (`openAndWire`) opens the raw storage before it reads the stamp, then checks the stamp of an existing estate before the estate is created or opened (`requireCurrentEstateFormat`) and refuses a missing, older or newer stamp (`migrationRequired`, `unsupportedFuture`); it never runs the migration chain. The Swift `mootx01` host owns that open. Spec § 7.3 states the check for the Rust port. The community daemon of the Swift `mootx01` host opens through the catalog's prepare and reports an estate with no stamp or an older stamp as the lifecycle state `migrationRequired` (plan `sourceVersion` = the stamp found, none when missing; `targetVersion` = this build's format; `expectedEffect`: run `mootx01 upgrade` with the estate stopped), and an estate stamped newer than this build, or below the oldest format this build upgrades, as `blocked` with reason `format-unsupported`; never `corrupt`, never a restore choice. The Rust community daemon maps GeniusLocusKit's own migration refusal the same way (`MigrationRequired`, whatever its cause, to `migrationRequired`; `UnsupportedFuture` and `BelowCompiledFloor` to `blocked` `format-unsupported`). |
| Open defect: a mount refused as a repeated estate UUID changes its `estate.sqlite` (§ 2.8, § 14.2.1, Spec § 11.7) | Rust only. A mount whose estate UUID repeats a served estate's, in a different file, is refused by the coordinator at admission inside `EstateRegistry::open_mount`. Before that refusal the open has already written to the mount's `estate.sqlite` (the store's schema write turn, the manifest defaults; PersistenceKit and LocusKit code, ordered by GeniusLocusKit). In the copied-default fixture, no other file in its directory is added or changed. The contract is that a refused duplicate writes nothing. Status: open (G2). The closure chain, none of it published yet: PersistenceKit's open-classification race (pk-open-classify-race), then LocusKit's attach-only construction, then GeniusLocusKit's read-only estate-id read before any connection opens (glk-duplicate-id-before-open), then routing the kit's and the CLI's admission through that read. The gate `a_refused_duplicate_mount_leaves_its_files_unchanged` (`rust/tests/serve_mount_skip_tests/repeated_default.rs`) is ignored until the chain lands; it is not weakened. A directory or database-file repeat is refused before the open and is not affected. Swift's mount opens are the host app's |
| Open defect: a Rust mount open that fails after the store is created can leave files (§ 2.8, § 14.2.1, Spec § 11.7) | Rust only. `EstateRegistry::open_mount` refuses a SQLite mount whose `estate.json` the manifest refresh would refuse before it creates the estate directory, the database or an identity key (`require_refreshable_manifest`), so that refusal writes nothing. A failure after the store is created (the store open, the estate-UUID read-back, coordinator admission, which on a federating open can mint an identity key, the semantic wiring, the manifest refresh's posture recheck or its write) closes the estate again but leaves what the open created, the estate directory `sqlite_estate_path` creates among it. The contract is that a skipped mount writes nothing. Removing files after the failure does not meet it: a file absent before the open is no proof that the open created it, so a removal could delete another writer's file. The K-742 `sqlite_file` classifier runs before anything is written, but it decides only what kind of file the path is, not whether the open will be admitted. The fix is GeniusLocusKit's check-only open (request glk-duplicate-id-before-open), which knows every refusal before anything is written. Swift's mount opens are the host app's |
| Port divergence: the at-rest posture check on SQLite opens (§ 2.8, Spec § 7.3) | Rust only. The Rust serve open, mount open and one-shot dream open refuse a request whose at-rest posture contradicts the estate file, before anything is written, except in the encryption-pending state that § 2.8 admits. The Swift zone has no open of a SQLite estate: `EstateMount` (`Sources/AriaResident/EstateMount.swift`) and `ToolDispatcher.registering(_:)` take an already-open handle, and zone Swift runs no manifest refresh. The Swift opens are the host lanes' (`apps/mootx01` ServeCommand.swift and ServeMounts.swift, `apps/aria-mcp-server` AriaMCPMain+Run.swift), and each host reads the posture from the file before it opens. Not applicable in this kit |
| Open defect: `teachme` (§3.2, §15.3, `moot_estate_status`) | No v2 input schema declares it and no dispatch step intercepts it, both ports (`rust/src/surface.rs` and `rust/src/surface/` name no `teachme`); `Sources/AriaMCP/TeachmeGuides.swift` does not exist (§15.1) |
| Open defect: `moot_confirm_memory` `note`; `moot_update_memory` `note` with `confirm` | Both ports refuse it (`Sources/AriaMCP/AriaV2UpdateMemoryRequest.swift:79-83`, `rust/src/v2/memory_mutations/v2_update_memory_request_impl.rs:44-49`); the confirm schema does not declare `note` |
| Open defect: `moot_fact_timeline` optional `entity` | The schema names it `subject` and both ports require it |
| Open defect: `moot_lens_apriori` `minSupport`, `minConfidence`, `minLift`, `maxK` | The schema declares only `estate_id` and `limit`; the thresholds are fixed at 0, 0, 1 and 3 (`Sources/AriaMCP/AriaV2GeniusLocusLensLowerAuthority+Execute.swift:520-524`) |
| Open defect: `moot_hunt_contradictions` `probe_limit`, `now`, `tier`, `top_k` | The schema declares only `estate_id` and `limit`, both ports |
| Open defect: `moot_propose_contradictions` binding and candidate refusals | BUG K-360: Swift returns `proposal_mismatch` (not retryable, `Sources/AriaMCP/AriaV2ContradictionReferences.swift:84-90`) for both a caller-context and an estate-context mismatch, and `invalid_candidate` (not retryable, `:101-107`) for a candidate ID outside the analysis. Rust splits the first into `proposal_context_mismatch` and `proposal_estate_mismatch` (both not retryable, `rust/src/v2/contradictions/v2_contradiction_proposal_refusal_impl.rs:23-39`) and returns `proposal_candidate_unavailable` (retryable true, `:41-48`) for the second |
| Open defect: operational codes of `moot_memory_list`, `moot_hunt_contradictions` and `moot_propose_contradictions` | BUG K-361 (list part): `cursor_mismatch` is retryable true in Swift and false in Rust (`rust/src/v2/memory_list/memory_list_cursor_store_impl.rs:26-57`), and the four cursor texts differ between the ports (`Sources/AriaMCP/AriaV2MemoryListService.swift:120-136`). Hunt: Swift returns `proposal_mismatch` (not retryable, `Sources/AriaMCP/AriaV2Contradictions+Hunt.swift:26-32`) for an estate handle outside the analysis context; the refusal contract keeps it, and Rust cannot reach the case (`rust/src/surface/execute_contradiction_hunt.rs:17-21`). BUG K-362 (hunt limit refusals): Swift returns `analysis_too_large` (retryable true, `AriaV2ContradictionReferences+Capacity.swift:62-65`) and Rust returns `analysis_unavailable` (retryable true, `rust/src/surface/execute_contradiction_hunt.rs:26`, `:43`, `:62`). Propose: Rust returns `proposal_unavailable` (retryable true, `rust/src/surface/execute_contradiction_proposal.rs:23`), which Swift does not emit |
| Open defect: `moot_recall_vague` `constituents_per_hit`, `total_constituents` | Undeclared, both ports. The ports also diverge: Swift defaults `limit` to 8 and fixes 8 constituents per hit and 32 in total (`Sources/AriaMCP/AriaV2GeniusLocusRecallLensAuthority+Execute.swift:253`); Rust defaults `limit` to 20, caps it at 50 and passes it as all three (`rust/src/v2/recall_lens/execute_vague_recall.rs:16-26`) |
| Open defect: `moot_lens_complexity` `filter` | Undeclared, both ports |
| Open defect: `moot_lens_precedence` `k` | Undeclared, both ports |
| Open defect: `moot_lens_rhythm` `topK` | Undeclared, both ports |
| Open defect: `moot_recall_walk` `now`, and the 50 maximum on `limit` | `now` is undeclared and the schema states no maximum on `limit`, both ports |
| Open defect: `moot_memory_search` `anomalous_filter` | Undeclared, both ports |
| Open defect: `moot_recall_shaped` `near` | Undeclared, both ports |
| Open defect: `moot_file_memory` `classificationScheme` | Undeclared in the v2 schema, both ports, so a call that carries it is refused as an undeclared key; nothing decodes it. The Swift helper `ToolDispatcher.decodeClassificationScheme` (`Sources/AriaMCP/ToolDispatcher+AdjectiveDecoders.swift:43-52`) has no caller, and Rust has no decoder for it |
| Open defect: `moot_estate_status` `sync:` and `frozen:` text lines (§12.2) | Neither port renders them; the sync token travels only in the `data` key `sync_state` |
| Open defect: `trace_rows: unavailable` on a trace-read failure (§12.2) | Neither port renders a `trace_rows:` line; a trace-read failure omits `recall_trace_count` from `data` instead (`Sources/AriaMCP/AriaV2GeniusLocusEstateDiagnosticsProvider+Orientation.swift:73`, `Sources/AriaMCP/AriaV2EstateStatusData+JSON.swift:32`, `rust/src/v2/estate_diagnostics_provider/selected_estate_diagnostics_authority_estate_diagnostics_authority.rs:86-87`) |
| Open defect: dataset operators `contains`, `starts_with`, `ends_with` | Both ports refuse them: Swift admits only null and comparison leaves (`Sources/AriaMCP/AriaV2DataMobilityRequest+DatasetValidation.swift:32`), Rust only `eq` through `gte` (`rust/src/v2/data_mobility/v2_dataset_query_request_impl.rs:81`, `:85`) |
| Open defect: `moot_lens_moment` `comparison_windows` (optional array of comparison windows) | The released input schema declares it a string in both ports (`Catalog/operations/lens_moment.json`, `input_schema.properties.comparison_windows`), and both ports refuse any value (`Sources/AriaMCP/AriaV2GeniusLocusLensLowerAuthority+Execute.swift:545-546`, `rust/src/v2/lens_lower/moment.rs:17-18`) |
| Open defect: §12.1 status protocol block | Defined but never appended: Swift `ARIASessionProtocol` and `modesStatusSection` (`Sources/AriaMCP/SessionProtocol.swift:22`, `:42`), Rust `ARIA_SESSION_PROTOCOL` and `modes_status_section` (`rust/src/session_protocol/aria_session_protocol.rs:7`, `rust/src/session_protocol/modes_status_section.rs:12`) have no caller outside tests. The defined text also differs from the §12.1 literal by line diff, identically in both ports: (1) its first line reads `Call moot_estate_status with teachme:true to receive the orientation guide (no status payload is returned).` where §12.1 reads `… for a full orientation guide.` (`Sources/AriaMCP/SessionProtocol.swift:25`, `rust/src/session_protocol/aria_session_protocol.rs:8`); (2) it has a fifth line, absent from §12.1, between the `hint:` line and the `moot_file_memory` line: `— Declare a mode with mode:"Recall=Auto" on any call to set the session default; full global-modifiers grammar in moot_help directory.` (`Sources/AriaMCP/SessionProtocol.swift:29`, `rust/src/session_protocol/aria_session_protocol.rs:12`). The other eight lines match. Outside the block, the two constants also differ from each other in their leading separator: the Swift literal opens with one newline (`Sources/AriaMCP/SessionProtocol.swift:22-23`), the Rust constant with two (`rust/src/session_protocol/aria_session_protocol.rs:7`) |
| Open defect `BUG K-181`: S1 grammar (§11.2, and the `moot_memory_search` Output entry) | No live reply writes the S1 rows as text lines. The live text is the count header `found N candidate memory\|memories` with any answer and control lines; the rows reach the structured data and the serialized-JSON block of the last text block only (Spec § 8, serialized-payload invariant). The grammar is the contract until the 1.2 composer |
| Open defect `BUG K-182`: S2 and S3 grammars (§11.5, §11.6) | No live memory-list, batch memory-get or single-id get writes these rows. The live texts are `Enumerated N authorized memories from a complete current inventory.` (`moot_memory_list`), `Fetched N authorized memories.` and the skim blocks (`moot_memory_get`). The rows reach the structured data and the serialized-JSON block only. The grammars are the contract until the 1.2 composer |
| Open defect `BUG K-183`: cap lines (§11.1 rule 6, §11.7) and S4 fact coaching (§11.7) | The cap line is never emitted: Swift `renderCapLine` (`Sources/AriaMCP/ResultComposer+CapLine.swift:13`) and Rust `render_cap_line` (`rust/src/result_composer/render_cap_line.rs:9`) have no caller. The fact coaching hint keys on the header `found 0 facts` (`Sources/AriaMCP/CoachingEngine.swift:64-68`, `rust/src/coaching_engine/hint.rs:75-79`), which no live reply writes; live fact search writes `Found N authorized facts.` and the timeline writes `Read N authorized facts.`, so the hint never fires. The S4 headers are the contract until the 1.2 composer |
| Open defect `BUG K-184`: connection search and map header text (§11.8), and connection coaching | No live reply writes the S5 header. Both ports write `Found N authorized connections.` (search) and `Mapped N authorized connections.` (map) (`Sources/AriaMCP/AriaV2KnowledgeJournalService+Connections.swift:8`, `:14`; `rust/src/surface/knowledge_journal_route.rs:17-18`). Connection coaching keys on `found 0 outgoing` and `found 0 incoming` (`Sources/AriaMCP/CoachingEngine.swift:58`, `:79`; `rust/src/coaching_engine/hint.rs:67`, `:103`), which no live reply writes, so the hint never fires |
| Open defect `BUG K-185`: control lines (§11.3, SPEC § 8.4) | Live on `moot_memory_search` in both ports: the `discrimination: low` and `medium` lines and the `retrieval: degraded` line (`Sources/AriaMCP/AriaV2MemoryOperations+Search.swift:96`, `:107`; `rust/src/v2/core_memory/execute_memory_search_under.rs:94-99`, `:111`). Not live: the `temporal:` line, which neither port writes. Composed by `RecallDiscrimination` but absent from § 11.3: the `discrimination: not_found` text and the `(semantic lane dark …)` caveat. The `walk:`, `note:` and `hint:` lines come from the shared composer's `controlLines` (`Sources/AriaMCP/ResultComposer+ControlLines.swift:16-50`, `rust/src/result_composer/control_lines.rs:7-37`); the live tools that reach them are not verified |
| Open defect `BUG K-186`: synthesis document (§11.4) | No live `moot_synthesize` reply writes the document. Its reply is `moot_synthesize completed for selected estate <uuid>.`; the normalized cues and the summary are in the structured data and the serialized-JSON block only. The document is the contract until the 1.2 composer |
| Open defect: `moot_connection_search` returns outgoing edges | An omitted `direction` defaults to `both` in both ports (`Sources/AriaMCP/AriaV2KnowledgeJournalRequest.swift:26`, `rust/src/v2/knowledge_journal/v2_connection_search_request_impl.rs:9`), so incoming edges are returned too |
| Open defect: `moot_connection_map` returns incoming edges | Both ports walk active tunnels breadth-first in both directions up to `depth` hops (`Sources/AriaMCP/AriaV2GeniusLocusKnowledgeJournalBackend+Connections.swift:25-51`, `rust/src/v2/knowledge_journal/coordinator_knowledge_journal_lower_v2_knowledge_journal_lower.rs:73-90`) |
| Open defect `BUG K-187`: sensitivity advisory (§11.12; `moot_memory_search`, `moot_memory_get`, `moot_estate_status`) | The advisory's fix is the separate feature `sensitivity-advisory`, which this change does not build. No surface carries it in either port: not the search or get description in `tools/list`, not the status body, not an orientation guide. No code or comment in either port mentions it |
| Open defect: `aria-mcp --version` (`moot_memory_get` converter lines) | The `aria-mcp` reference server has no `--version` in either port and refuses it as an unexpected argument (`apps/aria-mcp-server/Sources/aria-mcp/AriaMCPMain+Arguments.swift:18-44`, `apps/aria-mcp-server/rust/src/parse_arguments.rs:12-43`); `mootx01 --version` prints the converter lines |
| Open defect `BUG K-160`: 38-digit Swift parse limit (§2.3) | Label only. Foundation keeps 38 significant digits of a long-mantissa JSON token and a token that differs from a rounding boundary only past digit 38 can read differently in the two ports. No parser or skip change is made by this text; the shared vector `LocusKit/Tests/Conformance/json_float_parse_v1.json` pins the parse |
| Open defect: `moot_dataset_query` default `limit` 1,000, maximum 10,000 | Both ports default to 100 (`Sources/AriaMCP/DatasetTools+DirectDatasetQuery.swift:34`, `rust/src/dataset_tools/dataset_query_snapshot.rs:39`) and refuse a `limit` above 1,000 (`Sources/AriaMCP/AriaV2DataMobilityRequest+Decode.swift:106`, `rust/src/v2/data_mobility/v2_dataset_query_request_impl.rs:15-16`) |
| Open defect: `moot_move_memory` optional `wing` | The public lane requires `wing` in both ports (`Sources/AriaMCP/AriaV2MoveMemoryRequest.swift:18-19`, `rust/src/v2/memory_mutations/v2_move_memory_request_impl.rs:13-14`); only the stable first-party provider fills an omitted `wing` (Swift `Sources/AriaMCP/FirstPartyProviderExecutor+DispatchAdmitted.swift:134-154`; Rust `rust/src/first_party_provider/`, § 14.1) |
| Open defect: `moot_erase_memory` required `reason` | `reason` is optional in both ports' schema and decoder (`Sources/AriaMCP/AriaV2EraseMemoryRequest.swift:26`, `rust/src/v2/memory_mutations/v2_erase_memory_request_impl.rs:12`, `:23`), so an erase without it is not refused |
| Open defect: `moot_monitoring_status` sets monitoring | The tool accepts no arguments in either port and only reads (`Sources/AriaMCP/AriaV2MonitoringInspection.swift:10`, `rust/src/surface/selected_surface_decode.rs:209-216`); setting is `moot_monitoring_set` |
| Open defect `BUG K-162`: S6 tabular grammar (§ 11.9, SPEC § 8.10), the two dataset Output entries, and the absent stats `mean` and `stddev` | No live dataset reply renders the S6 grammar. `moot_dataset_query` and `moot_dataset_stats` write the short texts of their Output entries and the JSON data objects that the catalog output schema declares (`Catalog/operations/dataset_query.json` and `dataset_stats.json`, `output_schema.properties.data`). The stats reply has no `mean` or `stddev`, and the catalog schema declares neither; that promise stays open under this label. Empty string in S6 tabular output (§ 11.9): § 11.9 writes an empty string as `""`, but both ports write it unquoted. The S6 quoter quotes a value only when it contains the separator, a quote, LF or CR, or has a leading or trailing U+0020, and an empty value meets none of these, so its empty-string branch is unreachable (`Sources/AriaMCP/ResultComposer+S6Encoding.swift:46-48`, `rust/src/result_composer/s6_quote_if_needed.rs:20-23`). An empty string is therefore indistinguishable from NULL, which § 11.9 writes as an empty unquoted field |
| Open defect `BUG K-159`: dataset timestamp calendar/range parity (`moot_dataset_query`, § 5.2; `moot_dataset_stats`, § 10.2; `moot_vault_export` companion CSV, § 10.3) | For `-62135596800000` ms, Swift's Foundation `ISO8601DateFormatter` prints `0001-01-03T00:00:00Z`, while Rust's `result_composer::iso8601_utc` prints `0001-01-01T00:00:00Z`. Query cells and stats extrema use `Sources/AriaMCP/DatasetTools+DirectJSONValue.swift` `directJSONValue` and `rust/src/dataset_tools/typed_value_to_json.rs` `typed_value_to_json`; companion CSV uses `Sources/AriaMCP/VaultTools+ExportDatasetCSVs.swift` `typedValueToCSVText` and `rust/src/vault_tools/typed_value_to_csv_text.rs` `typed_value_to_csv_text`, with Rust timestamps routed through `rust/src/result_composer/iso8601_utc.rs` `iso8601_utc`. Ancient dates, era/year spelling and range extremes remain unresolved under F3; no expected calendar/range value is ruled and no fix is claimed. The five ancient/extreme diagnostic dates are not shared fixture cases, because a shared expected value would select an F3 option before the ruling |
| Open defect `BUG K-179`: `moot_file_fact` empty or oversize `subject`, `isError` form (§ 6.3, § 16.1; the 8.0.0 changelog entry) | The `isError: true` form (code `invalid_argument`, not retryable) is not produced. Both ports refuse at decode instead, as a JSON-RPC `-32602` at `$.subject` with `Argument 'subject' must contain 1–120 characters.` (`Sources/AriaMCP/AriaV2KnowledgeJournalRequest.swift:20`, `rust/src/v2/knowledge_journal/decode_helpers.rs:18`). No fix is claimed |
| Swift-only lane method: `mootx01/host/hosted-estates` (§ 13.3) | Not a gap: the authenticated first-party wire is Swift only per Spec § 13.2, so the Swift authenticated lane answers the method and the Rust port hosts no first-party server. On Rust the manager lane's hosted-estate listing is `GET /api/admin/estates` (MOOT_MGR_SPEC § 17.1), served by mootx01's manager lane when that lane is built. The listing the method returns is the one § 13.1 pins by the shared fixture. Listed here so the Swift-only shape is findable from the source reconciliation |
| Known divergence: `moot_vault_export` failure form (§ 10.3) | Swift starts the job and returns its job id; a failure, such as a manifest `version` above 2 (checked before any note is written), fails the job, and `moot_vault_job` reports it failed with the fixed data-mobility error, the cause going to stderr only (`Sources/AriaMCP/VaultTools+LaunchExport.swift:43-44` check, `:80-81` the job's catch). Rust runs the export synchronously and refuses the call itself: `isError: true`, code `mobility_unavailable`, no job recorded (`rust/src/vault_tools/launch_export.rs:26-33`, `rust/src/surface/selected_vault_mobility_lower_data_mobility_lower.rs:89-92` drops the launch error to `()`, `rust/src/v2/data_mobility/v2_data_mobility_service_impl.rs:53` maps it to unavailable, rendered at `rust/src/surface/execute_vault_lifecycle.rs:117-125`); its job ledger has no failed state. Work order `amk-rust-vault-failed-job` owns the fix and removes this row |

Names found only in legacy or supporting prose are retained here rather than
misrepresented as current projected tools:

- `moot_estate_reconnect` is the retired name whose rationale is captured by
  `moot_estate_ping` in Spec §14.1;
- `moot_recollect` was a retired notice-only stub; removed with the v2 surface adoption (git tag ARIAv1-Terminus);
- `moot_update_check.py` is an update-check hook, not an MCP tool; and
- `moot_vault_*` is prose shorthand for the five explicitly listed vault tools,
  not an additional tool name.

## Knowledge and journal refusals

Both ports refuse the ten knowledge and journal operations
(`moot_connection_search`, `moot_connection_map`,
`moot_connection_proposals`, `moot_file_fact`,
`moot_fact_search`, `moot_retire_fact`, `moot_review_fact`,
`moot_fact_timeline`, `moot_write_journal`, `moot_read_journal`) with the
same codes, as `isError: true` results:

| Case | Operations | Code | Retryable |
|---|---|---|---|
| `estate_id` names another estate: "The requested estate is not available to this caller." | connection search, map and proposals, file fact, retire fact, write and read journal | `invalid_argument` | no |
| `estate_id` names another estate: "The requested estate is unavailable." | fact search, fact timeline | `invalid_argument` | no |
| the source memory is missing or above the caller's ceiling, or the filed fact does not project for the caller | file fact | `source_unavailable` | no |
| the fact is missing or hidden from the caller: "The target fact is not available to this caller." (a visible fact that is already retired is not refused by retire fact: it answers success with its lifecycle) | retire fact, review fact | `invalid_argument` | no |
| the fact is visible but not provisional | review fact | `fact_not_provisional` | no |
| the provider has no canonical fact query | fact search, fact timeline (canonical form) | `operation_failed` | no |
| any other estate failure | all ten | `operation_failed` | no |
| the host's access gate refuses | all ten | the gate's code | the gate's |

The typed service layer below the wire keeps the finer code: a hidden fact
on retire is `fact_unavailable` at path `fact_id` (Swift
`AriaV2InvalidArgument`, Rust `V2KnowledgeJournalError::InvalidArgument`),
and a missing canonical provider is `canonical_fact_query_unavailable`. The
selected surface renders every invalid-argument failure as
`invalid_argument` and every uncaught failure as `operation_failed`. A
connection whose endpoint drawer is missing or whose ids are not UUIDs is
omitted from connection results rather than refused.

The contract is the code and `retryable`. An `operation_failed` refusal for a
connection or fact failure that has no worded text of its own reads
`<verb> failed: <reason>` in both ports. `<verb>` is the dispatch verb name
both ports share (for example `query_facts`). `<reason>` is the failure's
display text with at most one leading internal type-name prefix removed (a run
of letters, digits or underscores followed by `: `); it is never a debug
rendering of the error value. The quiesced refusal keeps its fixed text
(Spec, quiesced estate), and a failure that already has worded text keeps it.
Status: the Swift port still prints the thrown error value; the Rust port
already words its verb failures this way. Swift's estate
check also compares the caller context's estate with the opened handle; in
Rust the registry pairs the admitted estate id with its handle, so only the
caller-supplied `estate_id` is compared.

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

### Security boundaries for review, lenses, and memory reads

`moot_review_tunnel` accepts `tunnel_id`, `decision` (`accept`, `reject`,
`endorse`), optional `note`, and optional `estate_id`. `reviewed_by` is an
unknown argument. Attribution comes from trusted caller context or the daemon
identity. The trusted user identity is typed (Swift `AriaV2TrustedUser` on the
memory-operation context, Rust `V2CallerBinding::User(TrustedUser)`); no server
identity, caller id or other string makes a caller the user. The user's
decisions record the audit spelling `user`, and a caller named `user` records
the same spelling, so an audit row reading `user` does not by itself show that
the user decided: the verdict is typed, the spelling is not. Only the trusted user identity may
accept a proposal. Likewise only the trusted user identity may accept a memory (`moot_update_memory`
`mutation: "accept"`) or confirm a proposed memory (`mutation: "confirm"` and
`moot_confirm_memory`), one whose state is pending, or whose trust is proposed
and that is not accepted.
Trusted-user dispatcher context is required. The daemon gives it by how a
session was minted, never by an argument, and only to first-party app
sessions: an authenticated first-party lane session that is not restricted to
exportable recall (the Pro and Community apps), the in-process owner session
(`FirstPartyInProcessProvider`), and a manager session
(`ARIA_MCPDispatcher.managerLane(_:foregroundGate:)` with the capability a
`FirstPartyAuthServer` issues, moot-mgr's manager lane). On a call whose
recall policy is no-grant (`.noGrant`, Rust `NO_GRANT`), those sessions review
as the user: `accept` activates the proposal,
`reject` is a user verdict (withdrawn, never re-proposed), and `endorse` is
recorded under the user. On such a call they also accept and confirm memories
as the user. A call whose policy the authority narrowed runs as its own caller
(Swift: the session's `first-party:` caller id; Rust: the provider name); a
link it makes and a memory it files record the provider name
`FirstPartyProvider` as their adder in both ports (so does a fact filed on a
no-grant call), and the `first-party:` caller id is never recorded as an
adder, an audit writer or an estate row.
Under a restrictive policy (any policy other than no-grant), the first-party
provider answers `moot_review_tunnel`, `moot_confirm_memory`, and
`moot_update_memory` with `mutation` `accept` or `confirm`, with
`recall_policy_restricted` ("The active recall policy does not permit this
operation."), in both ports, before the operation reads or writes
anything. The restricted exportable-only (LAN) first-party session is always
under a restrictive policy, so it gets `recall_policy_restricted` for all
three. Every other caller keeps its agent
identity, including MCP agents and plugin hooks on the plain lane of the same
daemon port and on stdio. Where the plain lane or stdio serves
`moot_review_tunnel`, in both ports, it may `endorse` or `reject` (an
objection, not a verdict), and its `accept` is refused with `invalid_argument`
"Edge activation is user-only: the authenticated reviewer may use 'endorse' or
'reject'.". An agent-identity caller's memory `accept` is
refused before any read with `invalid_argument` "Memory acceptance is
user-only: the authenticated caller may not use mutation 'accept'.", and its
confirm of a proposed memory with `invalid_argument` "Confirming a proposed
memory is user-only: the authenticated caller may confirm only a memory that is
not a proposal.". Each of the three is an `isError: true` refusal with
`retryable: false` and the meta every refusal carries, and its `data` names the
argument only the user may use, as a malformed argument's does:
`{code: "invalid_argument", path, message}`, with path `$.mutation` for
`moot_update_memory`, `$.memory_id` for `moot_confirm_memory`, and `$.decision`
plus `allowed: ["endorse", "reject"]` for `moot_review_tunnel`. Both ports
return the same refusal to every session that is not the trusted user, on
every lane that reaches the gate; on the first-party provider a call under a
restrictive policy gets `recall_policy_restricted` first and never reaches it.
The confirm check runs after the
sensitivity ceiling gate, so an absent or above-ceiling memory is still
`memory_not_found`; confirming a memory that is not a proposal is open to every
caller that reaches the gate. A first-party `moot_confirm_memory`, or
`moot_update_memory` confirm, under a restrictive policy is refused by name
whether or not the memory is a proposal: `recall_policy_restricted`. Where the plain lane serves no tools (a
community-only daemon), a plain-lane call gets JSON-RPC method-not-found
(`-32601`). The Rust port has no first-party HTTP lane (no
`POST /mcp/first-party`), but its stable provider's manager sessions (§ 14.1)
act as the trusted user on a `NO_GRANT` call on `moot_review_tunnel`, on
`moot_update_memory` with `mutation` `accept` or `confirm`, and on
`moot_confirm_memory`, as Swift's manager session does; every other mutation,
and every mutation that runs under another policy, runs under the provider's first-party
identity, the provider name `FirstPartyProvider` (a link records it as its
adder); Swift runs them under the session's `first-party:` caller id with the
provider name as its server identity, so a link, a filed memory and a filed
fact record `FirstPartyProvider` as their adder in both ports.
Its other sessions are agent sessions. In both ports the user's decisions
(memory accept, confirm of a proposal, tunnel accept, and the permanent user
reject) are reached only by a call carrying the typed user identity, which only
the first-party manager or trusted session at the no-grant policy carries; a
host whose server identity is spelled `user` gets the user-only refusals, and
its reject is an objection.

Memory search filters provenance before packaging answer citations. The
`explain` option gates discrimination text. Contradiction totals describe only
the admissible population; compatibility withheld counters are zero and do not
reveal protected populations. FDC reclassification filters the caller's current
sensitivity ceiling before applying limits, reporting, or writing anchors.
First-party lens discovery uses the first-party projected schemas.

## Matrix refresh reporting

`moot_dream` invokes the shared GLK refresh owner, preserving its existing
input arguments and completed-cycle meaning.

`moot_rebuild_status` preserves `data.state: running | idle` and adds
`data.matrix`: `phase` (idle/queued/running/deferred/failed), nullable
`generation`, `watermark` as physical-ms.logical-count.node-id, nullable
`reason`, `migration_phase`, and measured `reclaimed_bytes`.
The matrix object is an optional additive schema member; the production adapter
includes it. Outstanding migration or physical reclamation is separate from
execution state. Idle execution does
not assert maintenance completion. A status read never starts or claims work.

Matrix refresh is rebuild work, not an encode-drain lane. No public tool or
request argument is added. Both native adapters expose the same meanings.
Normal serving refuses a historical estate until offline upgrade completes;
an interrupted upgrade is reported by the installer, not as a serving success.
