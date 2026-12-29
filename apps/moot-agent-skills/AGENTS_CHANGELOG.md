# AGENTS changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from AGENTS.md on 2026-11-28

### 0.8.1 -- 2026-11-10

agent-a6693dda2a7f427f5 (moot-agent-skills)

### v0.8 -- 2026-11-08

Doc drift re-checked on 2026-11-08: item 1 also records the plugin copy's
further commit-match false positives, its no-network docstring and its
`memory`-key competing-entry check; item 2 no longer lists the corrected
README contents line; item 5 is removed because the generated banners no
longer name the maintainer-tree path. The internal map names
`moot_update_check.py` as the one hook that makes an external request.

### v0.7 -- 2026-10-24

Doc drift item 1: the self-heal in this copy prints the recovery message, and
resets `unknown_reported`, when it finds a missed compaction, before clearing
the flag.

### v0.6 -- 2026-10-24

Doc drift item 1 records that the context-meter self-heal and the grant-tier
checkpoint and recovery wording now agree with the plugin copy. The
parsed-tool-use, commit-match, pre-commit re-arm, competing-entry and
update-check differences remain; the source copies stay ahead on those fixes.

### v0.5 -- 2026-10-24

Validation names `test_agent_skills_hooks.py`. Doc drift item 1 records the
main-session-only stop check (handoff detection also counts subagent entries)
and the commit match's bare `sudo` / `time` prefixes and separated-value git
options, including its rejection of option values and other subcommands. The
plugin comparison notes its shared prefix matching and false positive for
`git log --grep=commit`.

### v0.4 -- 2026-10-18

The hook tests are described under Validation: `apps/moot-agent-skills/tests/`,
configured by its `pyproject.toml`, and Purpose names them. Invariant 5 states
that both hooks exit 0 on every failure path. The plugin SPEC and INTERFACE
paths point at `docs/_public/reference/`. The edition-boundary exclusion is
described by the target that runs it, not by its script. Doc drift: the
install-table and REFERENCES Copilot items are removed because those gaps are
closed; the gate-docstring item is removed because the docstring now says 92
operations; item 1 is restated (the Claude `moot_hooks.py` diverges from the
plugin copy in the sensitivity guidance, in `mode_context`, in parsed tool_use
detection, in the `git commit` match, in the pre-commit re-arm and in the
competing-entry scope; the Claude `moot_update_check.py` carries code fixes the
plugin copy lacks).

### v0.3 -- 2026-10-18

Comment review. Hook descriptions corrected: `moot_hooks.py` has one loopback
socket (the daemon probe), so "no network" became "no external network";
invariant 5 no longer claims `moot_update_check.py` exits 0 on every failure
(it does not yet). Doc drift item 1 corrected: divergence starts at line 70,
the plugin copy also has a self-heal block, and `moot_update_check.py` is not
identical to the plugin copy. Hook comments fixed in the same pass.

### v0.2 -- 2026-10-14

Private maintainer-tree paths replaced by role descriptions (the packager,
its teaching loader, its tests, the regeneration run), and the Claude rules
file listed relative to `.claude/`, so this published guide names no private
path. Points at the new `PLUGIN_SPEC.md` 0.2.0 and `PLUGIN_INTERFACE.md`
0.2.0. Doc drift re-checked: the "plugin tests join the python lane" item is
closed (the claim survives only in a commit subject, and Validation states
the lanes); items 7 and 8 are new; the rest stand. Item 7 numbers the SPEC
gaps BUG 1-7 to match `PLUGIN_SPEC.md` § 10, BUG 7 being the Rust installer's
missing Claude Code marketplace registration.

### v0.1 -- 2026-10-14

First lane guide.

## 0.8.2 -- 2026-11-28

- lmlsqlnnnuoyxukxzqzztxxupuprrlxr: moot-agent-skills: hook source split one module per symbol into hooks-src/, the shipped hooks are its composed output (same code as before), hook tests moved to the integration group with a test of the shipped files; the hook follows R-378 (an omitted sensitivity files as normal; the model's named tier is the only floor) and its stop reason names all six writeback tools; PLUGIN_INTERFACE names hooks-src/ as the hand-edited hook source
- olmznsrtrzrvwlqlusmptzwwxpkxosvy: moot-agent-skills: hooks-src drift test; drop unused re-exports and imports

## 0.8.3 -- 2026-12-11

- uomqwsysrmoyqrpzyzppqyskmxxzzopu: docs(moot-agent-skills): AGENTS.md names each plugin gate's own test file
