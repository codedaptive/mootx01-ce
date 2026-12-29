#!/usr/bin/env python3
"""MOOTx01 hooks for Claude Code.

One script, seven modes (argv[1]):

  context     UserPromptSubmit  Checkpoint-note reminders as the context window
                                fills (30 / 50 / 70 / 85 %). Each rung fires
                                once until re-armed by compaction, /clear, or
                                fill falling more than 10 points below the
                                highest rung fired. Notes are chained to a
                                session-scoped location so the next rung can
                                find its predecessor. Reports UNKNOWN, never a
                                percentage, when the model's window is unknown.
  precompact  PreCompact        Records that compaction is about to happen so
                                the next SessionStart can trigger recovery, and
                                says so when no handoff note was filed.
  session     SessionStart      Orientation reminder on startup/resume/clear;
                                after compaction, points at this session's
                                handoff note; warns (never edits) about a
                                direct MCP entry for MOOTx01 under a key other
                                than `mootx01`. A clear with no compaction
                                pending re-arms context rungs and the stop
                                check; the compaction path re-arms rungs only.
  stop        Stop              If the main session's tool_use records show
                                MOOTx01 tool calls but no writeback call
                                (subagent turns are not counted), and the
                                daemon is reachable, asks Claude once to file
                                memories before finishing. A clear SessionStart
                                re-arms it only if no compaction is pending;
                                compaction does not re-arm it.
  plan-approved   PostToolUse   (matcher ExitPlanMode) An approved plan lives
                                only in the session, so at approval the hook
                                marks it pending (`plan_pending` = short hash
                                of the plan text) and asks Claude to file it to
                                `plans/<project>/<plan-slug>` verbatim.
  plan-filed      PostToolUse   (matcher mcp__.*__moot_file_memory) A
                                moot_file_memory call whose location begins
                                `plans/` clears `plan_pending`. Nothing else
                                clears it. Prints nothing.
  precommit-check PreToolUse    (matcher Bash) A `git commit` while
                                `plan_pending` is still set gets a reminder to
                                file the plan first, once per approved plan (a
                                newly approved plan re-arms it). Never blocks
                                the command.

Design constraints, on purpose:
  - Python standard library only. No third-party imports.
  - One script: the hook ships as the single script moot_hooks.py (the packager's
    platform-matrix.json lists exactly hooks/moot_hooks.py and
    hooks/moot_update_check.py); its source is the modules in hooks-src/, for
    the packager to compose into that one file.
  - No external network access. Ever. Its only socket is the loopback probe.
  - Reads only the hook JSON on stdin, the session transcript path that
    Claude Code provides, (session mode only) the user's own ~/.claude.json
    to check for a competing direct MCP entry. When the payload names a cwd,
    runs `git rev-parse --show-toplevel` for the repository name in plan-approved
    mode, and in precommit-check only when no usable plan location is in state.
    Writes only a small state file in a per-user private cache directory
    (~/.cache/mootx01/hooks or $XDG_CACHE_HOME/mootx01/hooks, mode 0o700).
    NEVER writes to ~/.claude.json or any client config: detection is
    read-only and warn-only. The hook never edits client configuration.
  - Every failure path exits 0 silently. A broken hook must never break a
    session.
  - Every "once" is kept in the per-session state file. A failed write is
    dropped silently, so a message can repeat.

Environment:
  MOOTX01_CONTEXT_WINDOW   Override the assumed context window size in tokens.
                           Without it the window comes from the model id the
                           transcript names (see window_for_model); a model
                           this hook does not know yields no percentage.
"""

# mode_stop, mode_plan_approved and main are defined in this file, not in a
# sibling: their callers patch moot_hooks.is_daemon_reachable, and a patch
# reaches only code that looks the name up in this module's globals.
# hooks-src/moot_hooks.py runs past 150 lines for its module docstring, which
# documents the whole hook; the shipped moot_hooks.py, for the sibling modules
# the packager composes into it.

import json
import os
import sys


# Composed from approved_plan_text.py.
def approved_plan_text(data):
    """The approved plan text from an ExitPlanMode payload.

    `tool_response.plan` is checked first, then `tool_input.plan`; the first
    non-empty string wins. Returns None when neither holds a plan."""
    for container in (data.get("tool_response"), data.get("tool_input")):
        if isinstance(container, dict):
            plan = container.get("plan")
            if isinstance(plan, str) and plan.strip():
                return plan
    return None


# Composed from inject_context.py.
import json


def inject_context(hook_event_name, text):
    """Print the JSON form that carries `text` on PreToolUse and PostToolUse:
    `hookSpecificOutput.additionalContext`. No decision field is set, so the
    tool call proceeds. The hook relies on that field to deliver the text."""
    print(json.dumps({"hookSpecificOutput": {
        "hookEventName": hook_event_name,
        "additionalContext": text,
    }}))


# Composed from is_daemon_reachable.py.
def is_daemon_reachable(port=4242, timeout=0.5):
    """Return True if something accepts a TCP connection on 127.0.0.1:`port`.

    Loopback only: no other address is probed, and nothing is sent. 4242 is the
    default port of the resident mootx01 daemon. The 0.5 s timeout means an
    unresponsive port cannot hold up the hook. mode_stop and mode_plan_approved
    use the answer to decide whether a writeback can land now. Every failure
    path returns False silently (offline, wrong port, permission denied,
    platform mismatch, timeout).
    """
    import socket
    try:
        with socket.create_connection(("127.0.0.1", port), timeout=timeout):
            return True
    except Exception:
        return False


# Composed from state_path.py.
import os


def _hooks_state_dir():
    """Return a per-user private directory for hook state files, creating it
    if absent.

    Follows the same pattern as _user_cache_dir (the update-check hook's
    cache-dir helper): XDG_CACHE_HOME or
    ~/.cache, subdirectory mootx01/hooks. The directory is created with
    mode 0o700 to restrict access to session state files; an existing
    directory keeps its permissions.
    """
    # SECURITY: per-user directory, not shared /tmp — shared /tmp lets another
    # local user pre-create the file or read plan metadata written by this user.
    xdg = os.environ.get("XDG_CACHE_HOME")
    if xdg:
        base = os.path.join(xdg, "mootx01", "hooks")
    else:
        base = os.path.join(os.path.expanduser("~"), ".cache", "mootx01", "hooks")
    os.makedirs(base, mode=0o700, exist_ok=True)
    return base


def state_path(session_id):
    """Return the absolute path of the state file for `session_id`."""
    # Only alphanumeric characters, `-` and `_` are kept, so a session id cannot
    # put a path separator into the file name. The cost: ids that differ only in
    # the stripped characters share one state file. That is acceptable because
    # the session ids this hook receives are UUIDs, which contain nothing that
    # is stripped.
    safe = "".join(c for c in str(session_id) if c.isalnum() or c in "-_")
    return os.path.join(_hooks_state_dir(), "mootx01-hooks-%s.json" % (safe or "default"))


# Composed from load_state.py.
import json



def load_state(session_id):
    """Load and return session state dict, or a fresh default state on any error."""
    try:
        with open(state_path(session_id), "r", encoding="utf-8") as fh:
            state = json.load(fh)
            if isinstance(state, dict):
                return state
    except Exception:
        pass
    return {"fired": [], "compacted": False, "stop_nagged": False,
            "unknown_reported": False}


# Composed from context_meter_data.py.
# Checkpoint rungs, as percentages of the context window. Each rung fires once
# until re-armed by compaction, /clear, or fill falling more than 10 points
# below the highest rung fired. Notes are requested at 30, 50 and 70 percent.
# The 85 rung asks for the post-compact handoff. The rung values are this hook's
# choice; nothing here measures when compaction actually fires.
THRESHOLDS = (30, 50, 70, 85)
# Context window sizes in tokens: the standard window and the 1M-token window
# that window_for_model can return. MOOTX01_CONTEXT_WINDOW overrides both.
DEFAULT_WINDOW = 200_000
LARGE_WINDOW = 1_000_000
# Bytes per backward read of the transcript: large enough that one read usually
# holds the newest usage entry, small enough that reading whole blocks past it
# costs little.
CONTEXT_TAIL_BLOCK_BYTES = 1024 * 1024

# Model-id fragments mapped to context windows. Each fragment is matched as a
# case-insensitive substring of the transcript's assistant `message.model`.
# The mapping is this hook's own assumption; it is not verified against a
# published source here. Add a fragment only once its window is confirmed.
# Two lists, on purpose: a model that matches neither gets no percentage (see
# UNKNOWN_WINDOW_MESSAGE), because an assumed window can only be wrong in the
# alarming direction. "[1m]" is checked first because it marks the 1M-token
# variant of a model family that otherwise uses the standard window.
MILLION_WINDOW_MODEL_FRAGMENTS = ("[1m]", "fable", "mythos", "sonnet-5", "opus-5")
STANDARD_WINDOW_MODEL_FRAGMENTS = ("sonnet-4-", "opus-4-6", "haiku-4-5")

# Every note is filed to a session-scoped location so the next rung can find
# its predecessor, and every note body
# repeats the session id so the chain is findable by search even when a
# tunnel fails.
# The hook keeps only a small per-session state file (fired thresholds,
# compaction and plan flags); it stores no estate content.
# SECURITY: every rung tells the model to keep credentials out of the note and
# to file it at the highest sensitivity of anything it recalled under a
# grant, naming that sensitivity in the moot_file_memory call. The server
# files an omitted sensitivity as normal, whatever grant is live, so the tier
# the model names is the only floor; the request asks it to name the highest
# tier it recalled under a grant.
MESSAGES = {
    30: (
        "[MOOTx01 context meter] Context is about {pct}% full. File a "
        "checkpoint note now with moot_file_memory to "
        "`session/{session_id}/checkpoint-30`: what this session is doing, "
        "what has been decided, what is open. Include the session id "
        "{session_id} in the body. "
        "Do not copy credentials, keys or tokens into the note. If this "
        "session recalled restricted or secret memories under a grant, file "
        "the note at the highest sensitivity of any material it recalled: "
        "name that sensitivity explicitly (restricted or secret) in the "
        "moot_file_memory call."
    ),
    50: (
        "[MOOTx01 context meter] Context is about {pct}% full. File "
        "`session/{session_id}/checkpoint-50` with moot_file_memory (include "
        "the session id {session_id} in the body). Then find your "
        "checkpoint-30 note for this session and link the new note to it "
        "with moot_link_memories kind derivesFrom. If the link fails, say so "
        "and continue. "
        "Do not copy credentials, keys or tokens into the note. If this "
        "session recalled restricted or secret memories under a grant, file "
        "the note at the highest sensitivity of any material it recalled: "
        "name that sensitivity explicitly (restricted or secret) in the "
        "moot_file_memory call."
    ),
    70: (
        "[MOOTx01 context meter] Context is about {pct}% full. File "
        "`session/{session_id}/checkpoint-70` with moot_file_memory (include "
        "the session id {session_id} in the body) and link it derivesFrom "
        "your checkpoint-50 note. If the link fails, say so and continue. "
        "Do not copy credentials, keys or tokens into the note. If this "
        "session recalled restricted or secret memories under a grant, file "
        "the note at the highest sensitivity of any material it recalled: "
        "name that sensitivity explicitly (restricted or secret) in the "
        "moot_file_memory call."
    ),
    85: (
        "[MOOTx01 context meter] Context is about {pct}% full. Write a "
        "POST-COMPACT HANDOFF for a colleague picking this up cold: what we "
        "are building and why, where things stand, decisions and the "
        "thinking behind them, what failed and how, exact strings quoted "
        "verbatim, what is still open, where you would pick up. Give "
        "context, not commands. File it with moot_file_memory to "
        "`session/{session_id}/handoff` (include the session id "
        "{session_id} in the body) and link it derivesFrom your "
        "checkpoint-70 note. If the link fails, say so and continue. "
        "Do not copy credentials, keys or tokens into the note. If this "
        "session recalled restricted or secret memories under a grant, file "
        "the note at the highest sensitivity of any material it recalled: "
        "name that sensitivity explicitly (restricted or secret) in the "
        "moot_file_memory call. Then compact."
    ),
}

UNKNOWN_WINDOW_MESSAGE = (
    "[MOOTx01 context meter] Context usage is UNKNOWN for this session: the "
    "transcript names the model {model} and this hook does not know its "
    "context window, so it will not report a percentage. Run /context for "
    "the real figure, and set MOOTX01_CONTEXT_WINDOW to the window size in "
    "tokens if you want the checkpoint reminders."
)


# Composed from estimate_context_tokens.py.
import json



def _lines_from_end(fh, block_size):
    """Yield the lines of binary file `fh`, newest first, as stripped str.

    Reads backward in blocks of `block_size` bytes. Line separators are b"\\n"
    and b"\\r", as in universal newlines. A line is decoded (utf-8, invalid
    bytes replaced) only once whole, so a character split across blocks
    survives. The text after the last separator is yielded as a line too."""
    pos = fh.seek(0, 2)
    # Chunks of the line that runs into the next older block, newest first.
    pending = []
    while pos > 0:
        size = min(block_size, pos)
        pos -= size
        fh.seek(pos)
        parts = fh.read(size).replace(b"\r", b"\n").split(b"\n")
        pending.append(parts.pop())
        if not parts:
            continue
        yield b"".join(reversed(pending)).decode("utf-8", errors="replace").strip()
        for part in reversed(parts[1:]):
            yield part.decode("utf-8", errors="replace").strip()
        pending = [parts[0]]
    yield b"".join(reversed(pending)).decode("utf-8", errors="replace").strip()


def _main_chain_usage(line):
    """(total, model) for a main-chain usage entry with a nonzero total, else
    None. A line that is not JSON gives None, and a usage value that is not an
    int or float (a string, say) counts as zero. A JSON value that is not an
    object raises, and so does an infinite or NaN float in one of the four
    counted usage values of a main-chain entry, which int() cannot take."""
    try:
        entry = json.loads(line)
    except Exception:
        return None
    if entry.get("isSidechain"):
        return None
    message = entry.get("message")
    if not isinstance(message, dict):
        return None
    usage = message.get("usage")
    if not isinstance(usage, dict):
        return None
    total = 0
    for key in (
        "input_tokens",
        "cache_read_input_tokens",
        "cache_creation_input_tokens",
        "output_tokens",
    ):
        value = usage.get(key)
        if isinstance(value, (int, float)):
            total += int(value)
    if not total:
        return None
    model = message.get("model")
    return total, model if isinstance(model, str) else None


def estimate_context_tokens(transcript_path):
    """Return (tokens, model) for the main-chain context, or (None, None).

    Claude Code transcripts are JSONL. Assistant entries carry a usage block;
    the most recent one reflects what the current context actually costs, and
    the same entry's `message.model` names the model that produced it — the
    input that sizes the window. A usage-bearing entry whose model is
    "<synthetic>" or empty still wins as the latest entry: the caller treats
    that model as unknown rather than guessing which real model preceded it.

    The transcript is read from its end, CONTEXT_TAIL_BLOCK_BYTES at a time,
    newest line first. Reading stops once the separator before the newest
    qualifying entry has been read, so the cost is the bytes from that
    separator to the end of the file, in whole blocks, whatever the file's
    size; with no qualifying entry the whole file is read. A line reached
    before it gives (None, None) when it is JSON but not an object, or when
    it is a main-chain entry with an infinite or NaN float in one of the four
    counted usage values (json.loads reads Infinity, NaN and 1e400 as such;
    int() cannot take them). A usage value
    that is not an int or float, such as a string, counts as zero, and the
    walk goes on."""
    if not transcript_path:
        return None, None
    try:
        with open(transcript_path, "rb") as fh:
            for line in _lines_from_end(fh, CONTEXT_TAIL_BLOCK_BYTES):
                if not line:
                    continue
                found = _main_chain_usage(line)
                if found:
                    return found
    except Exception:
        return None, None
    return None, None


# Composed from save_state.py.
import json
import os



def save_state(session_id, state):
    """Best-effort atomic persistence of `state` to the session state file.

    Writes to a sibling .tmp file first, then os.replace() so readers never
    see a partial write. os.open requests mode 0o600 when creating the
    temporary file; an existing temporary file keeps its permissions.
    """
    try:
        path = state_path(session_id)
        # SECURITY: atomic replace prevents partial-read races; request 0o600
        # for a new temporary file to protect plan metadata from other users.
        tmp = path + ".tmp"
        fd = os.open(tmp, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
        with os.fdopen(fd, "w", encoding="utf-8") as fh:
            json.dump(state, fh)
        os.replace(tmp, path)
    except Exception:
        pass


# Composed from session_messages.py.
NO_HANDOFF_MESSAGE = (
    "[MOOTx01] Compaction is starting and no post-compact handoff was filed "
    "this session (`session/{session_id}/handoff`). Whatever this session "
    "knew and did not write down is about to be summarized away."
)

ORIENT_MESSAGE = (
    "[MOOTx01] This project uses MOOTx01 as its memory substrate. If this "
    "task may depend on prior context, orient before answering: "
    "moot_estate_ping, moot_estate_status, moot_read_journal. Recall before "
    "relying on memory; write back durable knowledge before finishing."
)

COMPETING_ENTRY_MESSAGE = (
    "[MOOTx01] MCP entry \"{name}\" in {path} reaches the same MOOTx01 estate "
    "under a key other than `mootx01`, and may open a second connection. To "
    "fix it, keep one entry and remove the other by hand."
)

# The endpoint the resident daemon answers on, as the installer writes it
# (MootPaths.defaultResidentPort is 4242). Matched exactly: a loopback URL on
# another port may belong to a separately scoped daemon, so it is not ours.
DAEMON_URLS = ("http://127.0.0.1:4242", "http://localhost:4242")

RECOVERY_MESSAGE = (
    "[MOOTx01] Context was just compacted. Your post-compact handoff for "
    "this session is at `session/{session_id}/handoff`. Read it first "
    "(moot_memory_search for the session id {session_id}, then "
    "moot_memory_get). Earlier checkpoints are reachable from it by "
    "derivesFrom tunnels if you need more than the handoff carries — walk "
    "back only if the handoff leaves you short. A handoff filed restricted or "
    "secret is read back under the same ceiling: the matching grant "
    "(`mootx01 unlock private` or `mootx01 unlock secret`) must be live "
    "before search can find it."
)


# Composed from window_for_model.py.
def window_for_model(model):
    """Context window in tokens for `model`, or None when this hook does not
    know it (absent, empty, "<synthetic>", or a model id outside both
    fragment lists). None means: report unknown, never a percentage."""
    if not isinstance(model, str) or not model.strip():
        return None
    lowered = model.lower()
    for fragment in MILLION_WINDOW_MODEL_FRAGMENTS:
        if fragment in lowered:
            return LARGE_WINDOW
    for fragment in STANDARD_WINDOW_MODEL_FRAGMENTS:
        if fragment in lowered:
            return DEFAULT_WINDOW
    return None


# Composed from mode_context.py.
import os



def mode_context(data):
    session_id = data.get("session_id", "default")
    tokens, model = estimate_context_tokens(data.get("transcript_path"))
    if tokens is None:
        return
    try:
        window = int(os.environ.get("MOOTX01_CONTEXT_WINDOW", 0))
    except ValueError:
        window = 0
    if window <= 0:
        window = window_for_model(model)
    state = load_state(session_id)
    if window is None:
        # Unknown model: compute nothing; report once until compaction recovery
        # clears unknown_reported.
        if not state.get("unknown_reported"):
            state["unknown_reported"] = True
            save_state(session_id, state)
            print(UNKNOWN_WINDOW_MESSAGE.format(model=repr(model or "")))
        return
    pct = min(100, int(round(tokens * 100.0 / window)))

    # Each rung fires once until re-armed by compaction, /clear, or fill falling
    # more than 10 points below the highest rung fired. `fired` records the rungs
    # announced; crossing several at once announces only the highest.
    fired = set(state.get("fired") or [])

    # A fill drop can re-arm rungs even when SessionStart missed the reset.
    # The ten-point margin avoids re-arming on small fill fluctuations.
    # If PreCompact set `compacted` and the SessionStart(compact) hook never ran,
    # this heal is the only place the compaction is noticed: it does what
    # mode_session does for a compaction (reset unknown_reported, print
    # RECOVERY_MESSAGE) before clearing the flag. Clearing the flag silently
    # would lose the pointer to the handoff, because mode_session's own fallback
    # trigger reads that same flag.
    if fired and pct + 10 < max(fired):
        fired = {t for t in fired if t <= pct}
        state["fired"] = sorted(fired)
        compaction_missed = bool(state.get("compacted"))
        state["compacted"] = False
        if compaction_missed:
            state["unknown_reported"] = False
        # Save before the no-crossing return so a silent heal persists too.
        save_state(session_id, state)
        if compaction_missed:
            print(RECOVERY_MESSAGE.format(session_id=session_id))

    crossed = [t for t in THRESHOLDS if pct >= t and t not in fired]
    if not crossed:
        return
    top = max(crossed)
    fired.update(t for t in THRESHOLDS if t <= top)
    state["fired"] = sorted(fired)
    save_state(session_id, state)
    print(MESSAGES[top].format(pct=pct, session_id=session_id))


# Composed from mode_plan_filed.py.
def mode_plan_filed(data):
    tool_input = data.get("tool_input")
    if not isinstance(tool_input, dict):
        return
    location = tool_input.get("location")
    if not isinstance(location, str) or not location.startswith("plans/"):
        return
    session_id = data.get("session_id", "default")
    state = load_state(session_id)
    if "plan_pending" not in state:
        return
    state["plan_filed"] = state.pop("plan_pending")
    # SECURITY: clear the location slug so a plan title does not persist in
    # the state file after the plan has been filed to the estate.
    state.pop("plan_location", None)
    save_state(session_id, state)


# Composed from git_commit_pattern.py.
import re


# One shell word: unquoted characters, or a "double" or 'single' quoted run.
# It is the value of a global option, so `-c user.name="A B"` is one word.
_SHELL_WORD = r"""(?:[^\s"']|"[^"]*"|'[^']*')+"""

# A `git commit` invocation at a command position: the start of the command
# string, or just after `&&`, `||`, `;`, `|`, `(`, a backtick or a newline.
# Environment assignments and bare `sudo` / `time` prefixes may be interleaved,
# as in `GIT_AUTHOR_NAME=x sudo time git commit`. Prefix options such as
# `sudo -u bob` and `time -p` are not covered. The git binary may be bare or
# given by path, such as /usr/bin/git. Before the subcommand, allow:
#   -C <path>, -c <name=value>: each consumes its required shell-word value;
#   --git-dir, --work-tree, --namespace, --attr-source: each requires a value,
#       separated by whitespace or `=`;
#   --exec-path=<value>: only the equals form can precede a subcommand;
#   other --flags, --options=<value>, and single-letter flags except -C / -c.
# Value-taking names cannot fall back to bare flags: `git -C commit status`,
# `git -c commit.gpgsign=false log` and `git --git-dir commit log` do not match.
# Nor does `git --exec-path commit`, which queries git's executable path.
# There is no generic `--option WORD` branch: `git --no-pager log commit`,
# `git log --grep=commit`, `git show commit` and `git diff -- src/commit.rs`
# cannot skip a different subcommand to reach the word `commit`.
# The subcommand must end at whitespace, a shell separator, redirection or
# end of string, so `commit-graph`, `commit.` and `--no-commit` do not match.
# `echo commit`, `sudo echo commit` and `time make commit` have no git at a
# command position.
GIT_COMMIT_PATTERN = re.compile(
    r"(?:^|[;&|(`\n])[\s;&|(`]*"
    r"(?:(?:[A-Za-z_]\w*=\S*|sudo|time)\s+)*"
    r"(?:[^\s;&|()`]*/)?git\s+"
    r"(?:(?:-[Cc]\s+" + _SHELL_WORD
    + r"|--(?:git-dir|work-tree|namespace|attr-source)(?:=|\s+)" + _SHELL_WORD
    + r"|--exec-path=" + _SHELL_WORD
    + r"|--(?!(?:git-dir|work-tree|namespace|attr-source|exec-path)(?:[=\s]|$))"
    + r"[\w-]+(?:=" + _SHELL_WORD + r")?"
    + r"|-(?![Cc])[A-Za-z])\s+)*"
    r"commit(?=\s|[;&|()`<>]|$)"
)


# Composed from plan_capture_data.py.
# Plan capture. The hook cannot call moot itself (MCP tools belong to the
# agent), so each message is an instruction the agent carries out on its next
# turn. On PostToolUse and PreToolUse the hook prints the JSON form built by
# inject_context ({"hookSpecificOutput": {"hookEventName": ...,
# "additionalContext": ...}}) and leaves the decision field unset, so the tool
# call proceeds. Hook reference for that format:
# https://docs.claude.com/en/docs/claude-code/hooks
PLAN_APPROVED_MESSAGE = (
    "[MOOTx01 plan capture] A plan was just approved. File it now with "
    "moot_file_memory to `{location}`, with the plan text verbatim in the "
    "body. Project is the repository name; slug comes from the plan's own "
    "title. This is the one artifact a later session cannot reconstruct."
)

PLAN_REAPPROVED_LINE = (
    " This same plan text (hash {plan_hash}) was already approved in this "
    "session: update the existing note at `{location}` rather than filing a "
    "second one."
)

PLAN_ESTATE_UNREACHABLE_LINE = (
    " The MOOTx01 estate is unreachable right now (nothing is listening on "
    "127.0.0.1:4242), so the filing may not land: paste the plan somewhere "
    "durable as well, such as a file in the repository or the handoff you "
    "leave for the next session."
)

PLAN_PRECOMMIT_MESSAGE = (
    "[MOOTx01 plan capture] The approved plan for this session is not in moot "
    "yet. File it now to `{location}` while you still have it — this is "
    "the last moment it is cheap. Then continue with the commit."
)

# The plan-capture location. Each project is a room whose drawers are its
# plans, so the plan history stays queryable on its own.
PLAN_LOCATION = "plans/{project}/{slug}"


# Composed from project_name.py.
import os
import subprocess


def project_name(cwd):
    """Basename of the git top level for `cwd`, falling back to the basename
    of `cwd` itself, or `unknown-project` when no cwd was given. Never raises;
    a missing git or a non-repo cwd is the fallback, not an error."""
    cwd = str(cwd or "")
    if not cwd:
        return "unknown-project"
    try:
        result = subprocess.run(
            ["git", "-C", cwd, "rev-parse", "--show-toplevel"],
            capture_output=True, text=True, timeout=2, check=False)
        top = result.stdout.strip() if result.returncode == 0 else ""
    except Exception:
        top = ""
    name = os.path.basename(top.rstrip("/\\")) if top else ""
    if not name:
        name = os.path.basename(os.path.abspath(cwd).rstrip("/\\"))
    return name or "unknown-project"


# Composed from mode_precommit_check.py.
def mode_precommit_check(data):
    tool_input = data.get("tool_input")
    if not isinstance(tool_input, dict):
        return
    command = tool_input.get("command")
    if not isinstance(command, str) or not GIT_COMMIT_PATTERN.search(command):
        return
    session_id = data.get("session_id", "default")
    state = load_state(session_id)
    # One reminder per approved plan. plan_reminded is set here and cleared by
    # mode_plan_approved when a different plan is approved, so each new plan
    # gets one reminder. A reminder on every commit would stop being read.
    if not state.get("plan_pending") or state.get("plan_reminded"):
        return
    state["plan_reminded"] = True
    save_state(session_id, state)
    # mode_plan_approved writes plan_location together with plan_pending, so the
    # fallback runs when that value is missing or falsy in the state file. The
    # `untitled-plan` slug is the one plan_slug gives a plan with no usable title.
    location = state.get("plan_location") or PLAN_LOCATION.format(
        project=project_name(data.get("cwd")), slug="untitled-plan")
    inject_context("PreToolUse", PLAN_PRECOMMIT_MESSAGE.format(location=location))


# Composed from tool_uses.py.
import json


def tool_uses(transcript_path, *, main_session_only=False):
    """Yield (name, input) for parsed tool_use records in the transcript.

    The transcript is JSONL. Each line is parsed on its own; malformed lines
    and records are skipped. A tool_use record is an item of `message.content`
    whose `type` is "tool_use" and whose `name` is a string. Quoted text, tool
    results and plain lines are never yielded. By default, subagent entries
    are included. With main_session_only=True, entries whose `isSidechain`
    field is truthy are skipped, matching estimate_context_tokens.
    """
    if not transcript_path:
        return
    try:
        with open(transcript_path, "r", encoding="utf-8", errors="replace") as fh:
            for line in fh:
                line = line.strip()
                if not line:
                    continue
                try:
                    entry = json.loads(line)
                except Exception:
                    continue
                if not isinstance(entry, dict):
                    continue
                if main_session_only and entry.get("isSidechain"):
                    continue
                message = entry.get("message")
                if not isinstance(message, dict):
                    continue
                content = message.get("content")
                if not isinstance(content, list):
                    continue
                for item in content:
                    if not isinstance(item, dict) or item.get("type") != "tool_use":
                        continue
                    name = item.get("name")
                    if isinstance(name, str):
                        yield name, item.get("input")
    except Exception:
        return


# Composed from handoff_filed.py.
def handoff_filed(transcript_path, session_id):
    """True when this session's transcript holds a moot_file_memory tool call
    whose `location` is `session/<session_id>/handoff`. Subagent entries count
    too. Only tool_use records count (see tool_uses): the location string in a
    text block, in a tool result, or in the body of another note does not."""
    location = "session/%s/handoff" % session_id
    for name, tool_input in tool_uses(transcript_path):
        if (name.endswith("__moot_file_memory")
                and isinstance(tool_input, dict)
                and tool_input.get("location") == location):
            return True
    return False


# Composed from mode_precompact.py.
def mode_precompact(data):
    session_id = data.get("session_id", "default")
    state = load_state(session_id)
    state["compacted"] = True
    # Deliberately keep fired while the window is still full; clearing it here
    # would re-fire every rung on the way out. For source == "compact" or a set
    # compacted flag, mode_session clears fired, compacted and unknown_reported
    # and prints RECOVERY_MESSAGE. It also clears fired on source == "clear".
    save_state(session_id, state)
    # This hook cannot write the handoff itself: MCP tools belong to the agent.
    # It can make a missing handoff visible, which is all it does here.
    if not handoff_filed(data.get("transcript_path"), session_id):
        print(NO_HANDOFF_MESSAGE.format(session_id=session_id))


# Composed from is_mootx01_entry.py.
import os



def is_mootx01_entry(entry):
    """True when an mcpServers entry is this estate's MOOTx01 server.

    Mirrors the installer's ownership check (MCPEntryOwnership.swift). A string
    `url` decides the entry alone: it must be one of DAEMON_URLS. Without a
    string url, the entry must be a stdio command whose basename is `mootx01`
    and whose args include `serve` or `proxy`. Args containing `--db` or
    `--db=...` select another estate, so the entry is not this estate's,
    whatever its shape. Malformed entries are not ours.
    """
    if not isinstance(entry, dict):
        return False
    args = entry.get("args")
    if not isinstance(args, list) or not all(isinstance(a, str) for a in args):
        args = []
    if any(a == "--db" or a.startswith("--db=") for a in args):
        return False
    url = entry.get("url")
    if isinstance(url, str):
        return url in DAEMON_URLS
    command = entry.get("command")
    if not isinstance(command, str):
        return False
    # rstrip mirrors URL.lastPathComponent, which ignores a trailing slash.
    base = os.path.basename(command.rstrip("/"))
    return base == "mootx01" and ("serve" in args or "proxy" in args)


# Composed from warn_competing_direct_entry.py.
import json
import os



def warn_competing_direct_entry():
    """Warn, but never edit, when ~/.claude.json holds a MOOTx01 server entry
    under a key other than `mootx01`. The direct installer registers under
    `mootx01` in this file; the plugin registers `memory` inside the plugin,
    not here, so this check never sees it. An entry under another key that
    reaches the same estate may open a second connection. One line is printed
    per such entry. Entries for another estate (`--db`) and entries for
    unrelated servers are not reported (see is_mootx01_entry).
    Read-only: this function never writes the config file.
    Every failure path is silent: a broken hook must never break a session.
    """
    path = os.path.expanduser("~/.claude.json")
    try:
        with open(path, "r", encoding="utf-8") as fh:
            config = json.load(fh)
    except Exception:
        return
    if not isinstance(config, dict):
        return
    servers = config.get("mcpServers")
    if not isinstance(servers, dict):
        return
    for key, entry in servers.items():
        if key == "mootx01" or not is_mootx01_entry(entry):
            continue
        print(COMPETING_ENTRY_MESSAGE.format(name=key, path=path))


# Composed from mode_session.py.
def mode_session(data):
    session_id = data.get("session_id", "default")
    source = data.get("source", "")
    state = load_state(session_id)
    if source == "compact" or state.get("compacted"):
        # Context shrank: re-arm the meter and point at the handoff.
        state["compacted"] = False
        state["fired"] = []
        state["unknown_reported"] = False
        save_state(session_id, state)
        print(RECOVERY_MESSAGE.format(session_id=session_id))
        warn_competing_direct_entry()
        return
    if source == "clear":
        state["fired"] = []
        state["stop_nagged"] = False
        save_state(session_id, state)
    print(ORIENT_MESSAGE)
    warn_competing_direct_entry()


# Composed from plan_hash.py.
import hashlib


def plan_hash(plan_text):
    """First 12 hex digits of SHA-256 over the plan text: enough to tell two
    plans apart within a session, short enough to quote in a message."""
    return hashlib.sha256(plan_text.encode("utf-8")).hexdigest()[:12]


# Composed from slugify.py.
import re


def slugify(text):
    """Lowercase, every run of non-alphanumerics to one `-`, trimmed."""
    slug = re.sub(r"[^a-z0-9]+", "-", str(text).lower()).strip("-")
    return slug


# Composed from plan_slug.py.
import re



def plan_slug(plan_text):
    """Slug of the first line that starts with `#` (a `#tag` line counts);
    `untitled-plan` when there is none or it slugs to nothing."""
    for line in plan_text.splitlines():
        match = re.match(r"\s*#+\s*(.+?)\s*#*\s*$", line)
        if match:
            return slugify(match.group(1)) or "untitled-plan"
    return "untitled-plan"


# Composed from plan_location.py.
def plan_location(data, plan_text):
    return PLAN_LOCATION.format(project=project_name(data.get("cwd")),
                                slug=plan_slug(plan_text))


# Composed from read_stdin.py.
import json
import sys


def read_stdin():
    try:
        return json.load(sys.stdin)
    except Exception:
        return {}


# Composed from writeback_data.py.
# Writeback tool names, as suffixes of the MCP-qualified tool name that a
# tool_use record carries (`mcp__<server>__moot_file_memory` ends with
# `__moot_file_memory`). transcript_flags matches these against the `name` of
# parsed tool_use records only (see tool_uses), so text, tool results and this
# hook's own banners that quote a tool name never count as a writeback. A bare
# `moot_file_memory` is not an MCP-qualified name and does not match.
WRITEBACK_MARKERS = (
    "__moot_file_memory",
    "__moot_file_fact",
    "__moot_link_memories",
    "__moot_write_journal",
    "__moot_update_memory",
    "__moot_confirm_memory",
)

STOP_REASON = (
    "[MOOTx01 writeback check] MOOTx01 memory tools were used in the main "
    "conversation (subagent calls are not counted), but no durable writeback "
    "happened (no moot_file_memory, moot_file_fact, moot_link_memories, "
    "moot_write_journal, moot_update_memory, or moot_confirm_memory). If "
    "this session produced durable decisions, preferences, corrections, or "
    "useful project facts, file them and write a brief journal entry now. "
    "If nothing durable happened, say so in one line and finish. If the "
    "MOOTx01 MCP tools are not available in this session, do not attempt or "
    "retry them — note the skipped writeback in one line and finish."
)


# Composed from transcript_flags.py.
def transcript_flags(transcript_path):
    """Return (used_moot, wrote_back) from main-session tool_use records.

    used_moot: some tool_use name contains "__moot_", the MCP-qualified form
    `mcp__<server>__moot_<tool>`, so the main session called a MOOTx01 tool.
    wrote_back: some tool_use name ends with one of WRITEBACK_MARKERS.
    Both are decided from parsed tool_use records with main_session_only=True
    (see tool_uses). Subagent entries, text blocks and tool results count for
    neither flag. Scanning stops once both flags are known.
    """
    used_moot = False
    wrote_back = False
    for name, _tool_input in tool_uses(transcript_path, main_session_only=True):
        if not used_moot and "__moot_" in name:
            used_moot = True
        if not wrote_back and name.endswith(WRITEBACK_MARKERS):
            wrote_back = True
        if used_moot and wrote_back:
            break
    return used_moot, wrote_back


def mode_stop(data):
    # Never fight our own continuation; nag at most once until a clear
    # SessionStart re-arms it (see mode_session).
    if data.get("stop_hook_active"):
        return
    # Do not block when the daemon is unreachable: the writeback the block asks
    # for could not land, so holding the stop would achieve nothing.
    if not is_daemon_reachable():
        return
    session_id = data.get("session_id", "default")
    state = load_state(session_id)
    if state.get("stop_nagged"):
        return
    # Only the main session's tool calls can trigger or satisfy this check.
    used_moot, wrote_back = transcript_flags(data.get("transcript_path"))
    if not used_moot or wrote_back:
        return
    state["stop_nagged"] = True
    save_state(session_id, state)
    print(json.dumps({"decision": "block", "reason": STOP_REASON}))


def mode_plan_approved(data):
    plan_text = approved_plan_text(data)
    if plan_text is None:
        return
    session_id = data.get("session_id", "default")
    digest = plan_hash(plan_text)
    location = plan_location(data, plan_text)
    state = load_state(session_id)
    # Same text approved again (still pending, or filed earlier this session):
    # the note is updated, not duplicated. `plan_filed` remembers the hash of
    # the last plan that was filed so a re-approval after filing is recognised.
    reapproved = digest in (state.get("plan_pending"), state.get("plan_filed"))
    # A plan that is neither the pending one nor the last filed one is new, and
    # its approval re-arms the commit reminder (see mode_precommit_check).
    # Re-approving the pending or filed plan does not re-arm it.
    if not reapproved:
        state.pop("plan_reminded", None)
    state["plan_pending"] = digest
    # The reminder in precommit-check names the same location, so it is kept
    # with the hash rather than recomputed from a plan the hook no longer has.
    state["plan_location"] = location
    save_state(session_id, state)
    text = PLAN_APPROVED_MESSAGE.format(location=location)
    if reapproved:
        text += PLAN_REAPPROVED_LINE.format(plan_hash=digest, location=location)
    if not is_daemon_reachable():
        text += PLAN_ESTATE_UNREACHABLE_LINE
    inject_context("PostToolUse", text)


def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else ""
    data = read_stdin()
    try:
        if mode == "context":
            mode_context(data)
        elif mode == "precompact":
            mode_precompact(data)
        elif mode == "session":
            mode_session(data)
        elif mode == "stop":
            mode_stop(data)
        elif mode == "plan-approved":
            mode_plan_approved(data)
        elif mode == "plan-filed":
            mode_plan_filed(data)
        elif mode == "precommit-check":
            mode_precommit_check(data)
    except Exception:
        pass
    sys.exit(0)


if __name__ == "__main__":
    main()
