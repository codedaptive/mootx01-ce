---
title: moot-memory Adapter Specification
version: 4.0.1
status: active
date: 2026-12-09
description: "Specification for moot-memory, the Python client that backs the Anthropic memory_20250818 tool with a governed MOOTx01 estate by forwarding every command to the daemon's `memory` MCP tool."
spec_type: kit
authors: MOOTx01 maintainers
relates_to:
  - docs/reference/MOOT_MEMORY_ADAPTER_INTERFACE.md
  - docs/reference/ARIA_MCP_SPEC.md
  - docs/reference/ARIA_MCP_INTERFACE.md
---

# moot-memory Adapter Specification

## § 1: What this package is

`moot-memory` (source: `apps/moot-memory-adapter/`) is a small Python package
for Anthropic Messages API callers who run their own tool-use loop. It backs
the Anthropic `memory_20250818` tool with a MOOTx01 estate: a model that
believes it is reading and writing files under `/memories` is in fact reading
and writing governed drawers, with deduplication, provenance, sensitivity
tiers, confirmation state and a full audit trail.

The package does no governance itself. It validates the path, then forwards
each command as one JSON-RPC 2.0 `tools/call` to the daemon's `memory` tool
over the daemon's MCP HTTP transport. Drawers, withdrawal instead of erase,
the sensitivity tiers and the audit trail are the daemon's work, specified in
`ARIA_MCP_SPEC.md` and `ARIA_MCP_INTERFACE.md`.

Clients that already connect to the daemon over MCP (Claude Code, Claude
Desktop) call the `memory` tool directly once it is enabled and do not need
this package.

This package is a **client library**: stateless, no managed lifecycle, at most one
HTTP request per command.

## § 2: Scope

This specification defines:

- The promise the client makes to its caller: which commands it accepts,
  which paths it refuses before any network call, what it returns, and that
  it never raises.
- How each `memory_20250818` command maps onto estate behaviour, as the
  client presents it to its caller.
- The transport the client uses to reach the daemon.
- The known places where the shipped code, client or server, falls short of
  that promise (§ 9.1, § 9.2).

This specification does NOT define:

- API signatures: those live in `MOOT_MEMORY_ADAPTER_INTERFACE.md`.
- The server side of the `memory` tool (projection, dispatch, frozen-serve
  posture, sensitivity grant ceiling, visibility): see
  `ARIA_MCP_INTERFACE.md` (the `memory_20250818` paragraph in the tool
  projection section) and `ARIA_MCP_SPEC.md` § 12.4.
- Anthropic's `memory_20250818` tool schema itself, which is Anthropic's.

## § 3: Position in the kit family

```
Anthropic Messages API caller (external)
        │  memory_20250818 tool_use blocks
        ▼
moot-memory (this package, Python)
        │  JSON-RPC 2.0 tools/call "memory" over HTTP
        ▼
mootx01 daemon, aria-mcp `memory` tool
  (packages/kits/AriaMcpKit/Sources/AriaMCP/ToolDispatcher+Memory*.swift,
   packages/kits/AriaMcpKit/rust/src/memory_adapter/)
        │
        ▼
GeniusLocusKit capture / withdraw on the daemon's default estate
```

**Depends on:** the Python 3.10+ standard library (`json`, `urllib`) at
runtime; optionally the `anthropic` SDK (`anthropic>=0.86.0`, extra
`moot-memory[anthropic]`) for the SDK subclass; a running `mootx01` daemon
serving MCP over HTTP with the memory tool enabled
(`mootx01 enable memory-tool`, which sets `MOOTX01_MEMORY_TOOL`).

**Consumed by:** external Messages API callers. No code in this repository
outside the package's own tests imports `moot_memory`.

## § 4: Invariants

**I-1 (path guard):** Before any network call, the client refuses a path
that is empty; contains `%2e` or `%2f` in any letter case; contains `..`;
is neither `/memories` nor under `/memories/` (a path-segment boundary, so
`/memories2/x` is refused); or has any non-empty segment that starts with
`.` (no hidden files). Both `old_path` and `new_path` of `rename` are
checked.

**I-2 (size cap):** No file under `/memories` exceeds 100 KB
(102,400 bytes, UTF-8). Text over the cap is refused, by the client before
any network call and by the server. The client measures the UTF-8 bytes of
the text each command adds: `create` `file_text`, `str_replace` `new_str` and
`insert` `insert_text`. A lone surrogate in any of the three is refused
locally as well. The server enforces the cap on the resulting content of
`create`, `str_replace` and `insert` before capture in both ports (ARIA_MCP
6.1.0). The client refusal is never wrong: the resulting content is never
smaller than the text the command adds (for `str_replace`, the existing
content contains `old_str`). Residual: an edit whose added text is under the
cap but whose resulting content is over it is refused by the server, not the
client, because the client does not read the file (§ 9.1 BUG-4, closed under
K-99; SRV-3).

**I-3 (never raises):** `execute` returns a string for every input, of any
type, and never raises to its caller. Input of the wrong shape or type (a
non-object input, a non-string `command` or path, a non-integer or boolean
`insert_line`, a `view_range` that is neither a string nor a list, an
argument that cannot be encoded as JSON) comes back as text starting
`Error:`, with no network call. Every other failure the client detects
itself (an unknown command, a refused path, an over-cap `create`, `str_replace`
or `insert`, a lone surrogate in `file_text`, `new_str` or `insert_text`, a transport
failure) also comes back as text starting `Error:`. Server replies come back
as B-4 describes.

**I-4 (no state):** The handler holds only its base URL. A command that passes
local checks attempts one independent HTTP request; nothing is cached between calls.

**I-5 (stdlib only):** The runtime path imports only the Python standard
library. `anthropic` is optional and only gates the SDK subclass.

**I-6 (withdraw, not erase):** No command hard-erases content. `delete`,
`str_replace`, `insert` and `rename` withdraw the drawer they replace or
remove; withdrawal is reversible and audited. Guaranteed by the daemon.
A withdrawn drawer is restored through the daemon's `moot_update_memory` tool
with `mutation=revive` (R-88); this package has no restore command.

**I-7 (model writes are marked for audit):** Every drawer written through
this tool lands unconfirmed, with provenance channel `McpAgent` and source
type `Imported`, in both ports (R-144). This is a marking invariant, not
automatic quarantine or a new detector. The audit path through ARIA is:

1. Find with `moot_memory_search`, `wing=memories`, `filter=unconfirmed`.
2. Review through the lenses or by reading.
3. Quarantine with `moot_withdraw_memory`.
4. Flag without removing with `moot_update_memory`, `mutation=contest`.
5. Restore with `moot_update_memory`, `mutation=revive` (R-88).

The server tests cover the find step and provenance marks (§ 7; § 9.1 BUG-5,
closed).

**I-8 (sensitivity tier):** `create` files at `normal`, with or without a
live grant (R-378); edits keep the source drawer's tier; only drawers at
`elevated` or below are visible to this tool without a grant. Guaranteed by the daemon;
see `ARIA_MCP_SPEC.md` § 12.4 and `ARIA_MCP_INTERFACE.md`.

## § 5: Behavioral contracts

**B-1 (command set):** The client accepts exactly the six
`memory_20250818` commands: `view`, `create`, `str_replace`, `insert`,
`delete`, `rename`. Any other string `command` returns
`Error: unknown command <command>` without a network call; a non-string
`command` is refused as described in I-3.

**B-2 (argument fidelity):** For an accepted command whose path passes I-1,
the client forwards every argument the caller supplied, as the per-command
table in INTERFACE § 3.2 defines it, unchanged in meaning. A key the caller
left out is omitted from the forwarded arguments; the client supplies no
default of its own, so the server's missing-parameter refusal applies where
the server requires the parameter. An absent `new_str` is omitted, and the
server treats it as `""`, so `str_replace` deletes `old_str`. `view_range` on
`view` is forwarded whenever the caller supplies it. The server accepts it as
a `"start,end"` string or a `[start, end]` integer pair, with `-1` as end
meaning end of file. Both ports' schemas declare the string and array
forms (ARIA_MCP 6.1.0; § 9.2 SRV-5 closed).

**B-3 (estate mapping):** The daemon maps each command as follows. The
client relies on and presents this mapping; it does not implement it.

| Command | Estate effect |
|---|---|
| `view` on `/memories` or a folder | Lists the live drawers in wing `memories`; the room is the path under `/memories` |
| `view` on a file | The drawer's content with line numbers, honouring `view_range`. A file over 999,999 lines is refused |
| `create` | Captures an unconfirmed drawer with agent provenance in wing `memories` (I-7). Refused if the path exists or the text is over the cap (I-2) |
| `str_replace` | Supersede: captures the edited content and withdraws the old drawer, recording the lineage from old to new. See § 9.1 BUG-6 (R-150 item 5) |
| `insert` | Supersede: captures the content with the insertion applied and withdraws the old drawer, with lineage as for `str_replace` |
| `delete` | Soft withdrawal of the drawer, or of every drawer under a folder. Deleting `/memories` itself is refused |
| `rename` | Captures the content at the new location and withdraws the old drawer |

The server enforces I-2 on `create`, `str_replace` and `insert` before
capture. The lineage promise in the edit rows remains open under BUG-6
(R-150 item 5); ARIA_MCP 6.1.0 does not close it.

**B-4 (result text):** The client reads text only from `result.content[0]`
when that entry is a dict with a string `text`; it does not check a type tag
or scan later entries. Otherwise it uses the dict repr of the whole reply.
Both servers send exactly one text block. The client returns successful server reply text
unchanged. Under R-143 (ARIA_MCP 6.1.0), every
refusal made by the memory runner returns `isError: true` in both ports;
successes, including directory listings, return `isError: false`. This
covers missing arguments, unknown commands, size caps, missing paths,
no-match and multiple-match replacements, existing paths and destinations,
root delete or rename, out-of-range `insert_line`, the 999,999-line limit,
and the disabled tool. The path guard remains a JSON-RPC invalid-params
error, not a runner result.

A result with `isError: true` gets `Error: ` prepended unless its text already
starts with `Error:`. Thus missing-path `view`, line-limit, no-match and
multiple-match refusals gain the prefix; both ports' `str_replace`
missing-path text already starts with it. The shared size-cap text is
`Error: File content exceeds maximum size of 102400 bytes`. A JSON-RPC
`error` object becomes `Error: <message>`. The client's own refusals
(B-1, I-1, I-2, I-3 and transport failure) always start `Error:`.

For compatibility with daemons before ARIA_MCP 6.1.0, a reply sent as an
ordinary result (`isError: false`, or the flag absent) passes through
unchanged, whether or not its text begins `Error:`. The client does not
infer failure from ordinary result text.

**B-5 (transport):** A command that passes local checks attempts one HTTP `POST` of a JSON-RPC 2.0
`tools/call` request naming the tool `memory`, sent to the base URL with
`Content-Type: application/json` and `Origin: http://127.0.0.1` (the
daemon's loopback Origin guard), with a 30-second timeout.

**B-6 (estate selection):** The client does not send the server's
`estateID` argument. Requests reaching the daemon target its default estate. A
caller who needs another estate runs a daemon serving that estate as its
default. This is a declared exclusion, not a deviation.

**B-7 (opt-in server tool):** The daemon's `memory` tool is opt-in. Until
the operator runs `mootx01 enable memory-tool`, the daemon refuses every
command with `isError: true` and `memory tool is disabled; run ...`, and
the client returns `Error: memory tool is disabled; run ...` (B-4).

**B-8 (SDK subclass):** When `anthropic` imports and provides
`anthropic.tools.BetaAbstractMemoryTool`, the package also offers an SDK
subclass whose six methods build the same argument dictionaries and delegate
to the handler. Its `call` passes raw SDK tool input to the handler, and its
`execute` builds the arguments from an SDK command object and delegates to the
handler, so the two surfaces behave identically, including refusals. When `anthropic` is
not installed (a `ModuleNotFoundError` whose `name` is `anthropic`), the
package still imports, the handler still works, the subclass is absent, and
the export list does not name it. No other import failure is absorbed. An
installed `anthropic` that lacks `anthropic.tools.BetaAbstractMemoryTool`
makes `import moot_memory` raise `ImportError`. The export list names
`MootMemoryTool` only when it is defined.

## § 6: Error model (conceptual)

Nothing is raised to the caller (I-3). Refusals the client makes itself are
strings starting `Error:`. With ARIA_MCP 6.1.0, every memory-runner refusal
is a server failure (`isError: true`) in both ports, so the client returns
text starting `Error:` (R-143, B-4). For daemons before ARIA_MCP 6.1.0,
ordinary result text still passes through unchanged, including refusals;
the client does not infer an error from their wording.

| Category | Trigger | Returned as | Recovery posture |
|---|---|---|---|
| Unknown command | `command` not one of the six, or absent (the name is then empty) | `Error: unknown command <command>` (client) | Surface to the model; do not retry |
| Wrong-typed input | A non-object input, a non-string `command` or path, a non-integer or boolean `insert_line`, a `view_range` that is neither string nor list, or an argument that cannot be encoded as JSON | `Error: ...` (client, no request sent) | Surface; the caller corrects the call |
| Path refused | I-1 check fails on any path argument | `Error: ...` (client) | Surface; the model chooses a valid path |
| Size refused or unencodable | `create` `file_text`, `str_replace` `new_str` or `insert` `insert_text` over the cap in UTF-8 bytes (I-2), or a lone surrogate in one of them | `Error: ...` (client, no request sent) | Surface; the model writes smaller text |
| Server failure | Daemon answers `isError: true` in both ports: every memory-runner refusal listed in B-4, including the shared size-cap refusal on `create`, `str_replace` and `insert`; also a frozen serve refusing any command but `view` (Swift `ToolDispatcher+Dispatch.swift` with `ToolMutationInventory.swift`, Rust `dispatcher/dispatcher_tools_call.rs` with `tool_mutation_inventory.rs`) | A string starting `Error:`; no second prefix when already present (B-4) | Surface; correct the request or retry only after the cause changes (for example enabling the tool) |
| Server JSON-RPC error | Daemon answers a JSON-RPC `error` object, for example invalid params from the path guard (Swift `validateMemPath`, Rust `validate_path`) | `Error: <message>` (B-4) | Surface; correct the request or resolve the underlying failure |
| Transport failure | Connection refused, timeout, HTTP error, dropped reply, malformed body | `Error: MCP call failed: ...` (client) | Retry when the daemon is reachable |

## § 7: Conformance requirements

**C-1:** `execute` on `/memories/../../etc/passwd`, `/memories/%2e%2e/x`,
`/etc/passwd` and an unknown command returns a string containing `Error`
with no network call. (Always run; no daemon needed.)

**C-2:** `TestCreateSizeCap` checks that create over the cap is refused by
the client before any request (I-2). The server's command texts are pinned by
AriaMcpKit's tests (R-338), including Swift `refusal: create of a path that
already exists is an isError text result` in
`packages/kits/AriaMcpKit/Tests/AriaMCPTests/MemoryToolAdapterDefectsTests+RunnerRefusals.swift`
and Rust `view_root_lists_files` (`command_view_create.rs`) through
`rename_moves_content_to_new_path` (`command_delete_rename.rs`) in
`packages/kits/AriaMcpKit/rust/tests/memory_adapter_tests/`.

**C-3 and C-4:** Withdrawn in 3.0.0 under R-338. The find step is covered by
Swift `memory writes are searchable after drain: create, str_replace, insert,
rename (pin)` (Swift `MemoryToolAdapterDefectsTests+FiledDrawers.swift`) and Rust
`memory_tool_drawers_are_searchable_after_drain` (`memory_adapter_tests/search_after_drain.rs`).
The marks are covered by Swift `create files the drawer unconfirmed, as mcpAgent, from an
imported source (pin)` (`MemoryToolAdapterDefectsTests+FiledDrawers.swift`) and Rust
`create_stores_provenance` (`memory_adapter_tests/create_provenance.rs`).

The test files and the `make` entry point are named in INTERFACE § 5.

## § 8: Out of scope

- The server `memory` tool, its projection, dispatch, frozen-serve posture
  and grant ceiling → `ARIA_MCP_SPEC.md`, `ARIA_MCP_INTERFACE.md`.
- Enabling the tool (`mootx01 enable memory-tool`) → the `mootx01` CLI.
- Estate selection by argument → excluded by B-6.
- Reading drawers filed restricted or secret → grant-aware tools such as
  `moot_memory_get` (`ARIA_MCP_INTERFACE.md`).

## § 9: Open questions

### § 9.1 Known deviations: client (this package)

Open items fall short of the promise above; the promise stands. The
BUG-5 entry records the closed R-144 gate; earlier client fixes are in the changelog.

- **BUG-4 — CLOSED** (I-2, I-3; tracker K-99). The client checked the 100 KB
  cap on `create` only, and the codec refusal for a lone surrogate was also
  create-only, so `str_replace` and `insert` reached the daemon unchecked. The
  client now refuses, before any network call, a `create` `file_text`, a
  `str_replace` `new_str` or an `insert` `insert_text` whose UTF-8 byte length
  is over 102,400, with `Error: File content exceeds maximum size of 102400
  bytes`. One shared helper in `apps/moot-memory-adapter/moot_memory/moot_memory.py`
  does the check for all three. A lone surrogate in any of the three texts is
  refused with the codec error (`Error: 'utf-8' codec can't encode ...`), with
  no request sent. Tests in `apps/moot-memory-adapter/tests/test_client_contract.py`:
  `TestRefusedWithoutRequest` (`test_str_replace_new_str_over_cap_refused`,
  `test_insert_insert_text_over_cap_refused`,
  `test_str_replace_multibyte_over_cap_in_bytes_refused`,
  `test_insert_multibyte_over_cap_in_bytes_refused`,
  `test_create_lone_surrogate_refused`, `test_str_replace_lone_surrogate_refused`,
  `test_insert_lone_surrogate_refused`) and `TestArgumentForwarding`
  (`test_str_replace_new_str_at_cap_forwarded`,
  `test_insert_insert_text_at_cap_forwarded`) pin the refusals and the
  at-cap forwarding.

  The refusal is never wrong. The server caps the resulting content, and the
  resulting content is never smaller than the text the edit adds: for
  `str_replace` it is the content minus `old_str` plus `new_str`, and `old_str`
  is inside the content; for `insert` it is the content plus the inserted text.
  Residual: an edit whose added text is under the cap but whose resulting
  content is over it is refused by the server with the same text (SRV-3, closed
  in both ports). The client cannot measure that without reading the file.
  Error precedence: for an over-cap edit the client's size text comes first,
  even where the server would have refused for another reason (missing file,
  non-unique `old_str`).
- **BUG-5 — CLOSED** (I-7, C-3; R-144; tracker K-98). The cause was server-side: the Rust memory-tool write paths (`create`, `str_replace`, `insert`, `rename`) filed the drawer in a mode that skipped the corpus ingest, so `moot_memory_search` could not find it. The server marking landed in
  ARIA_MCP 6.1.0: Rust `new_frame` sets `McpAgent` and `Imported`
  (`packages/kits/AriaMcpKit/rust/src/memory_adapter/new_frame.rs`), matching
  Swift's capture frames (`memFrame` in `ToolDispatcher+MemoryToolStore.swift`). Confirmation remains the unconfirmed frame default;
  the server's paired create tests assert all three marks. AriaMcpKit
  (ARIA_MCP 6.1.1) files all four Rust write paths with `WriteMode::Regular`, the
  mode Swift uses, and the paired tests
  `memoryToolDrawersAreSearchableAfterDrain` /
  `memory_tool_drawers_are_searchable_after_drain` prove each drawer is searchable
  after the drain. The client test was the gate that passed on 2026-10-20;
  the find step is now covered by the AriaMcpKit tests named in § 7 (R-338).
  I-7 describes the marking and manual audit path,
  not automatic quarantine.

  The gate passed. On 2026-10-20 the test ran against a scratch daemon built from
  a revision at or after ARIA_MCP 6.1.1 (own port, own database, no embedding model, so
  recall was lexical-only) and passed; the whole suite (53 tests, end-to-end classes
  included) passed against the same daemon. The earlier run on a build of ARIA_MCP 6.1.0
  had failed with an empty search result. Because the daemon ingests a regular-mode
  write after the write returns, the test polled the search for a bounded time
  before failing (30 s, every 0.5 s); a search error or a lesson still missing at
  the bound failed it.
- **BUG-6** (B-3 lineage; R-150 item 5): `str_replace`, `insert` and `rename` capture the
  new content and withdraw the old drawer with a free-text reason only; no
  lineage link from old to new is recorded (Swift `memoryStrReplace` and
  `memoryInsert` in `ToolDispatcher+MemoryWriteCommands.swift`, `memoryRename` in
  `ToolDispatcher+MemoryPathCommands.swift`; Rust `memory_str_replace`, `memory_insert`,
  and `memory_rename` in `memory_adapter/`, one file each).

### § 9.2 Known deviations: server (aria-mcp)

The server `memory` tool is owned by aria-mcp. All seven items below are
**closed by ARIA_MCP 6.1.0**; these records name the delivered
fixes, not open work for this Python package. BUG-6 (R-150 item 5) remains open separately.
Server source anchors below refer to the Swift `ToolDispatcher+Memory*.swift`
files in `packages/kits/AriaMcpKit/Sources/AriaMCP/` and the Rust module
`packages/kits/AriaMcpKit/rust/src/memory_adapter/`, one function per file,
unless qualified.

- **SRV-1 — CLOSED** (I-1). Both ports enforce the `/memories` segment
  boundary and reject hidden/dot-prefixed segments for `path`, `old_path`
  and `new_path`. The guard returns JSON-RPC invalid params (`-32602`),
  including `Hidden path components not allowed: <path>` (Swift
  `validateMemPath` in `ToolDispatcher+MemoryToolArguments.swift`; Rust `validate_path` in `validate_path.rs`).
- **SRV-2 — CLOSED** (B-4; R-143). Size-cap refusals in both ports use
  `errorResult` / `error_result`, so `isError` is **true** in both, with the
  identical text `Error: File content exceeds maximum size of 102400 bytes`.
  Swift checks `create`, `str_replace` and `insert` in `memoryCreate`,
  `memoryStrReplace` and `memoryInsert` (`ToolDispatcher+MemoryWriteCommands.swift`);
  Rust uses `SIZE_CAP_REFUSAL` (`content_limits.rs`) in `memory_create`,
  `memory_str_replace` and `memory_insert`, one file each. The helpers set
  the error flag in Swift `errorResult` (`ToolDispatcher+TextResults.swift`) and Rust
  `error_result` (`rust/src/dispatch/error_result.rs`).
- **SRV-3 — CLOSED** (I-2). Both ports enforce the 102,400-byte cap on
  `create`, `str_replace` and `insert` before capture, at the SRV-2 sites.
  The constants are Swift `maxFileSize` (`MemoryToolAdapter.swift:20`) and Rust
  `SIZE_CAP_REFUSAL` (`memory_adapter/content_limits.rs:9`). The client's matching preflight is BUG-4, closed
  under K-99 for the bytes it can see (§ 9.1).
- **SRV-4 — CLOSED** (B-2). Swift parses both range forms in
  `parseViewRange` (`ToolDispatcher+MemoryViewRange.swift`) and guards the slice in
  `memoryView` (`ToolDispatcher+MemoryViewCommand.swift`); Rust uses `parse_view_range`
  and `view_range_span` from `memory_view` (`memory_view.rs`). A two-element range containing a non-integer
  is refused in both ports with
  ``Error: Invalid `view_range` parameter: elements must be integers``.
  `[1, -5]` and `[3, 2]` produce an empty view; a start past the line count
  or more than one past the effective end leaves the whole file selected.
- **SRV-5 — CLOSED** (documentation and schema). ARIA_MCP_INTERFACE 6.1.0
  § 4.2's `memory_20250818` paragraph documents the per-command arguments,
  size cap, path rule, range forms, 999,999-line refusal and withdraw reasons.
  Both schemas declare string-or-array `view_range` with integer array
  elements (Swift `ToolProjection+MemoryTool.swift`; Rust `rust/src/dispatcher/memory_tool_schema.rs`).
- **SRV-6 — CLOSED** (B-4; R-143). Unknown-command refusals use
  `isError: true` in both ports (Swift `runMemoryTool` in
  `ToolDispatcher+RunMemoryTool.swift`; Rust `dispatch_memory` in `dispatch_memory.rs`). The client continues to refuse unknown
  commands without sending a request (B-1).
- **SRV-7 — CLOSED** (B-3, I-6). Every withdraw in both ports reports a
  failure as an `isError: true` reply with the fixed text
  `Error: storage failure while withdrawing <path>`, so a failed withdraw
  reaches the client as a failure rather than success. Rust routes all five
  sites (`memory_str_replace`, `memory_insert`, `memory_delete` twice and
  `memory_rename`) through `withdraw_drawer` (`withdraw_drawer.rs`); Swift routes the
  same sites through `memWithdraw` (`ToolDispatcher+MemoryToolStore.swift`), which throws
  `MemoryToolStorageFailure`. The protocol
  shape was ruled by R-159 row 8 and landed with the memory-tool port-parity
  change in AriaMcpKit. This error-propagation fix does not deliver the
  lineage cascade tracked by BUG-6 (R-150 item 5).

### § 9.3 Package version and daemon compatibility

- **Version alignment (R-146).** This SPEC and its INTERFACE are version
  **3.1.0** and describe package **1.0.26**, as declared in `pyproject.toml`.
  The package carries its own semantic version, independent of this document
  pair and the 1.1.x product line. Its `Documentation` URL targets the CE
  **`stable/1.1.x`** branch, as confirmed in the CE backport record.
- **Daemon floor (R-145).** The client requires CE daemon **v1.0.34+** with
  the memory tool enabled. The CE backport record identifies CE **cec028ebc** (the
  backport of **2043f7298**) as the memory-tool support first released in
  v1.0.34; v1.0.33 lacks it. R-143 does not raise this floor:
  the client still passes through ordinary refusal text from daemons before
  ARIA_MCP 6.1.0 (B-4).

---
