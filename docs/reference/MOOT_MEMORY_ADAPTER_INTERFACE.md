---
title: moot-memory Adapter Interface
version: 3.1.1
status: active
date: 2026-11-13
description: "Public API surface of moot-memory, the Python client for the daemon's `memory` tool: the signatures, arguments and transport that satisfy MOOT_MEMORY_ADAPTER_SPEC.md."
spec_type: kit
authors: MOOTx01 maintainers
languages: [python]
relates_to:
  - docs/reference/MOOT_MEMORY_ADAPTER_SPEC.md
  - docs/reference/ARIA_MCP_SPEC.md
  - docs/reference/ARIA_MCP_INTERFACE.md
---

# moot-memory Adapter Interface

## § 1: Package layout

This package is Python only. Its server counterparts are the Swift and Rust
`memory` tool in aria-mcp (see SPEC § 3).

**Python:** `apps/moot-memory-adapter/`

- `moot_memory/moot_memory.py`: `MootMemoryHandler`, `MootMemoryTool`, the
  path guard, the reply reader and the HTTP transport
- `moot_memory/__init__.py`: package exports
- `tests/test_memory_adapter.py`: client-side path and size-cap tests
  (unittest, collected by pytest)
- `tests/test_client_contract.py`: daemon-free contract tests, run against a
  canned HTTP stub
- `pyproject.toml`: manifest. Distribution name `moot-memory`, version
  1.0.26 (independently versioned under R-146; this document and the SPEC
  are 3.1.0, see SPEC § 9.3),
  `requires-python >=3.10`, optional extra `anthropic`
  (`anthropic>=0.86.0`)

## § 2: Public types

### Module constants

```python
MEMORIES_ROOT = "/memories"     # the only tree the tool may touch (SPEC I-1)
MAX_FILE_SIZE = 100 * 1024      # 102,400 bytes, UTF-8; checked on create file_text, str_replace new_str and insert insert_text (SPEC I-2, BUG-4 closed; tracker K-99)
```

### `MootMemoryHandler`

The standalone handler. Needs no SDK. Holds only its base URL (SPEC I-4).

```python
class MootMemoryHandler:
    def __init__(self, base_url: str = "http://127.0.0.1:4242") -> None: ...
    def execute(self, input_: Any) -> str: ...
```

`base_url` has any trailing `/` removed and is the URL every request is
posted to.

`execute` accepts any input. A non-dict input returns
`Error: input must be an object`, and a `command` that is not a string
returns `Error: command must be a string` (§ 4). Neither sends a request.

### `MootMemoryTool`

Defined when `from anthropic.tools import BetaAbstractMemoryTool` succeeds
(install `moot-memory[anthropic]`). The import rule is in § 2, Package
exports (SPEC B-8). A drop-in replacement for the SDK's local-filesystem
memory tool.

```python
class MootMemoryTool(BetaAbstractMemoryTool):
    def __init__(self, base_url: str = "http://127.0.0.1:4242") -> None: ...
    def call(self, input: object) -> str: ...
    def execute(self, command: Any) -> str: ...
    def view(self, path: str, view_range: Optional[list[int]] = None) -> str: ...
    def create(self, path: str, file_text: str) -> str: ...
    def str_replace(self, path: str, old_str: str, new_str: Optional[str] = None) -> str: ...
    def insert(self, path: str, insert_line: int, insert_text: str) -> str: ...
    def delete(self, path: str) -> str: ...
    def rename(self, old_path: str, new_path: str) -> str: ...
```

`call` passes the raw tool input directly to `MootMemoryHandler.execute`,
including inputs the handler refuses. The SDK runner calls it with
`tool_use.input`. For direct callers, `execute` builds the § 3.2 dictionary
from the command object's `command`, `path`, `view_range`, `file_text`,
`old_str`, `new_str`, `insert_line`, `insert_text`, `old_path` and `new_path`
attributes, keeping only attributes that exist and are not `None`, then returns
the handler's text. These overrides accommodate SDK dispatch, which otherwise
calls the keyword methods with a single command object.

Each of the six keyword methods builds the argument dictionary of § 3.2 and
returns `MootMemoryHandler.execute(...)`. Two omit a key when it is `None`:

- `view` forwards `view_range` whenever it is not `None`, including an empty
  list. `view_range=None` is not sent.
- `str_replace` omits `new_str` when it is `None`. The server then treats the
  absent key as `""` and deletes `old_str` (SPEC B-2).

### Package exports

```python
from moot_memory import MootMemoryHandler           # always
from moot_memory import MootMemoryTool              # only when it is defined
```

`__all__` always names `MootMemoryHandler`. It names `MootMemoryTool` only
when that class is defined, so `from moot_memory import *` works without
`anthropic` (SPEC B-8).

The import rule (SPEC B-8):

- `anthropic` absent (`ModuleNotFoundError` whose `name` is `"anthropic"`):
  the package imports, the handler works, `MootMemoryTool` is not defined.
- `anthropic` present and `anthropic.tools.BetaAbstractMemoryTool` importable:
  `MootMemoryTool` is defined.
- Any other import failure raises from `import moot_memory`. This includes an
  installed `anthropic` that lacks `anthropic.tools.BetaAbstractMemoryTool`,
  which raises `ImportError`.

`MEMORIES_ROOT` and `MAX_FILE_SIZE` are importable from
`moot_memory.moot_memory`.

## § 3: Public functions

### § 3.1 `MootMemoryHandler.execute(input_) -> str`

Runs one `memory_20250818` command. `input_["command"]` selects the command;
the remaining keys are that command's arguments (§ 3.2). Returns successful
server reply text unchanged; server failures and client-side refusals start
`Error:` (SPEC B-4, § 4). Ordinary result text from daemons before ARIA_MCP
6.1.0 still passes through unchanged, even when it is a refusal. Never raises
(SPEC I-3): an input of the wrong type comes back as text and no request is
sent. Every path argument passes the guard of
SPEC I-1 before any network call.

### § 3.2 Per-command arguments

| Command | Arguments sent to the server | When a key is absent |
|---|---|---|
| `view` | `path`, `view_range` | `path`: refused as `Error: Empty path`, no request. `view_range`: omitted. When supplied it is forwarded unchanged and must be a string or a list (§ 4). Server forms: `"start,end"` or `[start, end]`, `-1` as end meaning end of file. Both schemas declare both forms; range parsing and slicing are guarded (SPEC B-2, § 9.2 SRV-4 and SRV-5 closed in ARIA_MCP 6.1.0) |
| `create` | `path`, `file_text` | `path`: refused. `file_text`: omitted, and the server's missing-parameter refusal applies |
| `str_replace` | `path`, `old_str`, `new_str` | `path`: refused. `old_str`: omitted, and the server's missing-parameter refusal applies. `new_str`: omitted, and the server treats it as `""`, so `old_str` is deleted (the server schema says "Omit to delete old_str.") |
| `insert` | `path`, `insert_line`, `insert_text` | `path`: refused. `insert_line` and `insert_text`: omitted, and the server's missing-parameter refusal applies |
| `delete` | `path` | `path`: refused |
| `rename` | `old_path`, `new_path` | Either path: refused |

Every request also carries `command` with the command name. A listed key
present with the wrong type is refused by the client before any request
(§ 4). Unlisted keys are ignored. Estate effects per command are in SPEC B-3.

**Absent keys (SPEC B-2).** The client forwards only the keys the caller
supplied. It fills no default of its own, so the server's missing-parameter
refusal applies wherever the server requires a parameter. A path that is
absent is the one case the client answers itself, with `Error: Empty path`,
because the path guard cannot validate a path that is not there.

### § 3.3 Transport

| Property | Value |
|---|---|
| Protocol | JSON-RPC 2.0, `"id": 1` |
| Method | `tools/call`, `params.name` = `"memory"`, `params.arguments` = the § 3.2 dictionary |
| HTTP | `POST` to `base_url` |
| Headers | `Content-Type: application/json`, `Origin: http://127.0.0.1` |
| Timeout | 30 seconds |
| Arguments that cannot be encoded as JSON | Refused before any request, as `Error: arguments cannot be encoded as JSON: <exception>` (§ 4) |
| Reply read | `_reply_text`, described below |

**Reply reading (SPEC B-4).** The reply is parsed as JSON and read as follows:

- A JSON-RPC `error` object returns `Error: <message>`. When the object has no
  non-empty string `message`, the text is `Error: ` followed by the `error`
  value.
- A `result` with `isError: true` returns its text, with `Error: ` prepended
  unless the text already starts with `Error:`.
- Text is read only from `result.content[0]` when that entry is a dict
  whose `text` is a string. No type tag is checked and later entries are not
  scanned. Both servers send exactly one text block.
- A `result` with `isError` false or absent returns that text unchanged.
  Under R-143 (ARIA_MCP 6.1.0), memory-runner refusals in both ports use
  `isError: true`; successes use false. This passthrough also preserves
  ordinary refusal text from older daemons.
- Without such a `content[0]` entry, or without a `result` object, the text
  is the dict repr of the whole reply. Otherwise the rest of the reply is not
  rendered, so a deep sibling key does not affect the text.
- A reply that is not a JSON object returns
  `Error: MCP call failed: reply is not a JSON object: <repr>`.
- A reply whose text cannot be rendered, because its nesting is past the
  interpreter's recursion limit, returns
  `Error: MCP call failed: reply is nested too deeply to display`. This applies
  to every reply shape above (SPEC I-3).

**Declared exclusion.** The server's `estateID` argument is never sent.
Requests that reach the daemon target its default estate (SPEC B-6).

## § 4: Errors

There is no exception type. Every refusal the client makes itself is a
returned `str` starting `Error:`, and no request is sent for it. Server
replies are returned as SPEC B-4 and § 6 describe.

| Text | Cause |
|---|---|
| `Error: input must be an object` | `execute` was given something other than a dict |
| `Error: command must be a string` | `command` is present and not a string |
| `Error: unknown command <command>` | `command` is not one of the six, or is absent (the name is then empty) |
| `Error: Path must be a string: <repr of path>` | A path argument is not a string. When the repr is nested past the recursion limit, the text shows `<nested too deeply to display>` instead |
| `Error: Empty path` | A path argument is empty or absent |
| `Error: URL-encoded traversal: <path>` | Path contains `%2e` or `%2f`, in any letter case |
| `Error: Path traversal: <path>` | Path contains `..` |
| `Error: Must be /memories or start with /memories/: <path>` | Path is outside the tree, or is a sibling such as `/memories2/x` |
| `Error: Hidden path components not allowed: <path>` | A non-empty path segment starts with `.` |
| `Error: view_range must be a string or a list` | `view_range` is some other type |
| `Error: file_text must be a string` (likewise `old_str`, `new_str`, `insert_text`) | The named argument is not a string |
| `Error: insert_line must be an integer` | `insert_line` is not an int, or is a bool |
| `Error: File content exceeds maximum size of 102400 bytes` | Client-side check, before any request, on the UTF-8 bytes of `create` `file_text`, `str_replace` `new_str` and `insert` `insert_text`; also the shared server refusal for over-cap `create`, `str_replace` or `insert` in both ports (SPEC I-2; ARIA_MCP 6.1.0) |
| `Error: 'utf-8' codec can't encode ...` | Client-side, before any request, when `create` `file_text`, `str_replace` `new_str` or `insert` `insert_text` holds a lone surrogate (SPEC I-2, I-3) |
| `Error: arguments cannot be encoded as JSON: <exception>` | An argument cannot be serialised: a `view_range` list that holds an object, or a value nested past the encoder's depth limit |
| `Error: MCP call failed: <exception>` | Connection, timeout, HTTP error status, dropped or undecodable reply, a body nested past the decoder's depth limit, or a reply that is not a JSON object |
| `Error: MCP call failed: reply is nested too deeply to display` | A reply whose text cannot be rendered because of its nesting, whatever its shape (§ 3.3) |
| `Error: <message>` | A JSON-RPC `error` object from the daemon, for example a path the daemon refuses |
| `Error: <server text>` | A server reply with `isError: true`. The prefix is added unless the text already starts with `Error:`. The opt-in gate is one case: `Error: memory tool is disabled; run `mootx01 enable memory-tool` to activate it` |
| The server's text, unchanged | A server reply with `isError` false or absent. On daemons before ARIA_MCP 6.1.0 this includes refusals such as `Error: File <path> already exists`, `The path <path> does not exist. Please provide a valid path.`, the 999,999-line refusal, and the `str_replace` no-match and multiple-match texts. With ARIA_MCP 6.1.0, both ports mark these refusals `isError: true`, so the preceding error-prefix rule applies instead (SPEC § 6, R-143) |

## § 5: Conformance test entry points

Run from the repository root, through `make` only:

```
make test-one DIR=apps/moot-memory-adapter
```

To run one class, set `PYTEST_ARGS`, for example
`PYTEST_ARGS="-k TestPathValidation" make test-one DIR=apps/moot-memory-adapter`.

| Class | File | Runs when | SPEC |
|---|---|---|---|
| `TestPathValidation` | `test_memory_adapter.py` | Always, client-side, against a placeholder URL that is never contacted | C-1 |
| `TestCreateSizeCap` | `test_memory_adapter.py` | Always, client-side, against a placeholder URL that is never contacted; asserts an over-cap create is refused | I-2, C-2 |
| `TestArgumentForwarding` | `test_client_contract.py` | Always, against the canned HTTP stub. Includes `test_str_replace_new_str_at_cap_forwarded` and `test_insert_insert_text_at_cap_forwarded`: a text of exactly 102,400 bytes is forwarded | B-2 |
| `TestServerFailureText` | `test_client_contract.py` | Always, against the stub | B-4 |
| `TestRefusedWithoutRequest` | `test_client_contract.py` | Always. Asserts that no request is sent. Includes `test_str_replace_new_str_over_cap_refused`, `test_insert_insert_text_over_cap_refused`, `test_str_replace_multibyte_over_cap_in_bytes_refused`, `test_insert_multibyte_over_cap_in_bytes_refused` (size counted in bytes), `test_create_lone_surrogate_refused`, `test_str_replace_lone_surrogate_refused` and `test_insert_lone_surrogate_refused` | I-2, I-3 |
| `TestPackageImport` | `test_client_contract.py` | Always. Simulates `anthropic` absent, present and partly present | B-8 |
| `TestSdkDispatch` | `test_client_contract.py` | Always, without `anthropic`. A stand-in SDK dispatch checks all six commands and refusals against the handler | B-8 |
| `TestPackageMetadata` | `test_client_contract.py` | Always. Checks the optional `anthropic` extra's minimum version | I-5 |

Every test runs without a daemon; none is skipped.

## § 6: Examples

SDK tool runner:

```python
import anthropic
from moot_memory import MootMemoryTool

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

Standalone, in a hand-written tool loop:

```python
from moot_memory import MootMemoryHandler

handler = MootMemoryHandler(base_url="http://127.0.0.1:4242")
result = handler.execute({"command": "view", "path": "/memories"})
```

---
