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

# Run as a hook, write no __pycache__ into the user's project: the hook writes
# only its private state cache.
if __name__ == "__main__":
    sys.dont_write_bytecode = True

# The sibling modules sit beside this file; find them whatever the working
# directory is.
_HOOKS_DIR = os.path.dirname(os.path.abspath(__file__))
if _HOOKS_DIR not in sys.path:
    sys.path.insert(0, _HOOKS_DIR)

from approved_plan_text import approved_plan_text  # noqa: E402
from inject_context import inject_context  # noqa: E402
from is_daemon_reachable import is_daemon_reachable  # noqa: E402
from load_state import load_state  # noqa: E402
from mode_context import mode_context  # noqa: E402
from mode_plan_filed import mode_plan_filed  # noqa: E402
from mode_precommit_check import mode_precommit_check  # noqa: E402
from mode_precompact import mode_precompact  # noqa: E402
from mode_session import mode_session  # noqa: E402
from plan_capture_data import (  # noqa: E402
    PLAN_APPROVED_MESSAGE,
    PLAN_ESTATE_UNREACHABLE_LINE,
    PLAN_REAPPROVED_LINE,
)
from plan_hash import plan_hash  # noqa: E402
from plan_location import plan_location  # noqa: E402
from read_stdin import read_stdin  # noqa: E402
from save_state import save_state  # noqa: E402
from transcript_flags import transcript_flags  # noqa: E402
from writeback_data import STOP_REASON  # noqa: E402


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
