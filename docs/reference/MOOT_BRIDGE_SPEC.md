---
title: moot-bridge Specification
version: 0.6.4
status: active
date: 2026-12-16
description: Behavioural contract of moot-bridge, the optional stdio MCP multiplexer that serves an AI client from one of two memory backends and mirrors classified writes into the other.
spec_type: protocol
authors: MOOTx01 maintainers
relates_to:
  - docs/reference/MOOT_BRIDGE_INTERFACE.md
  - docs/reference/ARIA_MCP_SPEC.md
---

# moot-bridge Specification

Source of truth: `apps/moot-bridge/Sources/moot-bridge/*.swift` (Swift port)
and `apps/moot-bridge/rust/src/*.rs` (Rust port). This document describes the
code at package version 0.1.0. Where a published document states a
behaviour the code does not have, the statement is kept and marked
**not implemented (see BUG-n)**; the BUG list is in § 9.2. Where the two ports
differ, the difference is listed in the divergence table of
`MOOT_BRIDGE_INTERFACE.md` § 7 and is not resolved here. A statement below that
holds for one port only says so where it is made; the precision of client ids in
bridge-built replies (B-7, BUG-3) is such a case.

## § 1: What this package is

`moot-bridge` is an optional stdio MCP server that sits between one AI client
and exactly two memory backends. The client launches one bridge process as its
memory MCP server. The bridge launches both configured backends as child
processes, serves every request from the current **primary**, mirrors
**classified writes** into the **secondary**, and lets the client switch the
primary mid-session with a bridge-owned tool. It exists for migrations,
comparison periods, and deliberate dual-backend operation.

This package is an **app**, not a kit: two complete executables (Swift and
Rust), each a self-contained program with no FFI in either direction. It is
not part of the standard install and is not a release asset: it is shared
between editions as source only, and is not built into installers or release
assets.

## § 2: Scope

This specification defines:

- frame classification at the client boundary and bounded client / backend reads;
- routing of requests and notifications to the two backends;
- the `tools/list` splice of the two bridge-owned tools;
- write classification and the translation of a mirrored write;
- mirror failure accounting;
- the two bridge-owned tools, `bridge_set_primary` and `bridge_status`;
- the derived-subject rule;
- the in-process latency statistics;
- the stdout / stderr channel rule;
- startup and shutdown.

This specification does NOT define:

- command line, config schema, tool schemas, error text and metric names:
  those live in `MOOT_BRIDGE_INTERFACE.md`;
- the tool surfaces of the backends themselves: for `mootx01 serve`, see
  `ARIA_MCP_SPEC.md`;
- the stats-store schema the Swift port writes into: see `OBSERVERSINK_SPEC.md`.

## § 3: Position in the kit family

```
AI client ──stdio JSON-RPC──▶ moot-bridge ──stdio JSON-RPC──▶ backend A (child process)
                                          └─stdio JSON-RPC──▶ backend B (child process)
```

**Depends on:** no memory kit. The bridge speaks to its backends only as stdio
MCP child processes, so it links neither LocusKit, AriaMcpKit nor the `mootx01`
app. The Swift port depends on the in-repo `IntellectusLib` and `ObserverSink`
for its optional stats-store emission. The Rust port depends on `serde` and
`serde_json` only.

**Consumed by:** an AI client's MCP configuration. No code in the repository
links it. Intended runtime peers include MemPalace (`mempalace-mcp`) and
`mootx01 serve`; this zone's tests use stub backends, not that pair.

The bridge carries two wire rules that match AriaMcpKit: the JSON-RPC envelope
test and the null-id protocol error for a refused frame (B-1).

## § 4: Invariants

**I-1: stdout carries only JSON-RPC replies.** One JSON object per line, each
terminated by `\n`. Usage text, the ready line, rolling and final statistics,
and every diagnostic go to stderr. Each child's stderr is inherited by the
bridge's stderr.

**I-2: a frame the bridge cannot read never reaches a backend.** A forwarded
unreadable frame would make the backend write its own error reply, which the
bridge would never read; every later reply on that pipe would then be paired
with the wrong request. Refusal happens before any backend write (B-1).
Client frames are limited to **4 MiB** of line content. An over-cap frame is
refused with `-32700`, a null id and `client frame exceeds 4 MiB`; its remainder
is discarded through the newline without buffering it, then the session
continues (B-13; S-29).

**I-3: one request at a time per backend.** A backend reply is matched to its
request by order on the pipe. The run loop reads one client line, handles it
completely (including any mirror), and only then reads the next. Neither port
runs backend calls concurrently. Every backend reply, including a mirror or
startup handshake reply, is limited to **16 MiB** of line content. An over-cap
reply is discarded through its newline before the exchange fails, keeping the
next exchange in step. EOF during that discard is a closed-stream transport
failure (B-13).

**I-4: client ids reach the primary unchanged.** The client's request line is
forwarded byte for byte, except that both ports strip trailing `\r` and `\n`
characters first (B-1). The primary's reply line is relayed as received, except for
the `tools/list` splice (B-3) and except that Rust strips every trailing `\r`
and `\n` from each backend reply line before relaying it; Swift keeps a
trailing `\r` (INTERFACE § 7). An over-cap primary reply is discarded and
replaced with a request-id error (B-13). Mirrored writes carry the bridge's own
ids from a counter that starts at 1 (B-5). The startup handshake uses id 0.

A reply the bridge builds or re-serializes (the `tools/list` splice, the
bridge-owned tool replies of B-7 and B-8, and the over-cap primary reply error
of B-13) carries the client's id. Rust keeps that id exactly.
**Swift: not implemented (see BUG-3)**: Swift holds a numeric id as a
double-precision number, so an integer id above 2^53 comes back changed and
`1.0` comes back as `1`.

**I-5: only classified writes are mirrored.** A call is mirrored only when its
tool name equals the primary's `verbMap.write`. Queries, unclassified tools,
bridge-owned tools, and every non-`tools/call` method are never sent to the
secondary.

**I-6: a mirror failure never changes what the client sees.** The client's
reply is the primary's reply whatever happens on the mirror path (B-6).

**I-7: exactly two backends.** The server constructor stops the process on any
other count (`precondition` in `BridgeServer.init`; `assert_eq!` in
`BridgeServer::new`).

**I-8: each port is a complete program.** No FFI in either direction.

## § 5: Behavioral contracts

**B-1: frame classification.** The reader first enforces the 4 MiB client
frame cap (B-13), before UTF-8 or JSON parsing. Every non-empty in-bound client
line is then classified before any backend transport is touched
(`BridgeServer.classifyFrame`, `bridge.rs` `classify_frame`). Carriage returns
at the end of a client line belong to its line ending (ARIA_MCP_INTERFACE § 2.4,
ADR 0092): both ports strip them before the empty check and before forwarding,
and skip a line that is then empty, so a blank `\r\n` line gets no reply.

Both ports refuse a within-cap line that is not UTF-8 with `-32700`, a null id
and `Parse error: client frame is not valid JSON`; no backend sees it, and the
session continues with the next line.

"Valid JSON" is RFC 8259 text as `serde_json` reads it, and both ports read
client frames with that grammar. Swift's `StrictJSONScan` checks the frame's
grammar and then decodes the frame itself, keeping the last value for a repeated
key; Rust parses with `serde_json`. A frame that `serde_json` refuses is refused
by both ports with `-32700`. That covers:

- a trailing comma in an object or an array;
- a leading zero (`01`), a leading `+` (`+1`), a leading `.` (`.5`), a trailing
  `.` (`1.`), a hexadecimal number (`0x1`), an exponent with no digits (`1e`),
  or a lone `-`;
- `NaN`, `Infinity` and `-Infinity`;
- a byte order mark before the value;
- a raw control character inside a string, an invalid escape, or a `\u` escape
  that is an unpaired surrogate;
- a number outside the range of an `f64` (`1e400`, or an integer of 401 digits);
- characters after the value, or a second value after it;
- single-quoted or unquoted keys, and comments;
- nesting deeper than `serde_json`'s recursion limit.

A frame within the byte cap and outside this list is accepted by both ports
when `serde_json` accepts it. Two examples that the agreement vectors pin: a
duplicate member name, where the last value wins, and JSON whitespace around
the value. The frame-rejection
suite of each port asserts the same list and the same expectations (INTERFACE
§ 5).

The boundary of I-2 is the bridge's own parser. A backend is any stdio MCP
server, written in any language with any parser, so the bridge's grammar is not
necessarily the backend's. The bridge refuses every frame in the list above
before any backend sees it. A backend whose parser is stricter than RFC 8259 can
still refuse a frame the bridge accepts. For a request, that backend's error
reply is relayed to the client as the reply. For a notification, the error reply
is never read, and later replies on that pipe pair with the wrong requests. I-2
does not cover this case.

| Line | Disposition | Client sees | Backends see |
|---|---|---|---|
| over 4 MiB, before parsing | reject and discard through LF (or EOF) | `{"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":"client frame exceeds 4 MiB"}}` | nothing |
| not valid JSON | reject | `{"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":"Parse error: client frame is not valid JSON"}}` | nothing |
| valid JSON, but not an object, or `jsonrpc` is not the string `"2.0"`, or `method` is not a string | reject | `{"jsonrpc":"2.0","id":null,"error":{"code":-32600,"message":"Invalid Request: malformed JSON-RPC envelope"}}` | nothing |
| envelope with no `id` member | notification | nothing | both (B-2) |
| envelope with an `id` member (any value, including `null`) | request | one reply | primary, and the secondary only per B-4 |

The replies are shown with their members in reading order; the serialized
member order is each port's serializer's (Rust's `serde_json` map is sorted by
key) and is not part of the contract.

`id` is tested for presence, not for non-null: an explicit `"id": null` is a
request. The envelope test matches AriaMcpKit's `JSONRPCRequest.decode`, so a
refused frame gets the answer a backend would have given, without the
desynchronization of I-2.

**B-2: notification fan-out.** A notification line is written to the primary,
then to the secondary. No reply is awaited and none is sent to the client. A
write that fails is reported: each failed send writes one diagnostics line to
stderr, `[bridge] notification to <backend name> failed: <detail>` (INTERFACE
§ 4), and the run continues. The Swift port also logs the line at error level
through OSLog.

**B-3: `tools/list` splice with fallback.** The request is forwarded to the
primary. If the reply parses as a JSON object whose `result` is an object
holding a `tools` array, the bridge appends the `bridge_set_primary` schema and
then the `bridge_status` schema to that array, re-serializes the reply and
relays it. The re-serialized reply is not byte-identical to the primary's
(member order and number formatting are the serializer's). If the reply has any
other shape, or re-serialization fails, the primary's reply is relayed
unchanged. The secondary is never asked for its tool list.

**B-4: routing and write classification.** For an id-bearing request:

- `tools/call` whose `params.name` is `bridge_set_primary` or `bridge_status`
  is answered by the bridge (B-7, B-8) and touches no backend.
- Any other `tools/call` is forwarded to the primary, and the primary's reply
  is relayed. The tool name is then classified against the **primary's**
  `verbMap`: equal to `write` is a write, equal to `query` is a query,
  anything else is unclassified. Only a write is mirrored (B-5). A missing or
  non-string `params.name` is treated as the empty name.
- Every other method (`initialize`, `ping`, `resources/list`, and so on) is
  forwarded to the primary and the primary's reply is relayed.

Both ports relay the primary's reply to the client before sending the mirror
(Swift `BridgeServer.handleToolCall`; Rust `BridgeServer::handle_tool_call`
and `run_bridge`).

An over-cap primary reply is discarded and replaced with a request-id `-32603`
error; that write is not mirrored (B-13). For an in-bound primary reply, neither
port checks whether the primary accepted the write before mirroring: a write
the primary refused is still mirrored (§ 9.1, Q-3).

A query reply is relayed unparsed. The `contentKey` member of `resultFormat`
describes the shape of a query reply; the bridge never reads it, nor the hit
list (§ 8).

**B-5: mirror translation.** For a classified write, the bridge takes the next
mirror id from its counter (starting at 1, incremented by one per classified
write, whether or not the translation succeeds) and builds a new request:

1. `params.arguments` of the client's call must be an object, else the
   translation fails.
2. The secondary's arguments start as a copy of the **secondary's**
   `constantArgs`, every value a JSON string.
3. The value under the **primary's** `contentArg` is required, else the
   translation fails. It is copied, whatever its JSON type, under the
   **secondary's** `contentArg`.
4. If the secondary has a `subjectArg` and the arguments built so far do not
   already hold that key (a `constantArgs` entry wins): if the client's
   arguments hold a string under that same key, it is carried through
   unchanged; otherwise, if the content value is a string, a derived subject
   (B-9) is set; otherwise no subject is set.
5. The request is
   `{"jsonrpc":"2.0","id":<mirror id>,"method":"tools/call","params":{"name":<secondary verbMap.write>,"arguments":{...}}}`.
   Client arguments other than the content and the subject are not carried.

Client ids and mirror ids never meet on one pipe: client ids go only to the
primary, mirror ids only to the secondary, and id 0 only in the handshake.

A query translation is also defined (`queryArg` remapped onto the secondary's
`queryArg`, tool name the secondary's `query`), but nothing on the live path
calls it, because queries are never mirrored.

**B-6: mirror failure accounting.** Each of the following adds one to
`secondaryFailureCount` and records no mirror latency:

- the translation fails (B-5 steps 1 or 3), in which case nothing is sent;
- the secondary transport fails (write error, its stdout closes, or its reply
  exceeds 16 MiB and is discarded);
- the secondary's reply does not parse as JSON;
- the secondary's reply has an `error` member;
- the secondary's reply has `result.isError` equal to `true`;
- the write confirmation fails (below).

**Write confirmation.** A reply that passes the five checks above proves a
write only if the secondary's own `resultFormat` confirms it. The rule reads the
first `text` item of `result.content` and skips other items. A reply with no text
item fails under either form.

- `mootText`: the text must begin `filed memory ` (exact, lowercase, one space)
  followed by a UUID in 8-4-4-4-12 hex form, either case. Text after the UUID is
  not read.
- `jsonObjects`: the text must parse as one JSON object under the strict RFC 8259
  grammar. With `idKey` set, that object must hold a non-empty string under
  `idKey`. With no `idKey`, the parse alone confirms. `contentKey` is not read.

When none of these applies, the mirror's latency is recorded under
`<secondary name>.tools/call.mirror`. In every case the client's reply is
unaffected. There is no retry and no replay. `bridge_status` (B-8) is unchanged.

**B-7: `bridge_set_primary`.** The argument is `params.arguments.backend`.

- Absent or not a string: a tool result with `isError: true` and the text
  `bridge_set_primary requires a \`backend\` string argument`.
- A string that equals no configured backend name: a tool result with
  `isError: true` naming the configured backends.
- A configured name: the primary becomes the first backend (A before B) with
  that name, and the reply is a tool result with `isError: false` confirming
  the old and new primary. The switch takes effect on the next client line.
  Setting the current primary again is accepted and changes nothing.

All three replies carry the client's id, subject to I-4 (Swift changes a
numeric id it cannot hold exactly; BUG-3). The exact texts are in INTERFACE § 4.

**B-8: `bridge_status`.** Arguments are ignored. The reply is a tool result
with `isError: false` and one text block of lines:

```
primary:   <primary name>
secondary: <secondary name>
backends:  <backendA name>, <backendB name>
stats:     (no traffic yet)
secondary write failures (non-fatal): <count>
```

When at least one latency series exists, the `stats:     (no traffic yet)` line
is replaced by `stats:` followed by one line per series, in label order:
`  <label>: mean <ms, 2 dp> ms  p95 <ms, 2 dp> ms  n=<total count>`.

**B-9: derived subject.** For a content string, the subject is the first line
that is non-empty after trimming whitespace from both ends, cut to its first
**120 Unicode scalars**. If no such line exists (empty or all-blank content),
the subject is `memory`. The cut is on scalars in both ports
(`String.UnicodeScalarView` prefix; `chars().take(120)`), so a grapheme cluster
may be split at the cut. A receiver that limits subjects to 120 grapheme
clusters accepts every derived subject, because 120 scalars never make more
than 120 clusters. What counts as a line break and as trimmable whitespace
differs slightly between the ports (INTERFACE § 7).

**B-10: statistics.** Latency is measured with a monotonic clock around each
backend exchange and recorded, in seconds, only when the exchange succeeds.
Series labels are `<backend name>.<method>` for forwarded requests,
`<backend name>.tools/list`, `<backend name>.tools/call`, and
`<backend name>.tools/call.mirror`. Each series keeps a sliding window of the
4096 most recent samples and a lifetime count. Mean is the arithmetic mean of
the window. p95 is nearest-rank over the window: sort ascending, rank =
ceil(0.95 × n), take the element at max(rank, 1) − 1, clamped to the last
index. An empty series reports 0. Snapshots list series sorted by label.
`secondaryFailureCount` is a lifetime count.

**B-11: startup.** Load and validate the config (fatal on error). For each
backend, A then B, the bridge parses its `command` (INTERFACE § 3), launches the
program, and sends the `initialize` handshake (id 0), reading one reply. A start
fails when the command does not parse, when the program cannot be launched, or
when the handshake fails. The handshake fails when the write to the backend
fails, when its stream closes before a reply, when the reply exceeds 16 MiB,
when the reply line is not a JSON object, when the reply carries an `error`
member, or when it has no `result` member. A failed start stops any backend
already started and the process exits 1 with `moot-bridge error: …` on stderr;
no ready line is written. A handshake failure names the backend:
`backend <name> initialize failed` (INTERFACE § 4). An over-cap reply discarded
through LF gives the full error
`backend <name> initialize failed: backend <name> reply exceeds 16 MiB`.
The initial primary is backend A if `primary` equals A's name, otherwise backend
B.

The Swift port then, before it announces readiness, opens the stats store when
`--stats-store` is given (a failure to open it is fatal: `moot-bridge error: …`,
exit 1, and no ready line) and turns the store's monitoring flag on for the
run. It starts a periodic flush every `--report-interval` seconds (default 30;
INTERFACE § 2) that writes a `[bridge] rolling stats`
block to stderr and, when a store is open, emits the stats-store metrics
(INTERFACE § 6). The Rust port has neither option.

Last, the ready line `[bridge] ready: backends [<A>, <B>], primary=<primary>`
is written to stderr, and the run loop starts.

**B-12: shutdown.** At end of the client's stdin, a final unterminated line is
handled as a frame and the loop ends. The Swift port then emits a final
stats-store snapshot, waits up to 5 seconds for the store to hold every sample
the run emitted (INTERFACE § 6), turns the store's monitoring flag off and
closes the store. On timeout the Swift port writes a diagnostic to stderr and
proceeds. A run without `--stats-store` does not touch the flag. Both
ports then write a `[bridge] final stats` block to stderr and attempt to kill
and wait for each child. Swift closes stdin first, sends SIGKILL if the child
is running, and waits for Foundation's termination handler; it ignores kill
errors. Rust ignores kill and wait errors. A failed kill can leave a wait pending.

**B-13: bounded line reads (S-29).** Both ports enforce named constants of
4 MiB (4,194,304 bytes) for client frames and 16 MiB (16,777,216 bytes) for every
backend reply. Count raw bytes before LF: LF is excluded and CR is included.
An unterminated EOF tail is measured against the same cap. Exactly-cap line
content is allowed, subject to the existing framing and parsing rules
(INTERFACE §§ 4, 7); cap+1 is over. Readers discard an over-cap line through LF
without buffering its remainder.

- Client input: B-1's `-32700` / null-id refusal is sent before any backend
  write; the next line is handled normally. If EOF ends the discard, the
  refusal is still sent and the session ends.
- Primary `tools/list`, backend `tools/call`, and other forwarded requests:
  a fully discarded over-cap reply yields `-32603` with the request's id and
  `backend <name> reply exceeds 16 MiB`; the session continues in step. A write
  with an over-cap primary reply is not mirrored. Swift's bridge-built
  numeric-id limitation (BUG-3) also applies to this error.
- Secondary mirror: a discarded over-cap reply adds one secondary failure and
  no mirror latency; the primary's reply is unchanged (B-6).
- Startup `initialize`: a discarded over-cap reply fails the backend start
  (B-11).

EOF during an over-cap **backend** discard is a closed-stream transport error,
not the recoverable over-cap reply error. Other transport errors retain the
port-specific behaviour of INTERFACE § 7. The caps bound input line content,
not session totals or the post-splice `tools/list` output.

## § 6: Error model (conceptual)

| Category | Trigger | Recovery posture |
|---|---|---|
| Usage | no arguments; `--config` missing | usage or message on stderr, exit 1 (`--help` / `-h` exit 0) |
| Config | unreadable file, invalid JSON, missing required field, unknown `resultFormat.kind`, `primary` naming no backend | fatal at load: `moot-bridge error: …` on stderr, exit 1 |
| Backend start | a backend's command does not parse, the program cannot be launched, or its initialize handshake fails (B-11) | fatal at startup: any backend already started is stopped, then `moot-bridge error: …` on stderr, exit 1 |
| Stats store (Swift) | `--stats-store` names a store that cannot be opened | fatal at startup, before the ready line: `moot-bridge error: …` on stderr, exit 1 |
| Refused frame | B-1 grammar or envelope reject | JSON-RPC protocol error to the client with a null id; session continues |
| Client frame cap | client line exceeds 4 MiB (B-13) | `-32700`, null id, `client frame exceeds 4 MiB`; no backend write; bounded discard through LF, then continue (or end after the refusal if EOF ends the discard) |
| Primary reply cap | primary reply exceeds 16 MiB and is discarded through LF (B-13) | `-32603` with the request's id; continue in step; a write is not mirrored |
| Startup reply cap | initialize reply exceeds 16 MiB (B-11, B-13) | backend start failure; teardown and exit 1 |
| Bridge-owned tool misuse | bad `bridge_set_primary` argument | tool result with `isError: true`; session continues |
| Other primary transport failure | the primary's pipe fails during a request, including EOF during an over-cap drain | ports diverge (INTERFACE § 7): Swift ends the session, exit 1; Rust replies with a null-id `-32000` error and continues |
| Mirror failure | B-6, including an over-cap secondary reply | counted in `secondaryFailureCount`; never surfaced to the client |
| Notification send failure | B-2 | one `[bridge] notification to <backend name> failed: <detail>` line on stderr; the run continues; no client reply |
| Client channel failure | reading the client's stdin or writing its stdout fails | Rust: `read client: …` / `write client: …`, exit 1. Swift writes replies with the non-throwing `FileHandle.write` and sets no SIGPIPE guard on its stdout (the guard covers only the backends' stdin), so a write to a client stdout that has closed ends the process. Swift's behaviour on a stdin read failure is not established here |

## § 7: Conformance requirements

A conforming port satisfies:

**C-1:** I-1 to I-8. Swift does not yet meet I-4 for numeric ids in the
replies it builds (BUG-3), and so not C-3 for B-3, B-7 and B-8 on such ids.

**C-2:** B-1, including all null-id error texts, the 4 MiB client cap and the
presence test on `id`. An over-cap frame is refused before parsing. Within the
cap, a client frame that `serde_json` refuses is refused with `-32700` by both
ports, and the frames listed in B-1 are the agreement set. Both ports skip an
empty line after stripping its trailing carriage returns (B-1).

**C-3:** B-3, B-5, B-6, B-7, B-8 and B-9 on the same inputs give the same
JSON values (member order aside) in both ports.

**C-4:** B-10 gives the same mean, p95 and counts for the same sample sequence.

**C-5:** the config defaults of INTERFACE § 3 apply identically.

**C-6:** B-13's constants and raw-byte boundaries agree in both ports: cap-1
and cap line content is allowed, cap+1 is refused, CR counts and LF does not,
and an EOF tail uses the same bound. Client refusals never reach a backend and
the next valid request is answered. A fully drained over-cap primary reply
produces the request-id `-32603` error without mirroring a write; an over-cap
mirror reply counts one secondary failure without changing the primary reply;
an over-cap initialize reply fails startup. Exact error texts and the existing
numeric-id and EOF divergences are in INTERFACE §§ 4 and 7.

There are no shared conformance vectors for this app. Each port pins the
contract in its own unit and stub-backend suites (INTERFACE § 5).

## § 8: Out of scope

- Merging query results from both backends: reads come from the primary only.
- Parsing a query reply. The bridge relays it unparsed; `resultFormat.contentKey`
  and the hit-list shape are not read (B-4).
- Durable retry, replay or reconciliation of failed mirrors: the operator
  reconciles with backend-native tools.
- Authentication and remote deployment: the bridge is a local transport, not a
  security boundary. The config is executable input (it names the commands to
  run) and is trusted at command-line level.
- Translating any call other than a classified write.
- Shell processing of a backend's `command` string. INTERFACE § 3 defines how
  the string is split into a program and arguments. No shell runs, so there is
  no globbing, expansion, pipe or redirection.
- Concurrency or pipelining of requests (I-3).

## § 9: Open questions

### § 9.1 Questions

- **Q-1: primary transport failure.** Which of the two port behaviours
  (INTERFACE § 7) is the contract?
- **Q-2: client frame and backend reply size — CLOSED (S-29, 2026-10-24).**
  Client frames are limited to 4 MiB and backend replies to 16 MiB, with equal
  named constants in both ports and raw-byte counting before LF. Exactly-cap
  line content is allowed; oversized lines are discarded without buffering
  their remainder. Client refusals use `-32700` / null id; fully drained
  over-cap primary replies use request-id `-32603`, mirror replies count a
  secondary failure, and initialize replies fail startup (B-13). This is a
  MINOR addition: no in-bound frame changes and over-cap behaviour was not
  specified.
- **Q-3: mirroring a refused write.** A write whose in-bound primary reply has
  an error or `isError: true` is still mirrored, so the secondary can hold a
  write the primary does not. Should the mirror be skipped?
- **Q-4: duplicate backend names.** Neither loader rejects
  `backendA.name == backendB.name`. With equal names the initial primary is
  always A and `bridge_set_primary` can never select B.

### § 9.2 BUG list (documented behaviour the code lacks)

- **BUG-3: Swift does not return the client's id exactly in a reply it builds.**
  I-4 states that client ids pass to the primary unchanged and that a reply
  carries the client's id. Swift decodes the client frame into `JSONValue`,
  whose only number case is a `Double` (`JSONValue.swift:23`), and builds the
  bridge-owned tool replies (B-7, B-8), the re-serialized `tools/list` splice
  (B-3), and over-cap primary reply errors (B-13) from that value. A numeric id
  is therefore changed: `9007199254740993` comes back as `9007199254740992`, and
  `1.0` as `1`. The splice also re-serializes every number in the primary's
  reply the same way. Requests passed to the primary untouched, and in-bound
  replies relayed without re-serialization, are not affected. Rust returns
  these ids exactly.
---
