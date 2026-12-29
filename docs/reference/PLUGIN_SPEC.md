---
title: MOOTx01 Plugin Distribution Specification
version: 0.3.1
status: active
date: 2026-12-14
description: "Behavioral specification for the MOOTx01 plugin packaging and distribution system: the canonical source, the teaching composition, the packager, the three install modes, the platform family taxonomy, and conformance requirements for generated packages."
spec_type: protocol
authors: MOOTx01 maintainers
relates_to:
  - docs/reference/PLUGIN_INTERFACE.md        # the addressable surface: schemas, flags, targets, artifact paths
  - docs/reference/INSTALLER_INTERFACE.md     # the installer that consumes generated packages
  - apps/moot-agent-skills/                   # the per-host adapter library and the teaching source
---

# MOOTx01 Plugin Distribution Specification

The MOOTx01 plugin system is how the ARIA MCP server and its companion skill
reach agentic coding hosts. A single canonical source drives a matrix-driven
generator (the plugin packager, a maintainer tool not shipped in the Community
edition) that emits a distinct, host-compliant package for each supported
host. The `mootx01` installer binary embeds the generated packages and
materializes them at install time according to the user's chosen depth.

The addressable surface (file schemas, packager flags, make targets, artifact
paths, install-map keys, adapter layout, hook modes) is in
`PLUGIN_INTERFACE.md`. This document carries the behavior that surface must
satisfy.

## § 1: What this spec defines

- The canonical source schema (`capability.json`, `platform-matrix.json`, body files)
- The teaching composition: how the shipped skill text is assembled from `apps/moot-agent-skills/`
- The platform family taxonomy and what each family requires in a conforming package
- The three install modes and their behavioral contracts
- The packager's generation invariants
- Conformance requirements for the generator, the installer, and the teaching gates

This specification does NOT define:

- Type signatures, file schemas, and command-line flags: see `PLUGIN_INTERFACE.md`
- Per-host submission procedures or external marketplace policies
- Installer CLI flags: see `INSTALLER_INTERFACE.md`

## § 2: Position in the system

```
canonical/ (packager data, maintainer tree only)   ← authoritative source
    capability.json                   capability + marketplace metadata
    platform-matrix.json              one row per host
    skill-mootx01-memory.body.md      skill body used only when no teaching root is given
    command-mootx01-start.body.md     command body
    rule-mootx01-memory.body.mdc      rule body (Cursor-specific frontmatter)
    readme-plugin.body.md             package README body ({{VERSION}} placeholder)
    LICENSE                           license text for the plugin repo
    plugin-repo/                      repo policy files (SECURITY.md, .github/dependabot.yml, .github/workflows/codeql.yml), copied into the plugin repo
    hooks/                            per-host hook wiring + composed hook scripts (§ 3)
apps/moot-agent-skills/                            ← teaching source (published)
    hooks-src/                            hook script source: one entry per hook + its sibling modules
    shared/aria-v2/HOW_TO_USE_MOOTX01.md  shared v2 teaching body
    generic/custom-instructions.md        generic wrapper
    six host wrappers                     claude-code, cline, codex, cursor, gemini-cli, github-copilot
ARIA selected-release artifact                     ← catalog identity (v2 only)
        │
        ▼ plugin packager (maintainer tool, deterministic)
        ├── plugin-repo mode  → distribution/plugin/          flat multi-host plugin repo
        └── package-tree mode → <out>/
                skills/_shared/SKILL.md      neutral Mode-2 payload
                skills/<host-id>/SKILL.md    per-host Mode-2 skill drops (all hosts)
                packages/<host-id>/...       per-host package trees (all hosts)
                install-map.json             destination map consumed by the installer
                    │
                    ▼ bundle embedding step (same regeneration run)
            apps/mootx01/Sources/MootInstallerCore/Generated/EmbeddedArtifactsV2.swift
            apps/mootx01/rust/src/embedded/install-bundle-v2.json
                    │
                    ▼ EE→CE sync gate
                    ▼ mootx01 install (at user machine)
~/<host-config>/                       Mode 1: MCP wired only
~/<host-skills>/mootx01-memory/        Mode 2: + skill drop
~/<host-plugin-root>/mootx01-plugin/   Mode 3: + full package materialized
```

The regeneration run (`make packager-regen`) emits the ARIA v2 surface only.
It writes the plugin repo into `distribution/plugin/` without deleting
hand-maintained siblings (the `tests/` folder survives), and writes both
embedded bundles from one package tree so the Swift and Rust copies are
byte-sourced from the same output.

**Depends on:** the plugin packager, `MootInstallerCore` and the Rust
installer (`apps/mootx01`), the ARIA v2 operation catalog (selected-release
artifact), `LatticeLib` (FDC)

**Consumed by:** the ten host environments in the platform matrix (eight at
roadmap `1.0`, two at roadmap `1.1`) via the installer

## § 3: Canonical source

All generated output derives exclusively from the canonical directory (the
two JSON files, the files they reference, `LICENSE`, the `plugin-repo/`
policy files, and the per-host hook files), the teaching source in
`apps/moot-agent-skills/` (§ 3.1), the hook script source in
`apps/moot-agent-skills/hooks-src/`, and the ARIA selected-release artifact.
No generation logic may introduce content that is not traceable to those
inputs.

`capability.json`: One object describing the MOOTx01 capability:
`name`, `version`, `displayName`, `description`, `namespace`, marketplace
metadata (`homepage`, `repository`, `license`, `keywords`), `author`,
`server` (launch descriptor: `id`, loopback `url`, `env`), `skill` (with
`body` ref), `command` (with `body` ref), `rule` (with `body` ref), and
`readme` (README body ref). `version` is the single source of the package
version; the packager stamps it into every manifest unless a version
override is passed.

`platform-matrix.json`: `schemaVersion` plus an array of host rows, one per
supported host. Each row carries: `id`, `displayName`, `family` (one of the
three families in § 4), `manifest` (null for hosts with no manifest
concept), `mcp` (map key, transport, package and user targets), `skill`
(packagePath + userPath, optional extra frontmatter and sidecar), optional
`command` (packagePath), optional `rules` (packagePath), optional `hooks`
(package path, canonical wiring file, scripts), `distribution`,
`verification`, and `roadmap` (`"1.0"` | `"1.1"`).

Body files: Referenced by filename from the canonical dir. The skill body
must not contain YAML frontmatter (the packager composes frontmatter per
host). The command body is plain markdown. The rule body includes
host-specific frontmatter (Cursor `.mdc` format). The README body may carry
a `{{VERSION}}` placeholder that the packager replaces with the package
version. `LICENSE` is optional; when present it is emitted into the plugin
repo.

Hook files: each matrix row with a `hooks` field names its own canonical
wiring file and, optionally, script files. The packager copies them
verbatim into that host's package. A hook script is not edited in
`canonical/hooks/`: it is composed from its entry in
`apps/moot-agent-skills/hooks-src/` and the sibling modules the entry
imports (`moot-packager --compose-hook`), and the regeneration run writes
the composed script into `canonical/hooks/` and
`apps/moot-agent-skills/claude/.claude/hooks/`. Each hook still ships as
one file. An entry that imports no sibling composes to itself byte for
byte.

### § 3.1: Teaching composition

The skill text a user receives is composed from the teaching source in
`apps/moot-agent-skills/`, not from the canonical skill body. When the
packager runs with that teaching root (the regeneration run always does):

- The shared body is `shared/aria-v2/HOW_TO_USE_MOOTX01.md` for ARIA v2.
  For ARIA v1 the shared body is every top-level `shared/*.md` file in
  sorted name order, joined by a blank line. The regeneration run never
  selects v1.
- Six hosts carry a host wrapper: `claude-code` (`claude/CLAUDE.md`),
  `cline` (`cline/.clinerules/00-mootx01-memory.md`), `codex`
  (`codex/AGENTS.md`), `cursor` (`cursor/.cursorrules`), `gemini-cli`
  (`gemini/GEMINI.md`), and `github-copilot`
  (`github-copilot/.github/copilot-instructions.md`). Every other host uses
  the generic wrapper `generic/custom-instructions.md`.
- A host's teaching body is the shared body, a blank line, and the host's
  wrapper, each trimmed of leading and trailing newlines, ending in one
  newline.
- The neutral body is the shared body joined the same way with the generic
  wrapper. It is the Mode-2 payload installers fall back to, the plugin-repo
  skill, and the embedded bundle's `skillMarkdown`.
- Every composed skill carries frontmatter `name` and `description` from
  `capability.json`; per-host skills add the row's `skill.extraFrontmatter`
  keys in sorted order.

Missing teaching files fail the run (§ 8, C-1). Without a teaching root the
packager falls back to the canonical skill body for every host.

## § 4: Platform family taxonomy

Three families govern what a conforming package must contain. The packager
emits a package directory for every host row regardless of family; the
family decides its contents and whether the installer can materialize it at
Mode 3.

**`manifestBundle`**: The host's plugin system is file-based: a manifest
file plus content directories discovered by the host tooling. Conforming
packages MUST contain: the manifest at `manifest.filename`, the MCP config
at `mcp.package.path` (unless `inlineMCP: true`, in which case the MCP map
is embedded in the manifest), the skill at `skill.packagePath` (plus the
sidecar at `skill.sidecarPath` when the row names one), the command at
`command.packagePath` (when `command` is present in the matrix row), rules
at `rules.packagePath` (when `rules` is present), hook wiring at
`hooks.packagePath` and scripts under `hooks.scriptsDir` (when `hooks` is
present), `CHANGELOG.md`, and `README.md`. Current manifestBundle hosts:
`antigravity`, `claude-code`, `codex`, `cursor`, `gemini-cli`,
`github-copilot` (roadmap 1.1).

**`moduleCode`**: The host's plugin system requires a host-native code
module (Python `register(ctx)`, TypeScript `AgentPlugin`, or JS module) in
addition to content files. The packager emits the Mode-2 skill drop and a
package holding the skill, the manifest when the row has one, and a
`SHIM_TODO.md` explaining the gap; it does NOT emit a fake code shim.
Mode-2 fully delivers skill + MCP for these hosts without code. Current
moduleCode hosts: `cline`, `hermes`, `opencode`.

**`ideConfig`**: The host reads configuration from an IDE-managed path
rather than a git-installable package structure. Packages are emitted for
future use but distribution is IDE-mediated (`plugin-import`), not git or
marketplace. The installer does not materialize them; a plugin request
falls back to Mode 2. Current ideConfig hosts: `xcode` (roadmap 1.1).

## § 5: Three install modes

The installer supports three install depths, selected interactively or via
`--mode server|skills|plugin`. The embedded `install-bundle-v2.json` carries
the install map, the composed skills, and the full package tree for every
host. Both installer ports (Swift `MootInstallerCore`, Rust `core::depth`)
implement the depth contract below; where a port falls short of it, § 10
records the gap.

**Mode 1: `server`:** Wire the MCP server entry into the host's config
file and write `MOOT.md` into the Claude Code instructions directory
(`~/.claude/MOOT.md`, or `.claude/MOOT.md` under the working directory with
`--location local`), only when that file is absent. No skill or plugin
content is copied. MCP tools are immediately available to the AI client.

**Mode 2: `skills`:** Everything in Mode 1, plus write the host's composed
`SKILL.md` (the bundle's per-host skill, or the neutral `skillMarkdown`
when the bundle carries none for that host) to the host's user skill path
(`skillUserPath` from the install map), backing up any existing file first.
The skill activates implicit invocation in the host based on the
description field.

**Mode 3: `plugin`:** Everything in Mode 1, plus materialize the full
package tree from the embedded bundle to the host's plugin directory. For
`manifestBundle` hosts this delivers the manifest, MCP config, skill,
command, rules, hooks, changelog, and README as a complete plugin package.
For `moduleCode` and `ideConfig` hosts the installer falls back to Mode 2
automatically and prints the ceiling reason. The package is materialized at
the path derived from `skillUserPath`: three levels up (the host plugin
root), `mootx01-plugin` subdirectory; when that root is `~/.agents`, which
more than one host reads, the subdirectory is `mootx01-plugin-<host-id>` so
two hosts never overwrite each other. An existing plugin directory is
backed up and replaced. For Claude Code the installer also registers and
enables the package as a directory marketplace in Claude Code's settings;
for Codex it registers the package through the Codex command line.

Mode 3 is the default: `--yes` and an empty answer at the depth prompt both
resolve to it. The installer detects host presence and applies the deepest
supported mode for each detected host. `--no-daemon` (direct stdio wiring)
lowers a plugin request to Mode 2, because a plugin owns its MCP connection
through the resident daemon.

## § 6: Invariants

**I-1:** Generation is deterministic. Identical canonical source inputs
produce byte-identical output trees across runs and machines.

**I-2:** All generated content traces to the canonical source. No generation
logic may introduce data (strings, paths, metadata) not present in
`capability.json`, `platform-matrix.json`, the referenced body and hook
files, the hook script source (§ 3), the teaching source (§ 3.1), or the
selected-release artifact.

**I-3:** The embedded install bundle is a faithful copy of the most recent
packager output. The EE→CE sync gate is the only path by which bundle
content changes.

**I-4:** The packager never emits a code shim for `moduleCode` hosts. A
`SHIM_TODO.md` is emitted instead.

**I-5:** Mode-2 fallback for `moduleCode` hosts is silent at the MCP/skill
level, the user receives a full skill experience without requiring the
unimplemented shim.

**I-6:** Manifest JSON fields are emitted with deterministic key ordering
(sorted keys, pretty-printed, no escaped slashes).

**I-7:** ARIA v2 packaging requires the selected-release artifact, and the
artifact's `ariaVersion` must equal the requested version. Every v2 output
carries `ariaBundleIdentity` = `mootx01/<ariaVersion>/<catalogIdentity>`.
The packager never constructs or exports an operation catalog.

**I-8:** No generated MCP entry launches a bare `mootx01 serve` stdio
process. HTTP-capable host schemas wire the resident daemon's loopback URL;
schemas that cannot express HTTP use the `mootx01 proxy` command instead.

**I-9:** Every file the packager writes resolves inside its output root. A
write whose host id or path escapes the root is rejected and the run fails.

## § 7: Behavioral contracts

**B-1:** Adding a new host requires only a new row in `platform-matrix.json`
and a re-run of the packager. No Swift or Rust code changes are required in
the generator for hosts that fit an existing family.

**B-2:** A `roadmap: "1.1"` host row is generated by the packager but not
embedded in the installer bundle until the roadmap milestone ships. The
packager emits it to `.out/` as a design-time artifact.

**B-3:** The packager regeneration step is a required
prerequisite before any CE-side bundle update. The EE→CE sync gate blocks
bundle updates that were not produced by the packager from the canonical
source.

**B-4:** `CHANGELOG.md` and `README.md` are emitted for every
`manifestBundle` and `ideConfig` package. They are not emitted for
`moduleCode` packages (which receive `SHIM_TODO.md` instead).

**B-5:** Plugin-repo mode writes only `manifestBundle` hosts that carry a
manifest. Files that several hosts target at the same path are written
once. It adds one `marketplace.json` beside each marketplace-distributed
host's manifest, plus `CHANGELOG.md`, `README.md`, and (when the canonical
directory has one) `LICENSE` at the repo root. Every file under the canonical
`plugin-repo/` directory (`SECURITY.md`, `.github/dependabot.yml`,
`.github/workflows/codeql.yml`) is copied verbatim to the same relative path
in the repo. A `plugin-repo/` file whose path is one the packager generates
(`.generated`, `CHANGELOG.md`, `README.md`, `LICENSE`, or any host file)
stops the build with an invariant error; nothing is overwritten. The repo's
skill is the neutral composition (§ 3.1).

**B-6:** Root-manifest mode writes only the discovery manifest of each host
whose `distribution` begins with `marketplace` and whose row carries a
manifest, at that manifest's filename. It writes no skill, MCP config, or
install map.

## § 8: Conformance requirements

**C-1:** The packager MUST load `capability.json`, `platform-matrix.json`,
all referenced body and hook files, and (with a teaching root) the shared
teaching body, the generic wrapper, and the six host wrappers, and fail with
`PackagerError.missingFile` if any are absent.

**C-2:** For every host row where `manifest.inlineMCP` is `true`, the
generated manifest MUST embed the MCP server map and a standalone MCP config
file MUST NOT be written.

**C-3:** For every host row where `command` is non-nil and `commandBody` is
loaded, the command file MUST be present in the generated package at
`command.packagePath` (`commands/<commandId>.md` in the current matrix).

**C-4:** For every host row where `rules` is non-nil and `ruleBody` is
loaded, `rules/<ruleId>.mdc` (or the path in `rules.packagePath`) MUST be
present in the generated package.

**C-5:** The install-map MUST contain one entry per host row, and each entry
MUST include `skillUserPath`, `mcpUserPath`, `mcpUserFormat`, `mcpMapKey`,
and `roadmap`.

**C-6:** The determinism test (`generationIsDeterministic`) MUST pass: two
sequential runs of `Generator.generate(into:)` with identical inputs MUST
produce byte-identical file trees.

**C-7:** Marketplace metadata fields (`homepage`, `repository`, `license`,
`keywords`) from `capability.json` MUST be present in every JSON manifest
for `manifestBundle` hosts where those fields are non-nil.

**C-8 (name gate):** Every `moot_<name>` token in every file under
`apps/moot-agent-skills/` MUST be an operation in the v2 catalog fixture,
except the hook module names `moot_hooks` and `moot_update_check` and the
prose prefix `moot_lens`. The gate reads its packager-composed teaching
files from the shared list
`distribution/plugin/tests/fixtures/v2-teaching-files.json`, and the
packager unit test `LoaderTeachingSetTests` checks that the teaching loader
reads exactly that list. Gate:
`TestAgentSkillsNameGate.test_agent_skills_tool_names_are_catalog_members`.

**C-9 (skill drift gate):** The plugin repo's
`skills/mootx01-memory/SKILL.md` MUST equal the Rust bundle's
`skillMarkdown`, compared without trailing newlines. Gate:
`TestSkillDriftGate.test_skill_md_matches_embedded_bundle`.

**C-10 (skim gate):** Every shipped skill copy (the plugin repo skill, the
bundle's `skillMarkdown`, every `skillMarkdownByHost` entry, every packaged
`mootx01-memory/SKILL.md`, and the Swift embedded copy) MUST contain one
paragraph naming `moot_memory_get`, `skim`, `complete`, and
`budgetHonored`. Gate:
`TestSkimDepthGate.test_packaged_skill_documents_skim_depth_on_memory_get`.

**C-11:** Every tool name, argument key, and result field that the plugin
skill, command, rule, and hook files use MUST exist in the v2 catalog
fixtures captured from both ports, and the Swift and Rust catalogs MUST be
identical. `TestV2CatalogParity` checks tool names in the skill, command, and
rule files and `hooks.json`, and argument keys and result fields in the three
markdown files. It does not check the hooks' argument keys one by one:
hooks.json binds the plan-filed hook to `moot_file_memory`, and for each port
that hook is called through `moot_hooks.main` with a call whose keys are all
in that port's catalog, and must file the pending plan
(`test_plan_filed_hook_files_a_catalog_moot_file_memory_call`).
`TestHookOutputToolNames` (`tests/integration/test_hook_output_tool_names.py`,
the integration group) runs `moot_hooks.main` for the `context` rungs 30, 50,
70, and 85, `session` startup and compact, `stop`, and `plan-approved`, and
requires each `moot_*` name the hook prints to be in both catalogs. The hook
source also MUST meet four code-shape requirements that no test checks: a
`moot_*` name in a hook comment or docstring names a real v2 tool, the source
spells no v1 token, never uses `teachme` as an argument key or call target,
and names `moot_update_memory` with the key `memory_id`, never `id`.

C-8 through C-11 run in `make test-one DIR=distribution/plugin`, except
`TestHookOutputToolNames`, which runs with the plugin's integration group.

## § 9: Out of scope

- Per-host marketplace submission procedures → external to this repo
- Installer CLI command surface → see `INSTALLER_INTERFACE.md`
- Mode-3 platform registration (Claude Code marketplace settings, the Codex
  plugin command) → installer behavior, not yet specified in
  `INSTALLER_INTERFACE.md` (a gap owned by the installer documents); out of
  scope for the packager
- `moduleCode` native shim generation → future work; each generated
  `SHIM_TODO.md` names what that host's module requires

## § 10: Known gaps

Behavior this specification states that the code does not yet have. The
specification text stands; each gap is owned by the lane named and closes by
changing the code, not this document.

- **BUG 1:** roadmap-1.1 hosts are embedded in the installer bundle (B-2
  says they are not). Owner: packager.
- **BUG 2:** the EE→CE sync only warns about a stale bundle and checks
  retired bundle filenames (B-3 says it blocks). Owner: packager.
- **BUG 3:** the `ideConfig` package gets no `CHANGELOG.md` or `README.md`
  (B-4). Owner: packager.
- **BUG 4:** the packager writes fixed text of its own into the changelog,
  the marketplace catalog, the Codex manifest and sidecar, and
  `SHIM_TODO.md` (I-2). Owner: packager.
- **BUG 5:** the Rust installer writes no `MOOT.md` (§ 5 Mode 1). Owner:
  installer.
- **BUG 6:** nothing in the plugin path depends on `LatticeLib` (§ 2).
  Owner: packager.
- **BUG 7:** the Rust installer does not register the Claude Code
  marketplace (§ 5 Mode 3). Swift registers and enables the package
  (`MootInstallerCore/InstallDepth.swift` 516-519,
  `registerClaudeCodeMarketplace`; `extraKnownMarketplaces` written at
  708-710); Rust `install_plugin` (`rust/src/core/depth.rs` 605-658)
  materializes the package and writes no Claude Code settings entry.
  Owner: installer.
