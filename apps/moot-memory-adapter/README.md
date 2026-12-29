# MOOTx01 Memory Adapter

Drop-in `/memories` backend with governance for the Anthropic
`memory_20250818` tool.

## What it does

Any Claude 4+ / Fable 5 agent that thinks it is reading and writing
`/memories` files is actually reading and writing **governed MOOTx01
drawers**. Creating a path that already exists is refused. Each write is
filed in the `memories` wing at sensitivity `normal`; a live grant does not raise it (SPEC I-8). Delete, edit
and rename withdraw the old drawer instead of erasing it, so the audit trail
keeps it.

## Confirmation state

Every drawer written through the memory tool lands **unconfirmed**, with
provenance channel **McpAgent** and source type **Imported**, in both ports
(R-144; ARIA_MCP 6.1.0). These marks make an audit possible; they are not
automatic quarantine or a new detector.

Through ARIA, find candidates with `moot_memory_search`, `wing=memories`,
`filter=unconfirmed`; review through the lenses or by reading; quarantine
with `moot_withdraw_memory`. To flag without removing, use
`moot_update_memory` with `mutation=contest`; restore with `mutation=revive`
(R-88). AriaMcpKit tests cover the find step and marks (SPEC § 7; BUG-5,
closed).

## Two surfaces

### 1. MCP tool (built into mootx01)

The mootx01 daemon registers a `memory` tool on its MCP surface. It
implements the `memory_20250818` command set: `view`, `create`,
`str_replace`, `insert`, `delete` and `rename`. The tool is off until you run
`mootx01 enable memory-tool`. After that, Claude Code and Claude Desktop
users connected to mootx01 as an MCP server can use it directly. No adapter
is needed.

### 2. Python SDK handler (this package)

For Messages API users who run the tool-use loop themselves:

```python
from moot_memory import MootMemoryTool
import anthropic

client = anthropic.Anthropic()
memory = MootMemoryTool(base_url="http://127.0.0.1:4242")

runner = client.beta.messages.tool_runner(
    model="claude-opus-4-8",
    max_tokens=1024,
    messages=[{"role": "user", "content": "Remember that Acme prefers email."}],
    tools=[memory],
)
final = runner.until_done()
```

Or standalone without the SDK:

```python
from moot_memory import MootMemoryHandler

handler = MootMemoryHandler(base_url="http://127.0.0.1:4242")
result = handler.execute({"command": "view", "path": "/memories"})
```

## Op mapping

| memory_20250818 | Estate behavior |
|---|---|
| view (dir) | enumerate drawers in wing="memories" |
| view (file) | drawer content with line numbers; `view_range` is honoured |
| create | capture as unconfirmed drawer; refused if the path exists |
| str_replace | supersede: new content, old withdrawn (full lineage promised; open under BUG-6, R-150 item 5) |
| insert | edit: capture the content with the insertion applied, withdraw the old drawer |
| delete | soft withdrawal (never hard-erase from model ops) |
| rename | capture at new location, withdraw old |

A withdrawn drawer can be restored with `moot_update_memory` and
`mutation: "revive"`, given the drawer's `memory_id`. The memory tool's
replies do not include that id, so a restore needs it from another source.

## Security

- **Path guard**: the Python client refuses paths that are empty, contain
  `..` or URL-encoded traversal (`%2e`, `%2f`), are not `/memories` or under
  it, or have a hidden (dot-prefixed) segment. With ARIA_MCP 6.1.0, both daemon
  ports enforce the segment boundary and hidden-segment guard too; direct MCP
  callers are covered by the daemon's guard.
- **Model writes are marked for audit**: unconfirmed with agent provenance;
  find, review, quarantine, contest and restore through ARIA (see Confirmation
  state). There is no automatic quarantine.
- **Deletes are soft withdrawals**: reversible, audit trail preserved. The
  restore path is in the op mapping.
- **Sensitivity**: `create` files at `normal`; a live grant does not raise
  it. `str_replace`, `insert` and `rename` keep the source drawer's tier. Only
  drawers at `elevated` or below are visible to the tool without a grant
  (SPEC I-8).
- **File size cap**: the client refuses, before sending anything, `create`
  `file_text`, `str_replace` `new_str` and `insert` `insert_text` over 100 KB
  (102,400 bytes, UTF-8), and refuses a lone surrogate in any of them. With
  ARIA_MCP 6.1.0, both daemon ports cap the resulting content of `create`,
  `str_replace` and `insert` before capture. An edit whose added text is under
  the cap but whose result is over it is refused by the server (SPEC BUG-4,
  closed under K-99; SRV-3).

## Tests

```bash
# Tests need no daemon.
make test-one DIR=apps/moot-memory-adapter
```

## Requirements

- Running CE mootx01 daemon **v1.0.34+** (R-145; CE cec028ebc, backport of
  2043f7298), with the memory tool enabled by
  `mootx01 enable memory-tool`. Until it is enabled, the client returns
  `Error: memory tool is disabled; run ...`.
- Python 3.10+
- `anthropic>=0.86.0` SDK (optional, for the BetaAbstractMemoryTool subclass). Without it only `MootMemoryHandler` is exported; an installed `anthropic` that lacks `anthropic.tools.BetaAbstractMemoryTool` makes `import moot_memory` raise `ImportError`.
