---
title: Plugin Interface
status: active
version: 0.3.2
date: 2026-12-14
description: Addressable surface of the MOOTx01 plugin distribution system - canonical source file schemas, the plugin packager command line, make targets, generated artifact paths and keys, the install map and install bundle, the per-host adapter file layout, and the Claude Code and Codex hook surfaces.
spec_type: kit
authors: MOOTx01 maintainers
package: Plugin
languages: [swift, rust, python]  # Swift packager and installer, Rust installer, Python hooks and gates
relates_to:
  - docs/reference/PLUGIN_SPEC.md             # behavioral contracts this surface must satisfy
  - docs/reference/INSTALLER_INTERFACE.md     # the installer CLI that consumes the bundle
  - apps/moot-agent-skills/                   # the per-host adapter library and teaching source
purpose: |
  Addressable surface of the plugin distribution system: what a maintainer
  edits (canonical files, teaching files), what they run (packager flags,
  make targets), what is generated and where (plugin repo, package tree,
  install map, embedded bundles), and what a user installs by hand (adapter
  files, hook wiring). The companion SPEC carries the behavior.
---

# Plugin Interface

The behavior behind every name here is in `PLUGIN_SPEC.md`. Section numbers
there are cited as `SPEC § n`.

The plugin packager is a maintainer tool that lives in the maintainer tree
and is not shipped in the Community edition. Its canonical data directory is
called "the canonical directory" below. Its outputs (`distribution/plugin/`
and the two embedded bundles under `apps/mootx01/`) and its teaching source
(`apps/moot-agent-skills/`) ship in both editions.

## § 1: Package layout

| Path | Edited by hand | Role |
|---|---|---|
| canonical directory | yes, except `hooks/moot_hooks.py` and `hooks/moot_update_check.py` (written by the packager regeneration) | `capability.json`, `platform-matrix.json`, body files, `LICENSE`, `plugin-repo/` (repo policy files copied into the plugin repo, § 4.1), `hooks/` (§ 2) |
| `apps/moot-agent-skills/` | yes, except `claude/.claude/hooks/moot_hooks.py` and `moot_update_check.py` (written by the packager regeneration) | teaching source and per-host adapters (§ 5) |
| `apps/moot-agent-skills/hooks-src/` | yes | the hook source, one module per function (with its private helpers) or constant table, beside the two entry modules, that the regeneration composes into those two hook files in the canonical `hooks/` and in `claude/.claude/hooks/` |
| `packages/kits/AriaMcpKit/Registry/aria-v2-selected-release.json` | no (ARIA registry owner) | selected-release artifact the regeneration run passes by default (§ 2.4) |
| `distribution/plugin/` | no, except `tests/` and `pyproject.toml` | plugin-repo output (§ 4.1) and the plugin gate suite |
| `apps/mootx01/Sources/MootInstallerCore/Generated/EmbeddedArtifactsV2.swift` | no | Swift copy of the install bundle (§ 4.4) |
| `apps/mootx01/rust/src/embedded/install-bundle-v2.json` | no | Rust copy of the install bundle (§ 4.4) |

Every generated tree carries a `.generated` sentinel file. Generated
`CHANGELOG.md`, `README.md`, TOML and YAML files start with a
`# GENERATED ... DO NOT EDIT` comment line.

## § 2: Canonical source schemas

Both JSON files are decoded with keys the decoder does not know ignored, so
annotation keys such as `server._securityDisposition` and the matrix `note`
never reach generated output.

### § 2.1: `capability.json`

| Key | Type | Required | Use |
|---|---|---|---|
| `name` | string | yes | manifest `name`, marketplace catalog `name` |
| `version` | string | yes | package version stamped into manifests and `CHANGELOG.md`; `--package-version` overrides it |
| `displayName` | string | yes | manifest `displayName`; Codex `interface.displayName` |
| `description` | string | yes | manifest `description` |
| `namespace` | string | yes | declared metadata; the packager decodes it and does not read it |
| `homepage` | string | no | manifest metadata |
| `repository` | string | no | manifest metadata |
| `license` | string | no | manifest metadata |
| `keywords` | [string] | no | manifest metadata (omitted when empty) |
| `author` | `{name, url?}` | no | manifest `author`, marketplace `owner` |
| `server` | `{id, url, env}` | yes | `id` is the server key and the binary name for proxy entries; `url` is the daemon's loopback endpoint; `env` (string map) is added to proxy entries |
| `skill` | `{id, name, description, body}` | yes | skill frontmatter; `body` names the canonical skill body file |
| `command` | `{id, name, description, body}` | no | slash command; `body` names its body file |
| `rule` | `{id, body}` | no | agent rule; `body` names the rule file (frontmatter included) |
| `readme` | string | no | README body file; `{{VERSION}}` is replaced with the package version |

### § 2.2: `platform-matrix.json`

Top level: `schemaVersion` (integer, `1`) and `hosts` (array of rows).

| Row key | Type | Values / meaning |
|---|---|---|
| `id` | string | host id; names the package directory and install-map entry |
| `displayName` | string | human name |
| `family` | string | `manifestBundle` \| `moduleCode` \| `ideConfig` (SPEC § 4) |
| `manifest` | object or null | `filename`, `format` (`json` \| `yaml`), `requiredFields` ([string]), `inlineMCP` (bool, optional) |
| `mcp.mapKey` | string | server-map key used in package and inline configs |
| `mcp.transport` | string | `httpTyped` \| `http` \| `httpServerUrl` \| `proxy` (§ 2.3) |
| `mcp.package` | MCP target or null | package-internal MCP file; null when inlined or absent |
| `mcp.user` | MCP target | the user-config target, copied into the install map |
| MCP target | object | `format` (`json` \| `toml` \| `yaml`), `path`, `mapKey` (optional), `serverKey` (optional server-key override; `claude-code` uses `memory`) |
| `skill` | object | `packagePath` (optional), `userPath`, `extraFrontmatter` (optional string map), `sidecarPath` and `sidecarKind` (optional; the one kind is `codexOpenAIYaml`) |
| `command` | object, optional | `packagePath` |
| `rules` | object, optional | `packagePath` |
| `hooks` | object, optional | `packagePath`, `wiring` (canonical file), `scriptsDir` (optional), `scripts` (optional [string]) |
| `distribution` | string | `marketplace-git`, `marketplace-review`, `git-install`, `cli-install`, `npm-config`, `plugin-import`; a `marketplace` prefix selects the host for root manifests and marketplace catalogs |
| `verification` | string | provenance note (`primary-docs`, `real-repos`, `partial-beta`) |
| `roadmap` | string | `"1.0"` \| `"1.1"` |

`manifest.requiredFields` and `verification` are recorded in the matrix; the
generator emits the same field set for every JSON manifest and does not read
either key.

Current rows:

| `id` | family | roadmap | manifest | transport | user MCP target (format, map key) | `skill.userPath` |
|---|---|---|---|---|---|---|
| `antigravity` | manifestBundle | 1.0 | `plugin.json` | httpServerUrl | `~/.gemini/config/mcp_config.json` (json, `mcpServers`) | `~/.gemini/config/skills/mootx01-memory/SKILL.md` |
| `claude-code` | manifestBundle | 1.0 | `.claude-plugin/plugin.json` | httpTyped | `~/.claude.json` (json, `mcpServers`) | `~/.claude/skills/mootx01-memory/SKILL.md` |
| `cline` | moduleCode | 1.0 | none | proxy | `~/.cline/mcp.json` (json, `mcpServers`) | `~/.cline/skills/mootx01-memory/SKILL.md` |
| `codex` | manifestBundle | 1.0 | `.codex-plugin/plugin.json` | http | `~/.codex/config.toml` (toml, `mcp_servers`) | `~/.agents/skills/mootx01-memory/SKILL.md` |
| `cursor` | manifestBundle | 1.0 | `.cursor-plugin/plugin.json` | http | `~/.cursor/mcp.json` (json, `mcpServers`) | `~/.cursor/skills/mootx01-memory/SKILL.md` |
| `gemini-cli` | manifestBundle | 1.0 | `gemini-extension.json` (inline MCP) | http | `gemini-extension.json` (json, `mcpServers`) | `~/.gemini/extensions/mootx01/skills/mootx01-memory/SKILL.md` |
| `github-copilot` | manifestBundle | 1.1 | `.plugin/plugin.json` | httpTyped | `~/.vscode/User/mcp.json` (json, `servers`) | `~/.agents/skills/mootx01-memory/SKILL.md` |
| `hermes` | moduleCode | 1.0 | `plugin.yaml` | proxy | `~/.hermes/config.yaml` (yaml, `mcp_servers`) | `~/.hermes/skills/mootx01-memory/SKILL.md` |
| `opencode` | moduleCode | 1.0 | none | proxy | `opencode.json` (json, `mcp`) | `~/.config/opencode/skills/mootx01-memory/SKILL.md` |
| `xcode` | ideConfig | 1.1 | `plugin.json` (inline MCP) | proxy | `~/Library/Developer/Xcode/CodingAssistant/ClaudeAgentConfig/mcp.json` (json, `mcpServers`) | `~/Library/Developer/Xcode/CodingAssistant/ClaudeAgentConfig/skills/mootx01-memory/SKILL.md` |

### § 2.3: MCP entry shapes by transport

| `transport` | JSON entry | TOML | YAML |
|---|---|---|---|
| `httpTyped` | `{"type":"http","url":<server.url>}` | `url = ...` | `type: http` + `url:` |
| `http` | `{"url":<server.url>}` | `url = ...` | `url:` |
| `httpServerUrl` | `{"serverUrl":<server.url>}` | `serverUrl = ...` | `serverUrl:` |
| `proxy` | `{"command":<server.id>,"args":["proxy"]}` plus `env` when non-empty | `command`, `args = ["proxy"]`, `[...env]` table | `command:`, `args: [proxy]`, `env:` |

The JSON entry sits at `{<mapKey>: {<serverKey or server.id>: entry}}`.
Inline manifests embed it at `<mcp.mapKey>` under `server.id`.

### § 2.4: ARIA selected-release artifact

```json
{ "ariaVersion": "v2", "catalogIdentity": "<sha256 hex>" }
```

`ariaVersion` is `v1` or `v2` and must match `--aria-version`. The bundle
identity is `mootx01/<ariaVersion>/<catalogIdentity>` (`legacy-v1` stands in
for the catalog identity when a v1 run carries no artifact).

## § 3: Command surface

### § 3.1: Packager command line

| Flag | Default | Meaning |
|---|---|---|
| `--canonical <dir>` | `Data/canonical` | canonical directory; the teaching root is resolved as `apps/moot-agent-skills` four levels above it |
| `--out <dir>` | `.out` | package-tree mode output (§ 4.2) |
| `--root-manifests <dir>` | none | root-manifest mode: discovery manifests only (SPEC B-6) |
| `--plugin-repo <dir>` | none | plugin-repo mode: flat multi-host repo (SPEC B-5) |
| `--package-version <v>` | `capability.json` `version` | version stamped into manifests and changelog |
| `--aria-version v1\|v2` | `v1` | packaged ARIA surface; selects the shared teaching body |
| `--aria-release-artifact <path>` | none | selected-release artifact; required for `v2` |
| `-h`, `--help` | | prints usage, exits 0 |

Mode selection: `--plugin-repo` wins over `--root-manifests`, which wins over
the default package-tree mode. Exit codes: `0` success, `64` usage error
(unknown argument, missing value, bad `--aria-version`), `1` any packager
error (§ 6). Each mode prints a short report (files written, packages, and,
in package-tree mode, the hosts pending a module and the roadmap-1.1 hosts).

### § 3.2: Make targets

| Target | Does |
|---|---|
| `make packager-regen` | the regeneration run: v2 plugin repo into `distribution/plugin/`, then the package tree and both embedded bundles. `REGEN_ARGS="--package-version <v>"` and `REGEN_ARGS="--aria-release-artifact <path>"` pass through |
| `make packager-build` | builds the packager (debug) |
| `make packager-bin-path` (also `packager-bin`) | prints the built packager binary path |
| `make plugin-fixtures-capture` | builds both `mootx01` ports and captures the catalog fixtures in `distribution/plugin/tests/fixtures/` over stdio against a scratch database |
| `make plugin-fixtures` | builds both ports and captures the same fixtures with an in-memory server |
| `make test-one DIR=distribution/plugin` | the plugin gate suite (pytest), including SPEC C-8 to C-11 |

The packager's own test suite runs in the maintainer tree. The regeneration
run does not refresh the catalog fixtures; the two fixture targets do.

## § 4: Generated artifacts

### § 4.1: Plugin repo (`distribution/plugin/`)

| File | Source host(s) |
|---|---|
| `.claude-plugin/plugin.json`, `.claude-plugin/marketplace.json` | `claude-code` |
| `.cursor-plugin/plugin.json`, `.cursor-plugin/marketplace.json` | `cursor` |
| `.codex-plugin/plugin.json`, `.codex-plugin/marketplace.json` | `codex` |
| `.plugin/plugin.json`, `.plugin/marketplace.json` | `github-copilot` |
| `plugin.json`, `mcp_config.json` | `antigravity` |
| `gemini-extension.json` | `gemini-cli` (inline MCP) |
| `.mcp.json` | `claude-code` (server key `memory`) and `codex`, written once |
| `mcp.json` | `cursor` |
| `.vscode/mcp.json` | `github-copilot` |
| `skills/mootx01-memory/SKILL.md` | neutral composed skill (SPEC § 3.1) |
| `commands/mootx01-start.md` | command body with `description` frontmatter and a title heading |
| `rules/mootx01-memory.mdc` | `cursor` |
| `hooks/hooks.json`, `hooks/moot_hooks.py`, `hooks/moot_update_check.py` | `claude-code` |
| `.codex/hooks.json` | `codex` |
| `CHANGELOG.md`, `README.md`, `LICENSE`, `SECURITY.md`, `.github/dependabot.yml`, `.github/workflows/codeql.yml`, `.generated` | shared |

The Codex manifest omits top-level `displayName` and pins
`"hooks": "./.codex/hooks.json"`, `"mcpServers": "./.mcp.json"`,
`"skills": "./skills/"`, and an `interface` object (`displayName`,
`shortDescription`, `longDescription`, `developerName`, `category`,
`capabilities`, `websiteURL`, `defaultPrompt`).

### § 4.2: Package tree (package-tree mode)

```
<out>/
  .generated
  install-map.json
  skills/_shared/SKILL.md            neutral composed skill (+ .generated)
  skills/<host-id>/SKILL.md          per-host composed skill (+ .generated, + sidecar)
  packages/<host-id>/...             per-host package (+ .generated)
```

Package contents per family are in SPEC § 4. In the current matrix:
`moduleCode` packages hold `SHIM_TODO.md` and the skill (Hermes also
`plugin.yaml`); `xcode` holds `plugin.json` and the skill; Codex adds
`skills/mootx01-memory/agents/openai.yaml`.

### § 4.3: `install-map.json`

| Key | Value |
|---|---|
| `schemaVersion` | `1` |
| `ariaVersion` | `v1` \| `v2` |
| `ariaBundleIdentity` | § 2.4 |
| `mode2SharedSkillPayload` | `"skills/_shared/SKILL.md"` |
| `hosts` | one entry per matrix row, sorted by `id` |

Host entry keys: `id`, `displayName`, `family`, `skillUserPath`
(`skill.userPath`), `mcpUserPath` (`mcp.user.path`), `mcpUserFormat`
(`mcp.user.format`), `mcpMapKey` (`mcp.user.mapKey`, else `mcp.mapKey`),
`roadmap`. The installers decode all eight (Swift `InstallMapHost`, Rust
`core::depth::InstallMapHost`).

### § 4.4: Install bundle

One JSON object, written compact with sorted keys:

| Key | Value |
|---|---|
| `schemaVersion` | `1` |
| `ariaVersion`, `ariaBundleIdentity` | copied from the install map |
| `installMap` | the install map (§ 4.3) |
| `packages` | `{"<host-id>/<relpath>": contents}` for every file under `packages/` |
| `skillMarkdown` | the neutral composed skill |
| `skillMarkdownByHost` | `{"<host-id>": composed skill}` for every install-map host |

The Rust installer includes `install-bundle-v2.json` verbatim. The Swift file
declares `public enum EmbeddedArtifactsV2` with
`public static let installBundleJSON: String` holding the same JSON as an
escaped string literal.

## § 5: Adapter file layout (`apps/moot-agent-skills/`)

| Folder | Files a user copies | Composed by the packager |
|---|---|---|
| `claude/` | `CLAUDE.md`; under `.claude/`: the rules file `rules/mootx01-memory.md`, `skills/{mootx01-memory,mootx01-plans}/SKILL.md`, `commands/{mootx01-start,prepare-for-compact,recover-from-compact,start-clean}.md`, `hooks/{moot_hooks.py,moot_update_check.py}`, `settings.json` | `CLAUDE.md` (wrapper for `claude-code`) |
| `codex/` | `AGENTS.md`, `.agents/skills/{mootx01-memory,mootx01-plans,mootx01-start,prepare-for-compact,recover-from-compact,start-clean}/SKILL.md`, `.agents/skills/mootx01-memory/agents/openai.yaml`, `.codex/hooks.json` | `AGENTS.md` (`codex`) |
| `gemini/` | `GEMINI.md` | `GEMINI.md` (`gemini-cli`) |
| `cursor/` | `.cursor/rules/mootx01-memory.mdc`, `.cursorrules` | `.cursorrules` (`cursor`) |
| `cline/` | `.clinerules/00-mootx01-memory.md` | that file (`cline`) |
| `github-copilot/` | `.github/copilot-instructions.md`, `.github/skills/mootx01-memory/SKILL.md` | `copilot-instructions.md` (`github-copilot`) |
| `roo/` | `.roo/rules/00-mootx01-memory.md`, `.roorules` | no |
| `windsurf/` | `.windsurf/rules/mootx01-memory.md`, `.devin/rules/mootx01-memory.md`, `.windsurfrules` | no |
| `continue/` | `.continue/rules/00-mootx01-memory.md` | no |
| `openai-agents/` | `system-prompt.md`, `developer-message.md`, `tool-contract.md` | no |
| `generic/` | `custom-instructions.md` | yes: the wrapper for every host without its own |
| `shared/` | `aria-v2/HOW_TO_USE_MOOTX01.md` (v2 shared body); top-level `*.md` (v1 shared body) | yes (SPEC § 3.1) |
| `hooks-src/` | none: hook source only | composed into `claude/.claude/hooks/moot_hooks.py` and `moot_update_check.py` (§ 1) |

Every client folder also carries a `README.md`. Top level: `README.md`,
`PLUGIN.MD`, `REFERENCES.md`, `AGENTS.md` (lane guide).

## § 6: Hook surfaces

### § 6.1: Claude Code (`moot_hooks.py`)

One script, mode in `argv[1]`. Plugin wiring runs
`python3 "${CLAUDE_PLUGIN_ROOT}/hooks/moot_hooks.py" <mode>`; the adapter's
`settings.json` runs `python3 "$CLAUDE_PROJECT_DIR/.claude/hooks/moot_hooks.py" <mode>`.
Every entry has a 10-second timeout.

| Mode | Event | Matcher |
|---|---|---|
| `session` | `SessionStart` | `startup\|resume\|clear\|compact` |
| `context` | `UserPromptSubmit` | none |
| `precommit-check` | `PreToolUse` | `Bash` |
| `plan-approved` | `PostToolUse` | `ExitPlanMode` |
| `plan-filed` | `PostToolUse` | `mcp__.*__moot_file_memory` |
| `precompact` | `PreCompact` | `auto\|manual` |
| `stop` | `Stop` | none |

`moot_update_check.py` (no mode argument) runs on `SessionStart` with matcher
`startup|resume`.

### § 6.2: Codex (`.codex/hooks.json`)

Each entry is one shell command that tries, in order, `$MOOTX01_BIN`,
`~/.mootx01/bin/mootx01`, `~/.local/bin/mootx01`,
`/opt/homebrew/bin/mootx01`, `/usr/local/bin/mootx01`,
`/home/linuxbrew/.linuxbrew/bin/mootx01`, `/usr/bin/mootx01`, and execs the
first executable one as `mootx01 codex-hook <Event>`; with none found it
exits 0.

| Event (`codex-hook` argument) | Matcher | Timeout (s) |
|---|---|---|
| `SessionStart` | `startup\|resume\|clear\|compact` | 3 |
| `UserPromptSubmit` | none | 3 |
| `PostToolUse` | `mcp__mootx01__.*\|moot_.*` | 2 |
| `PreCompact` | `manual\|auto` | 2 |
| `PostCompact` | `manual\|auto` | 2 |
| `Stop` | none | 2 |
| `SessionEnd` | `other` | 2 |

The adapter copy, the canonical Codex wiring, and the plugin repo's
`.codex/hooks.json` are the same file.

## § 7: Errors

Packager (`PackagerError`, printed as `moot-packager: <description>`, exit 1):

| Case | Description |
|---|---|
| `missingFile(path)` | `canonical file not found: <path>` |
| `missingARIAReleaseArtifact(version)` | v2 requested with no selected-release artifact |
| `decode(name, underlying)` | `failed to decode <name>: <error>` |
| `invariant(message)` | skill body with frontmatter, empty v1 shared teaching, artifact version mismatch, unknown MCP format, manifest format or sidecar kind, path escaping the output root, a `plugin-repo/` file at a path the packager generates (`.generated`, `CHANGELOG.md`, `README.md`, `LICENSE` or an emitted host file) |

Installer bundle decoding (`InstallBundleError`, Swift): `ariaReleaseMismatch`
(bundle `ariaVersion` differs from the executable's ARIA surface) and
`missingAriaBundleIdentity` (a non-v1 bundle without an identity).

## § 8: Conformance test entry points

- Plugin gate suite, `make test-one DIR=distribution/plugin`:
  `TestV2CatalogParity` (`tests/test_v2_catalog_parity.py` and
  `tests/test_v2_catalog_mutations.py`), `TestFixtureProvenance`
  (`tests/test_v2_fixture_provenance.py`), `TestV2MemoryEnvelope`
  (`tests/test_v2_memory_envelope.py`), `TestSkillDriftGate`
  (`tests/test_skill_drift_gate.py`), `TestAgentSkillsNameGate`
  (`tests/test_agent_skills_name_gate.py`) and `TestSkimDepthGate`
  (`tests/test_skim_depth_gate.py`), plus the hook tests in
  `tests/test_moot_hooks.py`, `tests/test_plan_capture.py`,
  and `tests/test_context_meter.py`. In the plugin's integration group:
  `tests/integration/test_hook_output_tool_names.py` (`TestHookOutputToolNames`).
- Packager tests (maintainer tree): `generationIsDeterministic`,
  `installMapCoversEveryHost`, `emitsChangelogAndReadme`,
  `geminiInlinesMCPInManifest`, `noGeneratedManifestShipsBareServeStdio`,
  `noCodexHookCommandResolvesViaBarePATH`,
  `rootManifestsEmitsMarketplaceDiscoveryFiles`, `rejectsPathTraversal`,
  `v2RequiresRegistryOwnedReleaseArtifact`,
  `embeddingReadsEveryHostPayloadAndNeutralSharedPayload`, among others.

## § 9: Examples

Regenerate everything after a teaching or canonical edit, then prove the gates:

```bash
make packager-regen
make test-one DIR=distribution/plugin
```

Regenerate at an explicit package version without editing `capability.json`:

```bash
make packager-regen REGEN_ARGS="--package-version 1.2.3"
```
