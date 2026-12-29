---
title: moot-bridge Interface
version: 0.6.4
status: active
date: 2026-12-16
description: "Operator and wire surface of moot-bridge in both ports: command line, config schema, bridge-owned tool schemas, error text, stats-store metrics, test entry points, and the Swift/Rust divergences."
spec_type: protocol
authors: MOOTx01 maintainers
languages: [swift, rust]
relates_to:
  - docs/reference/MOOT_BRIDGE_SPEC.md
---

# moot-bridge Interface

This is the surface of `moot-bridge` as the code defines it at package
version 0.1.0.
Behaviour is in `MOOT_BRIDGE_SPEC.md` and is cited here by section ("SPEC
§ 5 B-5"). `moot-bridge` is an app: its public surface is a command line, a
config file and a JSON-RPC wire, so this document leads with those. The
in-code entry points the tests drive are listed in § 9.

The version 0.1.0 is the one both ports carry: `rust/Cargo.toml` `version`
and the `clientInfo.version` both ports send in the startup handshake.

## § 1: Package layout

**Swift:** `apps/moot-bridge/`

- `Package.swift`: manifest. swift-tools 6.2, platform `.macOS("27.0")`, one
  executable product `moot-bridge`, dependencies the in-repo `IntellectusLib`
  and `ObserverSink`.
- `Sources/moot-bridge/`
  - `main.swift`: command line (including the `--report-interval` parser),
    backend startup and handshake, stats-store installation and periodic flush,
    process exit.
  - `BridgeServer.swift`: run loop, frame classification, routing, write
    translation, derived subject, bridge-owned tools and their schemas.
  - `RawMCPBackend.swift`: child-process transport (actor) and the
    `BackendCommand` parser.
  - `Config.swift`: config schema and loader.
  - `BridgeStats.swift`: latency series and failure count (actor), stderr
    rendering.
  - `JSONValue.swift`: loose JSON value, `StrictJSONScan` (checks a client frame
    against the RFC 8259 grammar, then decodes it, keeping the last value for a
    repeated key), and `MCPError`.
- `Tests/moot-bridgeTests/`: Swift Testing suites (§ 5).
- `Tests/Validation/moot-bridgeValidationTests/`: the validation group (§ 5),
  declared only when `GROUP=validation`.

**Rust:** `apps/moot-bridge/rust/`, a member of the repository's root Cargo
workspace.

- `Cargo.toml`: package `moot-bridge` 0.1.0, library `moot_bridge`
  (`src/lib.rs`), binary `moot-bridge` (`src/main.rs`); dependencies `serde`
  and `serde_json` only.
- `src/main.rs`: command line and process exit.
- `src/lib.rs`: `run_bridge`, backend startup and handshake, `BridgeError`.
- `src/bridge.rs`: frame classification, routing, translation, derived
  subject, bridge-owned tools and their schemas.
- `src/backend.rs`: child-process transport (`RawMcpBackend`, `BackendError`)
  and the `BackendCommand` parser.
- `src/config.rs`: config schema and loader (`ConfigError`).
- `src/stats.rs`: latency series and failure count, stderr rendering.
- `tests/`: integration tests (§ 5).

Build and test only through `make` from the repository root:

| Need | Command | Output |
|---|---|---|
| Swift build | `make build-one DIR=apps/moot-bridge` (or `make build-swift` for every package) | `apps/moot-bridge/.build/debug/moot-bridge` |
| Rust build | `make build-one DIR=apps/moot-bridge/rust` (or `make build-rust`) | `cargo-target/debug/moot-bridge` at the repository root |
| Swift tests | `make test-one DIR=apps/moot-bridge` | |
| Rust tests | `make test-one DIR=apps/moot-bridge/rust` | |

## § 2: Command line

| Port | Invocation |
|---|---|
| Swift | `moot-bridge --config <c.json> [--stats-store <stats.sqlite>] [--report-interval N]` |
| Rust | `moot-bridge --config <c.json>` |

| Option | Port | Meaning |
|---|---|---|
| `--config <path>` | both | required; the JSON config of § 3 |
| `--stats-store <path>` | Swift only | open the ObserverSink stats store at `<path>` and emit the metrics of § 6 |
| `--report-interval N` | Swift only | seconds between periodic flushes (stderr rolling stats, plus stats-store emission when a store is open); default `30`; the accepted values are given below |

Each option takes the argument that follows its first occurrence. Unknown
arguments are ignored.

`--report-interval` is parsed by `reportIntervalNanoseconds(_:)` (Swift). An
absent option, or one with no following value, gives 30 seconds. Otherwise the
value must parse as a floating-point number of seconds that is finite and above
zero, whose value in nanoseconds (the seconds times 10^9, as a Double) is below
2^64 (about 1.8447e10 seconds), and that truncates to at least one whole
nanosecond. Any other value ends the run with `moot-bridge error: …` naming
`--report-interval`, and exit 1. Examples: `1` is 1 second, `0.5` is 500 ms,
`1e-9` is 1 ns and `1e10` is accepted; `0`, `-1`, `-inf`, `nan`, `inf`, `abc`, an
empty string, `1e-10` (0.1 ns, which truncates to 0) and `2e10` are rejected.

| Situation | stderr | Exit |
|---|---|---|
| no arguments | usage text | 1 |
| `--help` or `-h` anywhere | usage text | 0 |
| `--config` absent, or last with no value | `moot-bridge error: missing required option --config` | 1 |
| config or startup error | `moot-bridge error: <error>` | 1 |
| client closes stdin | final stats block | 0 |

## § 3: Config schema

JSON, one object.

| Field | Type | Required | Meaning |
|---|---|---|---|
| `backendA` | backend object | yes | the first backend |
| `backendB` | backend object | yes | the second backend |
| `primary` | string | yes | the `name` of the backend that starts as primary; must equal `backendA.name` or `backendB.name`, else `unknownPrimary` |

Backend object:

| Field | Type | Required | Meaning |
|---|---|---|---|
| `name` | string | yes | the backend's name in `primary`, `bridge_set_primary`, `bridge_status` and series labels |
| `command` | string | yes | the stdio launch command; see below |
| `verbMap` | verbMap object | yes | the backend's tool and argument names |

verbMap object:

| Field | Type | Required | Default | Used at runtime |
|---|---|---|---|---|
| `write` | string | yes | | classifies a write when this backend is primary; names the tool a mirror calls when it is secondary |
| `query` | string | yes | | classifies a query (never mirrored) |
| `contentArg` | string | no | `"content"` | the content key read from the primary's call and written into the secondary's |
| `queryArg` | string | no | `"query"` | only by the query translation, which the live path never calls |
| `constantArgs` | object of string to string | no | `{"wing":"bridge","location":"mirror"}` | seeds every mirrored write to this backend; `{}` sends none |
| `subjectArg` | string | no | none | when set, every mirrored write to this backend carries a subject under this key (SPEC § 5 B-5 step 4) |
| `resultFormat` | object | no | `{"kind":"mootText"}` | B-6 write confirmation when this backend is secondary: `kind`, and `idKey` when set; `contentKey` describes query replies, which the bridge relays and never parses |

`resultFormat` forms: `{"kind":"mootText"}`, or
`{"kind":"jsonObjects","contentKey":<string>,"idKey":<string, optional>}`.
Any other `kind` is a load error.

The secondary's write reply is read in its own form (SPEC § 5 B-6). `mootText`
requires the first text item to begin `filed memory <UUID>`. `jsonObjects`
requires that text to parse as one JSON object and, with `idKey` set, to hold a
non-empty string under `idKey`. `contentKey` is not read.

Members not listed are ignored by both ports.

`command` is parsed into a program, its arguments and an optional environment
prefix by the same rules in both ports. No shell runs.

Separators are space, tab, newline and carriage return outside quotes. A run of
separators is one separator, and leading and trailing separators are ignored.
No other character separates tokens.

- Outside quotes a backslash escapes the next character, whatever it is, so
  `a\ b` is the one token `a b`. A backslash at the end of the string is an
  error (`trailing backslash`).
- Inside single quotes every character is literal up to the next single quote.
  There are no escapes.
- Inside double quotes a backslash escapes only `"`, `\`, `$` and backtick. Any
  other backslash is kept together with the character after it.
- An unclosed quote is an error (`unterminated quote`).
- Adjacent quoted and unquoted pieces join into one token: `a"b c"d` is `ab cd`.
  `''` and `""` make an empty token.

Leading tokens whose parsed text has the form `NAME=VALUE`, where NAME matches
`[A-Za-z_][A-Za-z0-9_]*`, are environment assignments. The text is split at the
first `=`, so `K=a=b` sets `K` to `a=b`, and VALUE may be empty. The first token
that is not an assignment is the program. Every later token is an argument,
including later `NAME=VALUE` tokens.

The program must be non-empty, must not begin with `-`, and must not contain
`=`; otherwise the command is an error (`invalid program name`). A command with
no program token, such as an empty string, only separators, or only assignments,
is an error (`empty command`). A parse error fails the start of that backend
(SPEC § 5 B-11).

Launch: Rust runs the program directly with its arguments and sets each
assignment on the child. Swift runs `/usr/bin/env` with the assignments as
`NAME=VALUE` arguments, then the program and its arguments. The program-name rule
guarantees that env(1) does not read the program token as an assignment or an
option.

The child's stdin and stdout are pipes; its stderr is the bridge's stderr.

## § 4: Wire surface

The client channel is newline-delimited JSON-RPC 2.0 on stdin and stdout. Each
backend channel is the same on the child's stdin and stdout.

### Frame and reply limits (S-29)

| Limit | Bytes | Rust (`src/lib.rs`, public `usize`) | Swift (internal static `let`) |
|---|---|---|---|
| Client frame | 4 MiB = 4,194,304 | `CLIENT_FRAME_MAX_BYTES` | `BridgeServer.clientFrameMaxBytes` |
| Backend reply | 16 MiB = 16,777,216 | `BACKEND_REPLY_MAX_BYTES` | `RawMCPBackend.backendReplyMaxBytes` |

Both ports count raw bytes **before LF** (`\n`): LF is excluded, and any CR
(`\r`), including one immediately before LF, is included. An unterminated EOF
tail is measured against the same cap. Exactly-cap line content is allowed;
cap+1 is over. Counting precedes UTF-8 / JSON parsing and any removal of trailing
CR. Existing framing and parsing rules still apply, including the backend EOF
difference in § 7.

A reader that exceeds its cap discards through LF without buffering the
remainder; bytes after that LF belong to the next frame or reply. The caps
bound retained line content, not the aggregate size of a session or an outgoing
`tools/list` reply after its schema splice.

| Over-cap read path | Outcome after discarding through LF |
|---|---|
| Client input, including requests and notifications | One `-32700` error, null id, `client frame exceeds 4 MiB`; neither backend sees the frame; the session continues with the next line |
| Primary `tools/list`, backend `tools/call`, or any other forwarded id-bearing method | One `-32603` error with the request's id, `backend <name> reply exceeds 16 MiB`; the session continues and the next exchange stays in step. An over-cap primary reply to a write is **not mirrored** |
| Secondary reply to a mirrored write | Adds one to `secondaryFailureCount` in `bridge_status`, with no mirror latency; the primary's reply is unchanged |
| Startup `initialize` reply | Backend start failure: `backend <name> initialize failed: backend <name> reply exceeds 16 MiB`; startup teardown and exit 1 as below |

If client EOF ends an over-cap discard, the refusal is still written, then the
session ends. If **backend** EOF ends that discard, the error is instead
`backend <name> closed its stream`, handled as an ordinary transport error
(§ 7), a mirror failure, or a handshake failure according to the path.
`RawMCPBackend.ReplyTooLarge` (Swift) and `BackendError::ReplyTooLarge` (Rust)
distinguish a fully drained oversized reply from other transport errors (§ 8).
The request-id rule for bridge-built errors retains Swift's numeric-id caveat
(§ 7).

| Client frame | Bridge action | SPEC |
|---|---|---|
| over 4 MiB | reply `-32700`, null id, `client frame exceeds 4 MiB`; no backend sees it; discard through LF and continue | § 5 B-1, B-13 |
| not valid JSON | reply `-32700`, null id; no backend sees it | § 5 B-1 |
| valid JSON, not an envelope | reply `-32600`, null id; no backend sees it | § 5 B-1 |
| envelope with no `id` | written to the primary, then the secondary; no reply; a failed send writes a diagnostics line (below) | § 5 B-2 |
| `tools/list` | primary's reply with the two schemas below appended to `result.tools`, or the reply unchanged if its shape is unexpected | § 5 B-3 |
| `tools/call` `bridge_set_primary` | answered by the bridge | § 5 B-7 |
| `tools/call` `bridge_status` | answered by the bridge | § 5 B-8 |
| `tools/call` named in the primary's `verbMap.write` | an in-bound primary reply is relayed before attempting translation and a secondary write with a mirror id; primary transport failures skip mirroring | § 5 B-4, B-5, B-6 |
| any other `tools/call`, any other id-bearing method | primary only; primary's reply | § 5 B-4 |

Protocol errors the bridge writes:

| Code | `message` | id | Port |
|---|---|---|---|
| `-32700` | `client frame exceeds 4 MiB` | `null` | both |
| `-32700` | `Parse error: client frame is not valid JSON` | `null` | both; includes within-cap non-UTF-8 lines, then continues with the next line |
| `-32600` | `Invalid Request: malformed JSON-RPC envelope` | `null` | both |
| `-32603` | `backend <name> reply exceeds 16 MiB` | request's id (numeric-id caveat in § 7) | both; fully drained over-cap primary reply |
| `-32000` | `bridge: primary backend error: <transport error>` | `null` | Rust only; other transport errors (§ 7) |

Startup handshake, sent to each backend with id 0:

```json
{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"moot-bridge","version":"0.1.0"}}}
```

The start of a backend fails when the write of this request fails, when its
stream closes before a reply, when the reply exceeds 16 MiB, when the reply line
is not a JSON object, when the reply has an `error` member, or when it has no
`result` member. A failed start, whether from the command, the launch or the
handshake, stops the backend
processes already started, writes `moot-bridge error: <error>` to stderr, and
exits 1. The handshake failure text is `backend <name> initialize failed`.

### Handshake failure details

The full text of a handshake failure is `backend <name> initialize failed: `
followed by a detail. The reply checks run in the order of the table below, and
the first check that fails gives the detail:

| Check | Detail after the prefix |
|---|---|
| The reply exceeds 16 MiB and is discarded through LF, before JSON checks | `backend <name> reply exceeds 16 MiB` |
| The reply is not valid JSON, or its top level is not an object. A trailing comma is not valid JSON. | `reply is not a JSON object` |
| The object has an `error` member, whatever its value | `error reply: <error value>`, rendered by the rule below |
| The object has no `result` member | `reply has no result member` |

A `result` member counts as present when its key appears at the top level,
whatever its value, so `"result":null` passes the check. An object with both
`error` and `result` fails with the error detail.

A failed write of the request, or a stream that closes before a reply, has no
reply to check. Its detail is the text of that transport error, as § 8 gives it.

**Rendering the `error` value.** The value is the token of the last top-level
member whose key, after JSON escape decoding, is `error`. That member is selected
even when its value is `null` and even when `result` is also present. Members
nested inside other values are not considered. The token is copied from the reply
text and changed in one way: the bytes `0x20`, `0x09`, `0x0a` and `0x0d` are
removed when they lie outside a string literal. Everything else is kept exactly
as written: member order, nested duplicate keys, number spellings such as
`1.2300` and `1E+02`, UTF-8 bytes, escape sequences such as `\u00e9`, and
whitespace inside strings. Nothing is truncated.

This is lexical compaction, not canonicalization. Keys are not sorted, numbers
are not normalized and escapes are not decoded. For the same reply bytes, both
ports give the same detail. Two replies whose error values mean the same but are
spelled differently, such as `1.0` and `1.00`, need not give the same detail.

Examples, with the prefix omitted:

| Reply | Detail |
|---|---|
| `{"jsonrpc":"2.0","id":1,"error":{"message":"refused","code":-32600}}` | `error reply: {"message":"refused","code":-32600}` |
| `{"error":{"ignored":1},"err\u006fr":null,"result":{}}` | `error reply: null` |
| `{ "error" : { "z" : [ 1, { "b" : 2, "a" : 3 } ], "a" : 1, "a" : 2 } }` | `error reply: {"z":[1,{"b":2,"a":3}],"a":1,"a":2}` |

### Diagnostics lines

These go to stderr, in both ports unless marked.

| Condition | Line |
|---|---|
| A send of a client notification to a backend fails (SPEC § 5 B-2) | `[bridge] notification to <backend name> failed: <detail>`, one line per failed send. The run continues and no reply goes to the client. The Swift port also logs the line at error level through OSLog (subsystem `com.mootx01.kit`, category `moot-bridge`) |
| Swift only: at shutdown the store has not held every sample within 5 seconds (§ 6) | one diagnostic line, then shutdown continues |

### `bridge_set_primary` schema

Verbatim from `BridgeServer.bridgeSetPrimaryToolSchema()` and
`BridgeServer::bridge_set_primary_schema()` (identical values):

```json
{
  "name": "bridge_set_primary",
  "description": "Switch which memory backend is PRIMARY (serves reads and returns its response to you). Writes always fan out to BOTH backends regardless. Effective immediately, mid-session.",
  "inputSchema": {
    "type": "object",
    "properties": {
      "backend": {
        "type": "string",
        "description": "The name of the backend to make primary."
      }
    },
    "required": ["backend"]
  }
}
```

The description over-states the mirror: only a classified write is mirrored
(SPEC § 4 I-5). The text is quoted as shipped.

### `bridge_status` schema

Verbatim from `BridgeServer.bridgeStatusToolSchema()` and
`BridgeServer::bridge_status_schema()`:

```json
{
  "name": "bridge_status",
  "description": "Report the current primary backend, a latency summary per series, and the total count of secondary write failures.",
  "inputSchema": {
    "type": "object",
    "properties": {}
  }
}
```

### Bridge-owned tool replies

Every reply is `{"jsonrpc":"2.0","id":<client id>,"result":{"content":[{"type":"text","text":<text>}],"isError":<bool>}}`.

| Case | `isError` | text |
|---|---|---|
| `backend` absent or not a string | `true` | ``bridge_set_primary requires a `backend` string argument`` |
| unknown name | `true` | `bridge_set_primary: unknown backend "<name>" — configured backends are: <A>, <B>` |
| switched | `false` | `primary is now "<new>" (was "<old>"); reads and returned responses now come from "<new>", writes still fan out to both` |
| `bridge_status` | `false` | the block of SPEC § 5 B-8 |

## § 5: Conformance test entry points

```
make test-one DIR=apps/moot-bridge          # Swift
make test-one DIR=apps/moot-bridge/rust     # Rust
make test-one DIR=apps/moot-bridge GROUP=validation   # Swift validation group
```

| Suite | Swift (`apps/moot-bridge/Tests/moot-bridgeTests/`) | Rust (`apps/moot-bridge/rust/`) |
|---|---|---|
| Config, classification, translation, derived subject, stats, schemas | `BridgeUnitTests.swift` | `tests/unit.rs` |
| Frame rejection against stub backends | `BridgeFrameRejectionTests.swift` | `tests/frame_rejection.rs` |
| Client CR handling (B-1, B-12): CR-only lines, CRLF frames, unterminated tails | `BridgeFrameCRTests.swift` | `tests/frame_cr.rs` |
| Shared stub-backend rig for the frame-rejection and frame-CR tests | `StubRig.swift` | `tests/stub_rig.rs`, `tests/stub_program.rs` |
| Frame/reply limits (B-13, C-6): constants, cap-1 / cap / cap+1, session recovery, mirror failure and handshake failure | `BridgeFrameCapTests.swift` | `tests/frame_cap.rs` |
| Write confirmation of a mirrored write (B-6) | `BridgeWriteConfirmationTests.swift`, `BridgeMirrorConfirmationTests.swift` | `tests/write_confirmation.rs`, `tests/mirror_confirmation.rs` |
| A write to a backend that closed its stdin is a typed error | `BridgeUnitTests.swift:277` (`writeToABackendWithNoReaderIsTyped`) | `src/backend/raw_mcp_backend/raw_mcp_backend_impl/raw_mcp_backend_impl_tests.rs:13` (`write_to_a_backend_with_no_reader_is_typed`) |
| Stop kills and reaps a backend that ignores SIGTERM | `BridgeUnitTests.swift:300` (`stopKillsAndReapsABackendThatIgnoresSIGTERM`) | `tests/mirror_confirmation.rs:384` (`stop_kills_and_reaps_a_backend_that_ignores_sigterm`) |
| Stub session: tool splice, primary switch and errors, mirrored write and status | `BridgeMirrorConfirmationTests.swift:332` (`swappedSessionSplicesToolsReportsStatusAndMirrorsBack`) | `tests/mirror_confirmation.rs:405` (`swapped_session_splices_tools_reports_status_and_mirrors_back`) |

The validation group is the Swift target `moot-bridgeValidationTests`
(`apps/moot-bridge/Tests/Validation/moot-bridgeValidationTests/`). Its test
`regularFileClientFrameOver64MiBStaysUnderTheRSSBound`
(`RegularFileFrameRSSValidationTests.swift`) sends a 64 MiB regular-file client
frame, then one small request, and compares the bridge's maximum resident set
size with a 32 MiB target (B-13). `Package.swift` declares the target only
when `GROUP` is `validation`, so a unit run never compiles it; run it with
the `GROUP=validation` call above. Rust has no validation twin; the unit group keeps the 4 MiB+1 regular-file test in both ports
(`BridgeFrameCapTests.swift:533`, `tests/frame_cap.rs:400`).

## § 6: Stats-store metrics (Swift only)

With `--stats-store <path>`, the Swift port opens the ObserverSink `StatsStore`
at `<path>`, turns its monitoring flag on, installs a `PersistenceStatsSink`
with `dropboxID: "moot-bridge"` into IntellectusLib, and enables reporting. On
each periodic flush and once at shutdown it emits:

| Metric | Value | Tags |
|---|---|---|
| `bridge.latency_ms.mean` | series mean, milliseconds | `series`: the series label |
| `bridge.latency_ms.p95` | series p95, milliseconds | `series`: the series label |
| `bridge.count` | series lifetime sample count | `series`: the series label |
| `bridge.secondary_failures` | `secondaryFailureCount` | none |

The first three are emitted once per series. The Rust port has no stats store;
its statistics are visible only through `bridge_status` and the final stderr
block.

At shutdown, after the final snapshot is emitted, the Swift port waits up to 5
seconds for the store to hold every sample the run emitted: the rows for dropbox
`moot-bridge` must number the count at open plus the samples the run reported.
Then it turns the store's monitoring flag off and closes the store. A run without
`--stats-store` leaves the flag alone.

stderr stats block, both ports: a title line (`[bridge] rolling stats`, Swift
only, or `[bridge] final stats`), then one line per series,
`  <label padded to 30> mean <ms, 8.2> ms   p95 <ms, 8.2> ms   n=<count>`,
then `  secondary write failures (non-fatal, swallowed): <count>` when the count
is above zero.

## § 7: Swift / Rust divergences

Recorded, not resolved. Each is a ruling for the owner. The client frame grammar
and the splitting of `command` are not listed: both ports refuse the same client
frames (SPEC § 5 B-1), parse `command` the same way (§ 3), and attempt to kill
and wait for children on teardown (SPEC § 5 B-12).

| Behaviour | Swift | Rust |
|---|---|---|
| `--stats-store`, `--report-interval`, periodic flush | yes | no |
| Primary transport fails during a request, other than a fully drained over-cap reply | the error leaves `BridgeServer.run`, which awaits `handleClientMessage`. Primary sends catch only `RawMCPBackend.ReplyTooLarge` locally; mirror failures are caught and do not leave the loop. The bridge prints `moot-bridge error: …` and exits 1 from the top-level `catch` around `runBridge` in `main.swift`, ending the session | replies `-32000` with a null id (`transport_error_line`, `BackendError::Message`) and keeps serving |
| Missing backend `name` / `command` | `missingField("backend.name")` / `missingField("backend.command")` | `MissingField("name")` / `MissingField("command")` |
| Other missing members (`backendA`, `backendB`, `verbMap`, `resultFormat.kind`, `contentKey`) | Foundation `DecodingError` (`keyNotFound`) | any serde error whose text contains ``missing field `<x>` `` becomes `MissingField("<x>")`; anything else is `Parse(…)` |
| Unknown `resultFormat.kind` | `missingField("resultFormat.kind=<kind>")` | `Parse(…)` (serde error text) |
| Config unreadable | Foundation error | `Parse("read <path>: …")` |
| Config text strict JSON rejects (for example a trailing comma) | accepted by Foundation's decoder | rejected by serde |
| Numeric client id in a reply the bridge builds (bridge-owned tools or over-cap primary reply errors) or re-serializes (`tools/list` splice) | held as a `Double` (`JSONValue.swift:23`): `9007199254740993` returns as `9007199254740992`, `1.0` as `1` (SPEC § 9.2 BUG-3) | returned exactly |
| Env prefix in `command` | `/usr/bin/env` receives the assignments and runs the program (env(1) semantics) | the bridge sets each assignment on the child; env(1) is not used |
| A program that cannot be found | `/usr/bin/env` is what the bridge launches, so the launch itself succeeds; env(1) reports the failure on stderr, the handshake then fails (§ 4), and the bridge exits 1 | spawn fails: `spawn backend <name>: …`, exit 1 |
| Trailing `\r` / `\n` on a backend reply line | the reply is split on `\n`; a trailing `\r` is kept and relayed | every trailing `\r` and `\n` is stripped (`backend/raw_mcp_backend/raw_mcp_backend_impl.rs:88`) before the reply is relayed; both ports count CR toward the cap first |
| Unterminated backend reply at EOF, within the cap | `backend <name> closed its stream` (`RawMCPBackend.swift:345,356`) | reads the EOF tail as a line (`read_bounded_line.rs:46-52`, `backend/raw_mcp_backend/raw_mcp_backend_impl.rs:86-92`) |
| Writing a reply to a client stdout that has closed | non-throwing `FileHandle.write`, no SIGPIPE guard on stdout: the process ends | `write client: …`, exit 1 |
| Derived subject line split and trim | splits on any `Character.isNewline`; trims `CharacterSet.whitespaces` | `str::lines` (`\n`, `\r\n`); `str::trim` (Unicode whitespace) |
| stderr series label wider than 30 | cut to 30 (`String.padding`) | printed in full |

## § 8: Errors

**Swift** (`Config.swift`, `JSONValue.swift`, `RawMCPBackend.swift`):

```swift
enum ConfigError: Error, Sendable, Equatable, CustomStringConvertible {
    case missingField(String)   // "config: missing required field <path>"
    case unknownPrimary(String) // "config: primary=\"<name>\" names no configured backend"
}
struct MCPError: Error, Sendable, CustomStringConvertible { let description: String }
```

`RawMCPBackend.ReplyTooLarge` is a nested `struct` conforming to `Error`,
`Sendable` and `CustomStringConvertible`, with `backendName: String`. Its
`description` is `backend <name> reply exceeds 16 MiB`. It is thrown only after
an oversized backend reply is discarded through LF; EOF while draining throws
`MCPError` with `backend <name> closed its stream` instead.

`missingField` paths emitted: `verbMap.write`, `verbMap.query`,
`backend.name`, `backend.command`, `primary`, and
`resultFormat.kind=<kind>`. `MCPError` carries transport and usage failures,
for example `backend <name> closed its stream`,
`backend <name> is not reading (it exited or closed its stdin): …`,
`backend <name> initialize failed`, `missing required option --config`, and the
command-parser texts of § 3. Each command-parser text contains one of
`empty command`, `invalid program name`, `unterminated quote` or
`trailing backslash`. A `--report-interval` error contains `--report-interval`.

**Rust** (`config.rs`, `backend.rs`, `lib.rs`):

```rust
pub enum ConfigError {
    MissingField(String),   // "config: missing required field <path>"
    UnknownPrimary(String), // "config: primary=\"<name>\" names no configured backend"
    Parse(String),          // "config: parse error: <detail>"
}
pub enum BackendError {
    Message(String),
    ReplyTooLarge { backend_name: String },
}
pub struct BridgeError(pub String);
```

`MissingField` paths: `verbMap.write`, `verbMap.query`, and the bare serde
member name for anything else (`name`, `command`, `primary`, …).
`BackendError::ReplyTooLarge { backend_name }` displays
`backend <name> reply exceeds 16 MiB` and is returned only after discarding the
oversized reply through LF. `BackendError::Message(String)` carries other
command, process and transport failures, including `backend <name> closed its
stream`, `write to <name>: …`, `read <name>: …`, `spawn backend <name>: …`,
and the command-parser texts of § 3 (each contains one of the phrases listed
there). EOF while draining an oversized reply is a `Message` closed-stream
error. `BridgeError` carries a failed start, including the full cap failure
`backend <name> initialize failed: backend <name> reply exceeds 16 MiB`.

Exit codes, both ports: 0 on `--help` and on a clean end of the client's
stdin; 1 on every error that reaches the top level.

## § 9: In-code entry points

Swift types are module-internal and reached by the tests through
`@testable import moot_bridge`. Rust items are `pub` in the `moot_bridge`
library, except `backend_initialize_message` and `start_backend`, which are private and
which only `run_bridge` calls.

| Concern | Swift | Rust |
|---|---|---|
| Run | `runBridge(_:)`, `BridgeServer.run(clientIn:clientOut:)` | `run_bridge(config, client_in, client_out, diagnostics)`, `BridgeServer::handle_message` |
| Frame classification | `BridgeServer.classifyFrame(_:) -> FrameDisposition` | `BridgeServer::classify_frame(&str) -> FrameDisposition` |
| Call classification | `BridgeServer.classifyCall(toolName:verbMap:) -> BridgeCallType?` | `BridgeServer::classify_call(&str, &VerbMap) -> Option<BridgeCallType>` |
| Translation | `BridgeServer.translateCall(clientParsed:callType:primaryVerbMap:secondaryVerbMap:freshID:) -> Data?` | `BridgeServer::translate_call(Option<&Value>, BridgeCallType, &VerbMap, &VerbMap, i64) -> Option<String>` |
| Mirror reply test | `BridgeServer.isFailedToolResponse(_:) -> Bool` | `BridgeServer::is_failed_tool_response(&str) -> bool` |
| Write confirmation (B-6) | `BridgeServer.confirmsWrite(_:format:) -> Bool`, reply as `Data` | `confirms_write(&Value, &ResultFormat) -> bool` |
| Derived subject | `BridgeServer.derivedSubject(from:)`, `derivedSubjectLimit = 120` | `BridgeServer::derived_subject(&str)`, `DERIVED_SUBJECT_LIMIT = 120` |
| Tool schemas | `bridgeSetPrimaryToolSchema()`, `bridgeStatusToolSchema()` | `bridge_set_primary_schema()`, `bridge_status_schema()` |
| Protocol constants | `parseErrorCode`, `invalidRequestCode`, `setPrimaryToolName`, `statusToolName` | `PARSE_ERROR_CODE`, `INVALID_REQUEST_CODE`, `SET_PRIMARY_TOOL`, `STATUS_TOOL`, `protocol_error_line` |
| Byte-cap constants (§ 4) | `BridgeServer.clientFrameMaxBytes = 4 * 1024 * 1024`, `RawMCPBackend.backendReplyMaxBytes = 16 * 1024 * 1024` | crate-root `CLIENT_FRAME_MAX_BYTES: usize = 4 * 1024 * 1024`, `BACKEND_REPLY_MAX_BYTES: usize = 16 * 1024 * 1024` |
| Config | `BridgeConfig.load(from:)`, `BackendConfig`, `VerbMap`, `ResultFormat` | `BridgeConfig::load`, `BridgeConfig::parse_str`, `BackendConfig`, `VerbMap`, `ResultFormat` |
| Transport | `RawMCPBackend` (`start`, `sendAndReceive`, `sendNotification`, `stop`) | `RawMcpBackend` (`start`, `send_and_receive`, `send_notification`, `stop`) |
| Stats | `BridgeStats` actor (`recordLatency`, `recordSecondaryFailure`, `snapshot`), `BridgeStatsSnapshot.rendered(title:)` | `BridgeStats` (`record_latency`, `record_secondary_failure`, `snapshot`), `BridgeStatsSnapshot::rendered` |
| Startup | `backendInitializeMessage()`, `startBackend(_:)` | `backend_initialize_message`, `start_backend` (private) |
| Command parsing | `BackendCommand.parse(_:) throws -> BackendCommand`, `EnvironmentAssignment` | `BackendCommand::parse(&str) -> Result<BackendCommand, BackendError>`, public as `moot_bridge::backend::BackendCommand` |
| Report interval | `reportIntervalNanoseconds(_:) throws -> UInt64`, takes `String?` (`main.swift`) | none |
| Diagnostics writer | `BridgeServer.init(backends:primaryIndex:stats:diagnostics:)`; `diagnostics` is `@escaping @Sendable (String) -> Void` and defaults to stderr | `run_bridge`'s `diagnostics` writer |

---
