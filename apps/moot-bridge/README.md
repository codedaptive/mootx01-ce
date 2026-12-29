# moot-bridge

`moot-bridge` is an optional stdio MCP multiplexer for exactly two memory
backends. An AI client launches one bridge process; the bridge presents the
primary backend's tool surface, serves reads from that primary, and mirrors
configured writes into the secondary.

It is useful for migrations, comparison periods, and deliberate dual-backend
operation. It is not part of the standard MOOTx01 install and is not shipped as
a release asset.

## Routing contract

| Client traffic | Bridge behavior |
|---|---|
| Client frame over 4 MiB | Reject with `-32700`, null `id`, `client frame exceeds 4 MiB`; forward to neither backend, discard through the newline without buffering the remainder, then continue with the next frame |
| `initialize` and other request methods | Forward to the current primary; backend replies are limited to 16 MiB |
| MCP notifications (valid envelope, no `id`) | Forward best-effort to both backends. A failed send writes `[bridge] notification to <backend> failed: <detail>` to stderr; no reply is sent and the session continues |
| Unreadable frame (not valid JSON) | Reject at the bridge: return `parseError` (`-32700`) with a null `id`; forward to neither backend |
| Valid JSON that is not a JSON-RPC envelope | Reject at the bridge: return `invalidRequest` (`-32600`) with a null `id`; forward to neither backend |
| `tools/list` | Return the primary's tools plus `bridge_set_primary` and `bridge_status` |
| Configured query tool | Call the primary only and return its response |
| Configured write tool | In both ports, relay an in-bound primary response, then attempt to translate and mirror the write to the secondary; primary transport failures skip the mirror |
| Unclassified primary tool | Call the primary only |

The **4 MiB client-frame** and **16 MiB backend-reply** limits count bytes before
LF: LF is excluded, CR is included, and an unterminated EOF tail is measured
against the same cap. Exactly-cap line content is allowed, subject to the
framing and parsing rules in INTERFACE § 4. Both ports discard an oversized
line's remainder without buffering it. A primary reply over 16 MiB becomes a
request-id `-32603` error; a write with that oversized primary reply is not
mirrored. A secondary reply over the cap counts as a mirror failure.

A frame the bridge cannot read is a frame the backends never see. Forwarding one
as a notification would leave the backend's own parse-error response sitting
unread on its stdout, and the next request would read that stale error instead of
its own result: leaving the session skewed by one response until restart.

The bridge does not merge query results from both backends. “Union” means that
classified writes can be maintained in both stores while one selected backend
answers reads.

A secondary write failure is counted and suppressed so it does not change the
primary response already returned to the client. Check `bridge_status`; a
non-zero secondary-failure count means the two stores may have diverged.

## Bridge-owned tools

### `bridge_status`

Reports:

- current primary and secondary;
- configured backend names;
- mean and p95 request latency by backend/operation;
- total samples;
- non-fatal secondary write failures.

### `bridge_set_primary`

```json
{
  "backend": "mootx01"
}
```

The selected backend becomes primary for the next request. Reads and returned
responses come from it; classified writes continue to mirror to both.

## Build

Build through `make` from the repository root. The Rust crate is a member of
the root Cargo workspace, and `make` places every Rust build in one shared
`cargo-target/` directory at the repository root.

Swift:

```sh
make build-one DIR=apps/moot-bridge
apps/moot-bridge/.build/debug/moot-bridge --config bridge-config.json
```

Rust:

```sh
make build-one DIR=apps/moot-bridge/rust
cargo-target/debug/moot-bridge --config bridge-config.json
```

`make build-swift` and `make build-rust` build every package of one port,
this one included. Run the tests with `make test-one DIR=apps/moot-bridge`
(Swift) and `make test-one DIR=apps/moot-bridge/rust` (Rust).

## Command line

```sh
moot-bridge --config <path> [--stats-store <path>] [--report-interval N]
```

| Option | Port | Meaning |
|---|---|---|
| `--config <path>` | Swift and Rust | Required. The JSON configuration described below. |
| `--stats-store <path>` | Swift only | Emit per-backend latency series and the secondary-failure count into the ObserverSink stats store at `<path>`, for moot-mgr. |
| `--report-interval N` | Swift only | Seconds between periodic stats flushes to stderr (and to the stats store when one is open). Must be a finite number above zero whose value in nanoseconds is below 2^64 (about 1.8447e10 seconds) and truncates to at least 1 whole nanosecond. Default 30. Any other value is an error and the bridge exits 1. |

The Rust port accepts `--config` only. It has no stats store and no periodic
flush; its statistics are available through `bridge_status` and the final
stats block it writes to stderr on exit.

## Configure

The JSON configuration names two launch commands, their tool mappings, and the
initial primary. Each `verbMap` must identify the backend's write and query
tools. Optional argument mappings let the bridge translate the primary call
into the secondary backend's vocabulary.

```json
{
  "backendA": {
    "name": "mempalace",
    "command": "mempalace-mcp --palace /path/to/palace",
    "verbMap": {
      "write": "mempalace_add_drawer",
      "query": "mempalace_search",
      "contentArg": "content",
      "queryArg": "query",
      "constantArgs": {
        "wing": "scratch",
        "room": "notes"
      },
      "resultFormat": {
        "kind": "jsonObjects",
        "idKey": "drawer_id",
        "contentKey": "text"
      }
    }
  },
  "backendB": {
    "name": "mootx01",
    "command": "mootx01 serve --db /path/to/estates/bridge",
    "verbMap": {
      "write": "moot_file_memory",
      "query": "moot_memory_search",
      "contentArg": "content",
      "queryArg": "query",
      "subjectArg": "subject",
      "constantArgs": {
        "wing": "scratch",
        "location": "notes"
      },
      "resultFormat": {
        "kind": "mootText"
      }
    }
  },
  "primary": "mempalace"
}
```

Each `command` is split into a program and its arguments with shell-style
quoting: spaces separate words, single or double quotes group them, and a
backslash outside quotes escapes the next character. For example,
`"/Applications/My App/mootx01" serve` runs `mootx01` with the one argument
`serve`. No shell runs, so globbing, variable expansion, pipes and redirection
do not apply. Leading `NAME=value` words set environment variables for that
backend's process only. A command with no program, or whose program begins with
`-` or contains `=`, is a startup error. INTERFACE § 3 gives the full rules.

The secondary's `resultFormat` decides whether a mirrored write counts as stored.
The bridge reads the secondary's write reply in that form: a `mootText` reply's
first text item must begin `filed memory <UUID>`, and a `jsonObjects` reply's
first text item must parse as one JSON object, which with `idKey` set must hold a
non-empty string under that key. A reply that does not confirm the write counts as
a secondary failure. Query replies are relayed as the server sent them, and
`contentKey` is never read. INTERFACE § 3 lists the forms, and SPEC § 5 B-6 gives
the rule.

`primary` must exactly match one backend name. Point the AI client's MCP
configuration at `moot-bridge --config <path>` instead of either backend
directly.

## Operational guidance

1. Confirm both backend commands work independently over stdio.
2. Start the bridge with a configuration file readable only by the intended
   account.
3. Call `bridge_status` after startup and after changing the primary.
4. Monitor secondary failures during a migration or comparison period.
5. Before retiring either backend, reconcile the stores using backend-native
   export or validation tools.

The bridge does not provide durable retry or replay for failed secondary
writes. It reports the gap; the operator owns reconciliation.

## Security boundary

The bridge launches both configured child processes and passes memory content
to both for classified writes. Treat the configuration as executable,
sensitive input:

- use absolute executable and data paths;
- do not accept bridge configuration from an untrusted source;
- avoid embedding secrets in the JSON when environment-specific secret
  injection is available;
- restrict configuration-file permissions;
- remember that the secondary receives every successfully translated write,
  even though it does not answer the read.

The bridge is a local transport component, not an authentication boundary and
not a remote deployment surface.

## Failure behavior

| Failure | Effect |
|---|---|
| Client frame exceeds 4 MiB | `-32700`, null `id`, `client frame exceeds 4 MiB`; never forwarded. Drain through LF and continue; if EOF ends the drain, write the refusal and end the session |
| Primary reply exceeds 16 MiB and is drained through LF | `-32603` with the request's `id`, `backend <name> reply exceeds 16 MiB`; continue with the next exchange in step. A write is not mirrored |
| Secondary mirror reply exceeds 16 MiB | Primary result is preserved; secondary-failure count increases by one; no mirror latency is recorded |
| Startup initialize reply exceeds 16 MiB | Backend start fails with `backend <name> initialize failed: backend <name> reply exceeds 16 MiB`; teardown and exit 1 as below |
| Other primary transport failure during a request, including EOF while draining an oversized backend reply | Swift: the session ends; the bridge writes `moot-bridge error: …` to stderr and exits 1. Rust: the client receives a `-32000` error with a null `id`, and the bridge keeps serving |
| A backend cannot be launched, or fails the startup handshake | The bridge stops any backend it started, writes `moot-bridge error: …` to stderr (for example `backend <name> initialize failed`), and exits 1. No ready line is written |
| A notification cannot be sent to a backend | One `[bridge] notification to <backend> failed: …` line on stderr; the session continues |
| Secondary unavailable during write | Primary result is preserved; failure counter increases |
| Secondary's write reply does not confirm the write (SPEC § 5 B-6) | Primary result is preserved; failure counter increases; no mirror latency is recorded |
| Write cannot be translated | Primary result is preserved; failure counter increases |
| Query tool called | Secondary is not contacted |
| Unknown tool called | Primary handles it; no mirroring |
| Client closes stdin | Bridge attempts to kill (SIGKILL) and wait for each child, then exits; kill errors are ignored, so a failed kill can leave the wait pending (SPEC B-12) |

## Implementation

- Swift: `Sources/moot-bridge`
- Rust: `rust/`
- Core tests: `Tests/moot-bridgeTests/` and `rust/tests/`

## Reference

- [`docs/reference/MOOT_BRIDGE_SPEC.md`](../../docs/reference/MOOT_BRIDGE_SPEC.md):
  the behavioural contract.
- [`docs/reference/MOOT_BRIDGE_INTERFACE.md`](../../docs/reference/MOOT_BRIDGE_INTERFACE.md):
  command line, configuration schema, tool schemas, errors, and the
  differences between the Swift and Rust ports.
