# MOOTx01 CLI, installer and resident daemon

`mootx01` is the command-line interface. Its `install` command configures MCP clients and the resident service. The Swift package includes the installer core (`MootInstallerCore`) and the resident daemon (`mootx01-daemon`). Both Swift and Rust build `mootai`, a separate worker that runs models locally. See the [ModelRuntimeKit specification](../../docs/reference/MODELRUNTIMEKIT_SPEC.md).

Common CLI commands:

- **`mootx01 install`**: detect the user's installed MCP clients and wire each
  one to the resident daemon; on macOS, register the `moot-mgr` console as a
  launchd background service. `--no-daemon` instead writes direct stdio
  entries. Idempotent: re-running replaces the `mootx01` entry and preserves
  every other key in a client's config.
- **`mootx01 serve`**: a stdio MCP server by default. `--http <port>` or
  `MOOTX01_HTTP_PORT` selects the resident HTTP daemon that owns the
  single-writer estate and runs background maintenance. `--frozen` or
  `MOOTX01_FROZEN=1` serves the estate as a read-only snapshot over stdio:
  no background workers, no recall traces or reward marks, every mutating
  tool refused (the `memory` tool, when enabled, answers `view` only),
  `moot_estate_status` reports `frozen: true`. Benchmarks and
  debugging sessions use it so a served estate never changes under them.
- **`mootx01 redistill [--db <name>] [--dry-run]`**: force-redistill every
  active item of an estate with the active converter and rebuild both recall
  lanes, from the terminal without a server; the same operation as the
  `moot_redistill` MCP tool. `--dry-run` reports how many rows are stale under
  the active converter and writes nothing.
- **`mootx01 proxy --http <url>`**: a stdio↔HTTP bridge for clients whose config
  can't take a raw HTTP URL (Claude Desktop), so they route through the one
  resident daemon and share its single-writer guarantee and telemetry.

Shipped cross-platform: macOS (Apple Silicon), Linux (x86_64 / aarch64), and
Windows (x86_64). For this preview, use the Swift build on macOS 27+ on Apple silicon; the Rust port is under `rust/`.

## Installing

End users should follow the source install path in the full guide:
[`docs/start-here/INSTALLING_MOOTX01.md`](../../docs/start-here/INSTALLING_MOOTX01.md).

Build the `mootx01` CLI from the repository root for your platform.

```bash
# macOS 27+ on Apple silicon
swift build -c release --package-path apps/mootx01 --product mootx01
SWIFT_BIN="$(swift build -c release --package-path apps/mootx01 --show-bin-path)"
export PATH="$SWIFT_BIN:$PATH"

# Linux or Windows
cargo build --locked --release --manifest-path apps/mootx01/rust/Cargo.toml
# Put the Cargo release directory containing mootx01 or mootx01.exe first on PATH for this session.
# Verify that the command resolves to the binary you just built.
mootx01 --version
```

```bash
mootx01 install        # wire it into your MCP clients (interactive)
```

Do not pipe a mutable remote installer into a shell. Use prebuilt binaries only
when they are pinned to a release artifact and authenticated before any installer
code runs.

## Client wiring

`mootx01 install` writes per-client config
(see `Sources/MootInstallerCore/MCPClients.swift` (the table is in `MCPClients+Supported.swift`) and the loopback HTTP contract):

| Client | How it's wired |
|---|---|
| Claude Code, Cursor, Cline, Continue, Codex, and other HTTP-capable clients | local HTTP MCP entry → resident daemon (`http://127.0.0.1:4242`) |
| Claude Desktop | `mootx01 proxy --http` bridge → the same resident daemon |

That is the default shared-resident setup. For a tighter local transport, use:

```bash
mootx01 install --target codex --mode server --no-daemon --vault-off
```

The installer then writes a direct `mootx01 serve` command entry, clears
`MOOTX01_HTTP_PORT`, and does not register the resident service. Stop a
resident installed by an earlier run if the requirement is socket-free MCP
operation; a stdio server otherwise forwards to that live resident to preserve
the single-writer estate.

## Removing it

`sh ./install.sh --uninstall` from an authenticated checkout removes the binaries and `~/.mootx01`. It **leaves
your MCP-client config entries intact**: run `mootx01 uninstall` first if you
want those removed too. It does **not** touch your estate database; your
substrate data is yours, not the installer's to discard.
