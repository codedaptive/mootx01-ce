# moot-mgr

`moot-mgr` is the local operator console for a resident MOOTx01 installation.
It reads the manager statistics store, serves the loopback dashboard and read
API, runs retention, and exposes a separately gated estate-control plane.

It does not serve MCP memory tools and it does not replace `mootx01 serve`.
The resident MOOTx01 daemon owns the memory estate; `moot-mgr` makes that
resident installation observable and operable.

## What it provides

| Surface | Purpose | Default |
|---|---|---|
| CLI | Status, monitoring switch, and retention | `moot-mgr <command>` |
| Dashboard | Estate state, write activity, topology, and manager health | `http://127.0.0.1:4200/` |
| Read API | Loopback, read-only operational metadata | `http://127.0.0.1:4200/api/*` |
| Control API | Token- and Origin-gated lifecycle operations | `POST /api/control/*` |
| Local control channel | Gated local IPC for administrative commands | Unix domain socket (named pipe on Windows, Rust host) |

The read API reports operational metadata, counts, state, and topology. It
does not return memory bodies.

## Install and start

The normal product installer includes the manager:

```sh
mootx01 install
moot-mgr status
```

Open the dashboard at:

```text
http://127.0.0.1:4200/
```

To omit the manager:

```sh
mootx01 install --no-manager
```

For a source build or foreground diagnostic run:

```sh
cd apps/moot-mgr
swift run moot-mgr serve
```

The Rust twin is under `apps/moot-mgr/rust/`. It builds for Windows, Linux and
macOS and serves the same dashboard.

## CLI reference

| Command | Result |
|---|---|
| `moot-mgr status` | Print manager/store health, totals, estates, and recent activity |
| `moot-mgr monitoring on` | Enable monitoring for consumers of the shared manager store |
| `moot-mgr monitoring off` | Disable monitoring |
| `moot-mgr monitoring status` | Print `ON` or `OFF` |
| `moot-mgr retention run` | Run one retention pass immediately |
| `moot-mgr serve` | Start the dashboard, read API, control plane, and retention loop |
| `moot-mgr help` | Print the live command and environment reference |

## Read API

These endpoints are loopback-only and read-only. The dashboard reads through
them; its writes are the Daemon lane view's panels and the Topology view's
Make default button, which use the gated control verbs below.

| Endpoint | Contents | Rust host |
|---|---|---|
| `GET /api/server` | Process and uptime information | yes |
| `GET /api/estates` | Per-estate operational summaries | yes |
| `GET /api/config` | Effective manager configuration | yes |
| `GET /api/events` | The newest 100 events | yes |
| `GET /api/events?stream=1` | Live event stream (Server-Sent Events) for the dashboard | **not yet** |
| `GET /api/graph` | Node-link topology data | yes |
| `GET /api/lexicon` | ARIA grammar and lattice metadata | yes |
| `GET /api/lattice` | Lattice-address snapshot | yes |
| `GET /api/review` | Recent estate activity summary (estate count, capture count, event feed) | **not yet** |
| `GET /api/perf-health` | Daily performance-health indicator and ingest trend; optional `?estate=<uuid>` | **not yet** |

On the Rust host the live event stream, the review summary and the
performance-health panel are not available yet: the stream request returns the
one-shot event list and the other two return 404.

Other `GET` paths serve the embedded dashboard files (`/`, `/index.html`,
`/app.css`, `/app.js` and the bundled scripts); anything else is 404.
The server validates loopback `Host` values to resist DNS rebinding.

## Administrative control

Administrative writes are not exposed through the unauthenticated read plane.
HTTP control requests require both an accepted Origin and the configured bearer
token. Supported operations include:

- monitoring on/off;
- retention-window updates;
- estate provision, quiesce, and drain;
- connecting to the daemon's manager lane (`lane/setup`, `lane/connect`,
  `lane/status`), which the dashboard's Daemon lane view calls with the control
  token you type. moot-mgr proves the lane password to the daemon without
  sending it, and keeps only keys derived from it, in memory, until it
  stops. A new password needs at least 12
  characters.
  The Rust host does not have these verbs yet.

moot-mgr does not remove estates. The estates it provisions are not
registered in the mootx01 estate catalog, so `mootx01 db delete` cannot remove
them either. The estates directory defaults to `estates/` beside the stats
store, which is `<config>/moot-mgr/estates` when `daemon.stats_store` is at its
default. There they are moved to the Trash, all of them together, by
`mootx01 install` when it reuses or replaces the existing database and by
`mootx01 uninstall --purge`. Reuse is chosen with `--reuse-db`, and it is also
what `--yes` answers when the install prompts, so back the estates directory up
before reinstalling. An estates directory outside `<config>/moot-mgr`, set with
`MOOT_MGR_ESTATES_DIR` or by a `daemon.stats_store` outside
`<config>/moot-mgr`, is not touched by `mootx01 install`. Inside the
configuration directory `mootx01 uninstall --purge` still removes it; outside
it, nothing shipped removes them.

A new SQLite estate follows the encryption choice made for your default estate,
the estate named `default` that `mootx01 install` creates: it is encrypted unless
that estate is plaintext (`mootx01 install --no-encrypt`). Which estate is active
plays no part, so an estate you created plaintext with `mootx01 db create
--no-encrypt` does not make new admin estates plaintext. When there is no estate
named `default`, or moot-mgr cannot read its choice, the new estate is
encrypted. An estate keeps the form it was created with; changing the choice later
does not convert existing estates. moot-mgr never upgrades its estates itself:
any upgrade they need belongs to `mootx01 upgrade`, working through the estates
directory. No such upgrade step exists yet, because no admin estate needs one.
If the default estate is plaintext but an
estate key already exists for the estates directory, the provision is refused and
nothing is created.

All encrypted estates in one estates directory share one key, and a backup of the
estates directory is only useful together with that key:

- **Swift host:** the key is an item in your Keychain, not a file in the
  estates directory. Copying the directory does not copy the key; keep your
  Keychain backed up with it. Removing or trashing the estates directory leaves the
  Keychain item in place.
- **Rust host:** the key is the `db.key` file inside the estates directory, with a
  backup record in `~/.mootx01-key-backup` (the registry on Windows). Back up
  `db.key` together with the estates. A missing `db.key` is restored from that
  record, and moot-mgr says so on stderr.

Do not publish the control token, control socket, or dashboard port outside the
local machine.

## Configuration

The stats-store path is read from `daemon.stats_store` in `<config-dir>/config.json`
(seeded by `mootx01 install`; default `<config-dir>/moot-mgr/stats.sqlite`).
No environment variable overrides the store path.

| Environment variable | Meaning | Default |
|---|---|---|
| `MOOT_MGR_RETENTION_SECONDS` | Retention window | `604800` (7 days) |
| `MOOT_MGR_RETENTION_CADENCE_SECONDS` | Resident retention cadence | `3600` (1 hour) |
| `MOOT_MGR_HTTP_PORT` | Dashboard/read API port. When set, that port exactly; when unset, the first free port from `4200` to `4300` | `4200` |
| `MOOT_MGR_HTTP_MAX_CONNECTIONS` | Concurrent loopback connection cap (1–1024) | `16` |
| `MOOT_MGR_CONTROL_TOKEN` | HTTP control bearer token, at least 16 characters | Installer-managed when installed; the Rust host also reads `control.token` beside the stats store |
| `MOOT_MGR_CONTROL_SOCKET` | Local control-channel path | `control.sock` beside the stats store |
| `MOOT_MGR_ESTATES_DIR` | Estate administration root | `estates/` beside the stats store |
| `ARIA_MCP_API_BASE` | Address of the resident daemon, for the lattice and estate views. The Rust host needs an IP address here (`http://127.0.0.1:4242`, not `http://localhost:4242`) | `http://127.0.0.1:4242`. The Rust host, when the variable is unset or not an `http://host:port` URL, first reads the daemon's bound port from `daemon.port` in the MOOTx01 configuration directory |
| `MOOTX01_ESTATE_CACHE` | Hot row cache for estates the admin plane provisions. `0`, `false`, `off`, `disabled` or `no` turns it off; any other value leaves it on | on |
| `MOOTX01_ESTATE_CACHE_BYTES` | Byte ceiling of that cache; a non-integer value is ignored | `67108864` (64 MiB) |

Invalid non-positive retention values fall back to the documented defaults.
While `serve` runs, the bound port is written to `mgr.port` in the MOOTx01
configuration directory.
`moot-mgr help` prints the command list and the main variables; the table
above is the complete set.

## Resident daemon and direct stdio

`moot-mgr` is most useful with the shared resident daemon because all clients
then contribute to one continuously observable installation. A direct-stdio
client launches a private `mootx01 serve` subprocess; that process does not
automatically provide the same central telemetry or manager lifecycle.

If a direct-stdio process detects an existing resident daemon for the same
estate, MOOTx01 may forward to the resident over localhost. Stop the resident
service when genuinely socket-free operation is required.

## Troubleshooting

| Symptom | Check |
|---|---|
| Dashboard does not open | Run `moot-mgr status`; confirm port `4200` or `MOOT_MGR_HTTP_PORT` |
| No estates appear | Confirm `daemon.stats_store` in `config.json` and `MOOT_MGR_ESTATES_DIR` resolve to the same product data root |
| Monitoring is empty | Run `moot-mgr monitoring status`, then enable it if desired |
| Old samples remain | Run `moot-mgr retention run` and inspect the retention variables |
| Control request is rejected | Confirm loopback Origin and bearer token; do not weaken the read/control separation |
| Repeated HTTP 503 | Inspect connection pressure and `MOOT_MGR_HTTP_MAX_CONNECTIONS` |

## Implementation and contract

- Swift implementation: `Sources/MootManager`
- Swift executable: `Sources/moot-mgr`
- Rust twin: `rust/`
- Dashboard sources: `Sources/MootManager/DashboardAssets/`
- Generated assets: `Sources/MootManager/StaticAssets.swift`
- Detailed contract: [`../../docs/reference/MOOT_MGR_SPEC.md`](../../docs/reference/MOOT_MGR_SPEC.md)
  (behaviour) and
  [`../../docs/reference/MOOT_MGR_INTERFACE.md`](../../docs/reference/MOOT_MGR_INTERFACE.md)
  (symbols, wire surface, and the open Swift/Rust gaps)

The dashboard asset generator and Swift/Rust behavior are covered by the
package tests.

## Security notes

The loopback HTTP server caps simultaneous connections and sheds excess work
with HTTP 503 before request parsing. Accepted connections release their slot
on normal completion, timeout, disconnect, and worker-spawn failure. The
read/control separation, Host validation, Origin validation, bearer token, and
local IPC gate are independent controls; keep all of them intact.
