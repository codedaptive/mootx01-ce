---
version: 0.8.3
status: current
date: 2026-12-11
description: Lane guide for apps/moot-agent-skills, the per-host adapter library that teaches AI clients to use MOOTx01 as memory.
---

# moot-agent-skills: lane guide

## Purpose

This folder is the teaching source for MOOTx01. The runtime gives an AI client
the tools; these adapters tell the AI when to use them. It holds one folder of
instruction files per AI client, plus the shared teaching body that the plugin
packager composes into every shipped skill.

It is content, not code, with three exceptions: the Claude Code lifecycle hooks
(`hooks-src/*.py`, composed into `claude/.claude/hooks/`), the Codex hook wiring
(`codex/.codex/hooks.json`), and the hook tests in `tests/`. There is no build
step. The gates that guard the teaching content live in
`distribution/plugin/tests/`, and in the plugin packager's own suite, which runs
in the maintainer tree.

The contract this lane feeds is written down in two reference documents:
`docs/_public/reference/PLUGIN_SPEC.md` (behavior, including the teaching
composition in § 3.1 and the gates in § 8) and
`docs/_public/reference/PLUGIN_INTERFACE.md` (schemas, flags, make targets, generated
paths, this folder's layout, and the hook surfaces).

## Boundary

The lane owns every file under `apps/moot-agent-skills/`.

It does not own:

| Path | Owner | Relation |
|---|---|---|
| the plugin packager (maintainer tree, not shipped in the Community edition) | packager | Reads this folder and generates the plugin and the installer bundles |
| `distribution/plugin/` | plugin | Generated output, plus the gate tests that read this folder |
| `apps/mootx01/rust/src/embedded/install-bundle-v2.json` | installer | Generated; carries the composed skill |
| `apps/mootx01/Sources/MootInstallerCore/Generated/EmbeddedArtifactsV2.swift` | installer | Generated; the Swift copy of the same bundle |
| `packages/kits/AriaMcpKit/Registry/aria-v2-selected-release.json` | ARIA | The operation catalog the teaching must match |

Never edit a generated copy by hand. Edit the teaching source here, then
regenerate (see Validation).

## Public surface

What a user installs, by client:

| Folder | Files a user copies | Composed by the packager |
|---|---|---|
| `claude/` | `CLAUDE.md`; under `.claude/`: the rules file `rules/mootx01-memory.md`, `skills/{mootx01-memory,mootx01-plans}/SKILL.md`, `commands/{mootx01-start,prepare-for-compact,recover-from-compact,start-clean}.md`, `hooks/{moot_hooks.py,moot_update_check.py}`, `settings.json` | `CLAUDE.md` (host wrapper `claude-code`) |
| `codex/` | `AGENTS.md`, `.agents/skills/{mootx01-memory,mootx01-plans,mootx01-start,prepare-for-compact,recover-from-compact,start-clean}/SKILL.md`, `.agents/skills/mootx01-memory/agents/openai.yaml`, `.codex/hooks.json` | `AGENTS.md` (host wrapper `codex`) |
| `gemini/` | `GEMINI.md` | `GEMINI.md` (`gemini-cli`) |
| `cursor/` | `.cursor/rules/mootx01-memory.mdc`, `.cursorrules` | `.cursorrules` (`cursor`) |
| `cline/` | `.clinerules/00-mootx01-memory.md` | that file (`cline`) |
| `github-copilot/` | `.github/copilot-instructions.md`, `.github/skills/mootx01-memory/SKILL.md` | `copilot-instructions.md` (`github-copilot`) |
| `roo/` | `.roo/rules/00-mootx01-memory.md`, `.roorules` | no; copy only |
| `windsurf/` | `.windsurf/rules/`, `.devin/rules/`, `.windsurfrules` | no; copy only |
| `continue/` | `.continue/rules/00-mootx01-memory.md` | no; copy only |
| `openai-agents/` | `system-prompt.md`, `developer-message.md`, `tool-contract.md` | no; paste only |
| `generic/` | `custom-instructions.md` | yes: the wrapper for every host with no wrapper of its own |

Every client folder also carries a `README.md`. Top-level documents:
`README.md` (install guide), `PLUGIN.MD` (why the plugin mode exists),
`REFERENCES.md` (the public config formats each adapter follows).

## Internal map

- `shared/aria-v2/HOW_TO_USE_MOOTX01.md`: the ARIA v2 teaching body. The
  packager reads this one file as the shared body for v2, which is the only
  version the regeneration run (`make packager-regen`) emits.
- `shared/*.md` (top level): the v1 teaching set. The packager joins every
  top-level `.md` here only on its v1 path, which the regeneration run does
  not take. These files still mention the v1 `teachme` argument.
- `generic/custom-instructions.md` and the six host wrappers: read by the
  packager's teaching loader (`loadTeaching`, the `wrapperPaths` table).
  The composition rule is `PLUGIN_SPEC.md` § 3.1.
- `hooks-src/`: the hook source, one module per function (with its private helpers) or constant table, beside the two entry modules;
  the packager composes it into the two files under `claude/.claude/hooks/`.
- `claude/.claude/hooks/moot_hooks.py`: one script, seven modes (`context`,
  `precompact`, `session`, `stop`, `plan-approved`, `plan-filed`,
  `precommit-check`). Standard library only. No external network: its one socket is a
  loopback TCP probe of `127.0.0.1:4242` (`is_daemon_reachable`).
  Mode-to-event wiring: `PLUGIN_INTERFACE.md` § 6.1.
- `claude/.claude/hooks/moot_update_check.py`: the one hook that makes an
  external request; normally at most one GitHub releases request per 24 hours.
  The force override bypasses the throttle, and a failed cache write can repeat
  requests or notices. It never installs.
- `codex/.codex/hooks.json`: Codex hooks that run `mootx01 codex-hook <event>`
  from the first installed binary found (events: `PLUGIN_INTERFACE.md`
  § 6.2). It is byte-identical to the packager's canonical Codex wiring.

## Invariants

1. Every `moot_<name>` token in any file under this folder is an operation in
   the v2 catalog fixture
   (`distribution/plugin/tests/fixtures/swift_tools_list.json`). The only
   exemptions are `moot_hooks`, `moot_update_check` and `moot_lens`. This guide
   is inside the walk too. Gate:
   `TestAgentSkillsNameGate.test_agent_skills_tool_names_are_catalog_members`.
2. The eight packager-composed files (the v2 shared body, the generic
   wrapper and six host wrappers) are listed once, in the shared fixture
   `distribution/plugin/tests/fixtures/v2-teaching-files.json`. The
   packager's own unit test (maintainer tree)
   `LoaderTeachingSetTests.v2LoaderComposesExactlyTheEightTeachingFiles`
   runs the v2 teaching loader on a root that holds only those files and
   proves it composes exactly them. The gate reads the
   same fixture and fails if any listed file is missing from its walk of this
   folder: `TestAgentSkillsNameGate.test_agent_skills_tool_names_are_catalog_members`.
   Moving or renaming any of them breaks the packager and the gate together.
3. The v2 shared body documents `depth:"skim"` on `moot_memory_get` in the same
   paragraph as `complete` and `budgetHonored` (`TestSkimDepthGate`).
4. The shipped plugin skill equals the embedded bundle's `skillMarkdown`
   (`TestSkillDriftGate`). Both are regenerated from here; a teaching edit is
   not finished until regen has run and its output is committed.
5. The hooks use the Python standard library only and never edit client
   config. Both hooks exit 0 on every failure path, including an unwritable
   cache directory and a corrupt cache file. `moot_hooks.py` makes no external
   network call; its only socket is the loopback probe of `127.0.0.1:4242`.
6. The canonical skill body the packager loads must not start with `---`:
   frontmatter is composed per host, and the packager refuses a body that
   carries its own.
7. Everything in this folder publishes to the Community edition, including
   any `AGENTS.md`, `SKILL.md` or `CLAUDE*.md`: the edition boundary names
   this folder as a published guide root. Nothing here may name a private
   path.

## Dependencies and consumers

Depends on: the ARIA v2 operation catalog (names and argument keys) and the
`mootx01` binary's `codex-hook` subcommand (Codex hooks).

Consumed by:

- The plugin packager, which resolves this folder as its teaching root, to
  generate `distribution/plugin/` and both embedded install bundles.
- `distribution/plugin/tests/test_agent_skills_name_gate.py` (name gate),
  `test_skill_drift_gate.py` (drift gate) and `test_skim_depth_gate.py`
  (skim gate). `test_v2_catalog_parity.py` does not read this folder.
- The packager's own tests (maintainer tree), which read this folder, the
  Codex `hooks.json` and the v2 body.
- `AI_START_HERE.md` points users here for manual install.
- The EE-path scan that `check-edition-boundary` runs excludes this folder,
  because the Claude adapter documents a user's own `.claude/`.

## Swift and Rust mapping

None. The lane has no Swift or Rust code. The Swift packager and the Swift and
Rust installers consume its text; their parity is owned and tested in those
lanes.

## Validation

All through `make`, from the repository root:

```bash
make test-one DIR=distribution/plugin       # the gates on this folder (pytest; 95 passed on 2026-10-14)
make packager-regen                         # after any teaching edit; commit its output
```

The hook tests live in `apps/moot-agent-skills/tests/integration/` (integration
group: they use temp dirs, state files and subprocesses): a `test_<module>.py`
for each hook module tested on its own, `test_agent_skills_hooks.py` for what
stays in `moot_hooks.py`, `test_moot_update_check.py` for the update check,
`test_context_meter_tail_read.py` for the context meter's tail read,
`test_shipped_hooks.py`, which runs the integration tests against the composed
files in `claude/.claude/hooks/`, `test_compose_hook.py`, which checks that
composing `hooks-src/` gives those files byte for byte, and the shared fixtures
`_hook_case.py` and `_update_check_case.py`; the unit-group
`tests/test_context_tail_read.py` tests the tail read's pure functions.
The packager's regeneration (`make packager-regen`, tooling's) writes the
shipped files. `tests/integration/compose_hook.py` is the zone's Python port of
its composer's output rules: the byte check's oracle, and, since the packager
cannot run inside this zone, how a `hooks-src/` change here recomposes the
shipped files in the same change (from `apps/moot-agent-skills`,
`python3 -I tests/integration/compose_hook.py hooks-src/moot_hooks.py >
claude/.claude/hooks/moot_hooks.py`, likewise `moot_update_check.py`). The
packager's next regeneration must write the same bytes; a difference is a
defect in the port. The tests are configured by
`apps/moot-agent-skills/pyproject.toml` (pytest, `testpaths = ["tests"]`).
They import the hooks from `hooks-src/` by path (from `claude/.claude/hooks/`
when `MOOT_HOOKS_DIR` names it), not the copies in `distribution/plugin`. Run
the unit group with `make test-one DIR=apps/moot-agent-skills` and the
integration group with
`make test-one DIR=apps/moot-agent-skills GROUP=integration`.

The packager's own tests, which also read this folder, run in the
maintainer tree. `make test-python` runs the unit lane only and does not
reach `distribution/plugin`; that package sits in the product lane
(`make test-product-python`).

## Doc drift

Found on 2026-10-14; re-checked 2026-11-24.

1. **The hooks are composed from `hooks-src/`.** `hooks-src/` is the
   hand-edited hook source. `claude/.claude/hooks/moot_hooks.py` and
   `moot_update_check.py` are its composed output: one file per entry module,
   with the sibling modules it uses inlined; `test_compose_hook.py` fails
   when they drift from `hooks-src/`. The packager's canonical hooks
   and `distribution/plugin/hooks/` follow at the packager's regeneration run
   (`make packager-regen`), which composes them from `hooks-src/`. Their
   checkpoint text (rungs 30, 50, 70 and 85) asks the model to file at the highest sensitivity of any material
   recalled under a grant and to name that sensitivity in the call; their
   recovery text says a handoff filed restricted or secret is read back only
   under the matching grant. The server files an omitted
   sensitivity as normal, whatever grant is live.
2. **v1 shared teaching still in tree.** The top-level `shared/*.md` files
   feed only the packager's v1 path, which the regeneration run does not
   take, and they still teach the `teachme` argument. `AI_START_HERE.md` also
   sends users to the v1
   `shared/MOOTX01_SESSION_RITUAL.md`. (`AI_START_HERE.md` is not owned
   here.)
3. **This guide publishes to the Community edition.** The edition boundary
   treats every `AGENTS.md` and `CLAUDE*.md` under this folder as shipped
   product, so a lane guide here reaches the public tree. Keeping it free of
   private paths is the current mitigation; whether the lane guide should be
   excluded is a boundary ruling.
4. **The plugin SPEC records behavior the code does not have.** The gaps are
   listed in `docs/_public/reference/PLUGIN_SPEC.md` § 10 (Known gaps). They
   are owned by the packager and installer lanes.
