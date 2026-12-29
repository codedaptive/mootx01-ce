# Claude Code MOOTx01 Adapter

Claude Code reads `CLAUDE.md` project instructions and `.claude/rules/*.md`
rules. It can also use skills, slash commands, and lifecycle hooks. This
adapter covers all six surfaces:

- `CLAUDE.md` - always-on project instruction block.
- `.claude/rules/mootx01-memory.md` - modular always-on rule.
- `.claude/skills/mootx01-memory/SKILL.md` - task-specific skill.
- `.claude/skills/mootx01-plans/SKILL.md` - file an approved plan to the
  estate at approval, before it is lost with the session.
- `.claude/commands/mootx01-start.md` - optional slash command prompt.
- `.claude/commands/prepare-for-compact.md` - write the handoff and file it,
  then compact.
- `.claude/commands/start-clean.md` - cold-start handoff for a session
  ending rather than compacting.
- `.claude/commands/recover-from-compact.md` - read the handoff back and
  re-orient.
- `.claude/hooks/moot_hooks.py` - hook script (session start, context meter,
  compaction recovery, writeback check, plan filing, pre-commit reminder).
- `.claude/hooks/moot_update_check.py` - optional update-availability check
  (the one hook that makes an external network request; see below).
  The hook source lives in `../hooks-src/`; the packager composes it into these
  two files.
- `.claude/settings.json` - hook wiring.

Copy the contents of this directory into a repository root after you trust
that repository. Keep only the surfaces you want active.

Do **not** install `.claude/settings.json` in a user-level Claude configuration
location. The hook commands intentionally execute scripts from
`$CLAUDE_PROJECT_DIR/.claude/hooks`, which is safe only for a trusted
per-project install where this adapter's hook files were copied into that same
project. Installing these hook settings globally would make Claude execute hook
scripts supplied by whatever project is currently open.

If you want user-level instructions, install only the non-executable surfaces
(for example `CLAUDE.md`, rules, skills, or slash commands) and leave lifecycle
hooks disabled until you install them per project.

**Merging:** if the project already has a `.claude/settings.json`, merge the
`"hooks"` block from this adapter into it instead of replacing the file, and do
so only after trusting the project contents. Everything else installs as new
files.

## Try It

Install, restart Claude Code in the project, and ask:

```text
Where were we?
```

Claude should orient itself from MOOTx01 (journal, estate status, recent
memories) and answer with continuity you did not have to paste in. That is
the adapter working.

## What The Hooks Do

The instruction files teach Claude *when* to reach for MOOTx01. The hooks
make memory behavior happen at the moments instruction files cannot see:

1. **Session start** (`SessionStart`): injects an orientation reminder on
   startup, resume or clear; on compaction it instead points to the handoff.
   If `~/.claude.json` also holds a MOOTx01 entry
   under a key other than `mootx01`, it prints one warning per matching entry,
   naming the key and the file. The hook only reads that file.
2. **Context meter** (`UserPromptSubmit`): estimates how full the context
   window is from the session transcript and injects escalating writeback
   reminders as it crosses 30%, 50%, 70%, and 85%. Each threshold fires once
   until re-armed by compaction, `/clear`, or fill falling more than 10 points
   below the highest rung fired. At 85% the reminder asks for a post-compact
   handoff, written for a colleague picking the work up cold and filed to
   `session/<session_id>/handoff`, then `/compact`. The threshold is the
   hook's choice, not a measurement of when compaction will occur.
3. **Compaction recovery** (`PreCompact` + `SessionStart` on compact): when
   Claude Code compacts the conversation, the next turn begins with an
   injected instruction to find and read this session's handoff. The context
   meter re-arms so the thresholds work again in the post-compaction context. If the
   `SessionStart` hook never ran after a compaction, the context meter catches
   it instead: when the fill has fallen more than 10 points below the highest
   rung fired and `PreCompact` had marked a compaction, the meter prints the
   same recovery instruction once, then re-arms.
4. **Writeback check** (`Stop`): when the main conversation (subagent calls
   are not counted) used MOOTx01 tools but its transcript shows no writeback
   tool call, and the local daemon answers on `127.0.0.1:4242`, Claude is asked,
   at the moment it tries to finish, to file memories and a journal entry or
   state plainly that nothing durable happened. Writeback calls include filing,
   updating or confirming a memory, linking memories, filing a fact and writing
   the journal; a failed writeback call still counts as one. It asks once while
   the session record stands. A clear SessionStart re-arms the check if no
   compaction is pending; compaction does not re-arm it.
5. **Plan filing** (`PostToolUse` on `ExitPlanMode` and on
   `moot_file_memory`): when a plan is approved, asks Claude to file it to the
   estate, and records when it has been filed.
6. **Pre-commit reminder** (`PreToolUse` on `Bash`): before a `git commit` runs
   while an approved plan is still unfiled, reminds Claude once per plan.
7. **Update check** (`SessionStart`, separate script): normally at most once
   per 24 hours, checks the GitHub releases API against the installed
   `mootx01 --version`. It asks Claude to mention a newer version, normally
   once per version. See the trust boundary note below.

## Hook Safety Properties

The core hook script (`moot_hooks.py`) is deliberately auditable:

- Python standard library only; no third-party dependencies.
- No external network access. Its one socket is a loopback connection to
  `127.0.0.1:4242`, used only to check whether the local daemon is running.
- Reads the hook JSON Claude Code provides on stdin, the session transcript
  that JSON names, `~/.claude.json` (read-only, at session start), and the
  repository root from `git rev-parse --show-toplevel` when the payload names
  a working directory: at plan approval, and before a commit only when state
  has no usable plan location.
- Writes only a per-session state file in `~/.cache/mootx01/hooks` (or
  `$XDG_CACHE_HOME/mootx01/hooks`). A new directory is requested with mode
  0700; an existing directory keeps its permissions. It never writes
  `~/.claude.json` or any other client config.
- Every failure path exits 0 silently: a broken hook never breaks a session.
- The "once" limits are kept in that state file; if it cannot be written, a
  reminder can repeat.

Read `moot_hooks.py` before enabling it. It is one self-contained file.

## Update Check: The One Hook That Makes External Requests

`moot_update_check.py` is kept in its own file precisely so the statement
above stays true of the core script. Its full behavior:

- One HTTPS GET to `api.github.com` (releases metadata for
  `codedaptive/mootx01-ce`), normally at most once per 24 hours, with a
  3-second timeout. `MOOTX01_FORCE_UPDATE_CHECK` bypasses the throttle.
- Accepts a release tag only when, after an optional leading `v`, it is a plain
  version such as `1.2.0` or `1.2.0-beta`, at most 64 characters. Any other tag
  is ignored, and only the parsed version is ever printed.
- Intentionally sends no telemetry or user data; it sets a `User-Agent`, and
  the network connection exposes its source address to the endpoint. It reads
  release metadata but does not download or install a release. It runs the local
  `mootx01 --version` and prints a notice when a newer version exists.
- Keeps its throttle and notice state in `update-check.json` in the per-user
  cache directory (`~/.cache/mootx01`, or `$XDG_CACHE_HOME/mootx01`).
- Normally notifies once per new version, not once per session. If the cache
  cannot be written, requests and notices can repeat.
- Errors (offline, rate-limited, CLI missing, repo unreachable or unwritable
  cache) are not reported; a cache error need not suppress a notice.

To disable it: `export MOOTX01_NO_UPDATE_CHECK=1`, or delete its block
from `.claude/settings.json`. Self-hosted builds can point
`MOOTX01_UPDATE_URL` at their own release endpoint (any JSON with a
`tag_name` field).

## Configuration

- The context window follows the model named in the session transcript:
  200,000 tokens for the models the hook lists as standard, 1,000,000 for the
  models it lists as large-window. A model on neither list gets an UNKNOWN
  notice in place of a percentage.
- `MOOTX01_CONTEXT_WINDOW` overrides the window size, in tokens, including for
  a model the hook does not recognise (for example
  `export MOOTX01_CONTEXT_WINDOW=500000`).
- The context percentages are estimates derived from the transcript's token
  usage records. Treat them as a fuel gauge, not a lab instrument.

## The compact ritual

A session's context is finite and the work usually is not. The three
compact commands make the handover explicit rather than hoping a
summarizer keeps the right details.

    /prepare-for-compact     agent writes its own handoff, files it, then
                             tells you to run /compact
    /compact                 Claude Code compacts
    /recover-from-compact    read it back; usually unnecessary, since the
                             SessionStart hook injects recovery after a
                             compact

`/start-clean` replaces the first step when the session is ending rather
than compacting: it writes a cold-start handoff that assumes nothing
carries over.

Handoffs are filed to `session/<session_id>/handoff` and open with four
identity lines - repo, agent, branch, written. More than one agent may work
from one directory, and a later session needs to tell them apart. A wrong
handoff does not announce itself: it reads as perfectly coherent context
for work nobody was doing.
