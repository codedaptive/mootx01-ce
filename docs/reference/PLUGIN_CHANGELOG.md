# PLUGIN changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from PLUGIN_INTERFACE.md on 2026-11-11

### 0.2.0 -- 2026-10-14

New document. Bob's ruling 2026-10-14: SPEC and INTERFACE share one version,
so this interface starts at 0.2.0 alongside `PLUGIN_SPEC.md` 0.2.0. Records
the canonical file schemas, the current host matrix, MCP entry shapes, the
selected-release artifact, the packager command line, the make targets, the
plugin repo, package tree, install map and install bundle layouts, the
adapter file layout, the Claude Code hook modes, the Codex hook events, the
error cases, and the conformance entry points. `capability.json`
`namespace` is recorded as declared metadata the packager does not read.

## Earlier entries, moved from PLUGIN_SPEC.md on 2026-11-11

### 0.2.1 -- 2026-11-10

plugin-spec-teaching-list (orc)

### 0.2.0 -- 2026-10-14

Re-verified against the packager, the installer ports, and the plugin gate
suite. Bob's ruling 2026-10-14: SPEC and INTERFACE share one version, so
this document and the new `PLUGIN_INTERFACE.md` both land at 0.2.0.
Additive: new § 3.1 (teaching composition from `apps/moot-agent-skills/`),
invariants I-7 to I-9, contracts B-5 and B-6, conformance C-8 to C-11 (the
name, skill drift, skim, and catalog parity gates). Corrected in place: the
§ 2 pipeline (full canonical directory, teaching source, plugin-repo output,
both embedded bundles, v2-only regeneration); the host count (ten rows, not
nine); `xcode` is `ideConfig`, not `manifestBundle`; every family gets a
package directory; Mode 2 writes the per-host composed skill; Mode 3 falls
back for `ideConfig` as well as `moduleCode` and uses
`mootx01-plugin-<host-id>` under `~/.agents`; the `MOOT.md` location; the
`--no-daemon` downgrade; C-1 covers hook and teaching files; B-3 no longer
cites a stage number the diagram never had; § 9 points platform
registration at the installer and states that `INSTALLER_INTERFACE.md` does
not yet specify it. Three statements were corrected to match what both the
code and the original intent describe: the Mode 1 `MOOT.md` location
(§ 5), the Mode 2 per-host composed skill (§ 5), and the C-3 command path
(`command.packagePath`). Behavior the code lacks was kept and recorded as
BUGs 1-7 in the new § 10 (Known gaps). Private maintainer-tree paths
replaced by role descriptions so the published copy names no private
path.

### 0.1.2 -- 2026-09-10

The pipeline diagram (§ 2) and § 5 named `EmbeddedArtifacts.swift` and
`install-bundle.json`, both deleted by the v2 surface migration. Corrected
to the v2 artifacts the binary actually embeds: `EmbeddedArtifactsV2.swift`
and `install-bundle-v2.json`. No contract change.

### 0.1.1 -- 2026-08-26

Hedging-vocabulary sweep (Bob ruling 2026-08-25): normative prose now states facts as facts. No contract change.

---

*End of MOOTx01 Plugin Distribution Specification.*

## 0.2.2 -- 2026-11-11

- 2026-11-11 — doc-level-restate-2 (R-205, R-351, R-352, R-353, S-462): The rulings register restates the dropped document levels and lands R-351 (Doc-Level lines), R-352 (ARIA_LEXICON trust values) and R-353 (first-promote figures, counted over the first promotion's range: 2,336 first-parent commits of which 813 merges in total and 30 on the first-parent line; 1,186 reached only through second parents); R-205 item 3 names which ruling item removes each source scan. No code change.

## 0.2.3 -- 2026-11-12

- 2026-11-12 — agent-aebe2e41367107d32 (no K or R id): the plugin spec's C-11 and the plugin interface's conformance list say what the catalog parity test scans, name the hook-output test that checks the tool names the hooks print, and cite review rules 36-39 for the hook source; documentation only, patch.

## 0.3.0 -- 2026-11-28

- lmlsqlnnnuoyxukxzqzztxxupuprrlxr: moot-agent-skills: hook source split one module per symbol into hooks-src/, the shipped hooks are its composed output (same code as before), hook tests moved to the integration group with a test of the shipped files; the hook follows R-378 (an omitted sensitivity files as normal; the model's named tier is the only floor) and its stop reason names all six writeback tools; PLUGIN_INTERFACE names hooks-src/ as the hand-edited hook source
- stpmpryomzwullxmnoxvnmrvmkqzspuz: orc: EDITION_BOUNDARY lists the ProductDock integration tests and apps/mootx01/docs as EE-only (matches community-export.json); PLUGIN_SPEC names apps/moot-agent-skills/hooks-src/ as the hook script source, C-11 cites the hook-output test in the integration group and states the four hook code-shape requirements plainly; PLUGIN_INTERFACE § 8 the same path; public twins rebuilt for b385b4f6ae (556/0)

## 0.3.1 -- 2026-12-09

- nmnqlovxkzqxwxwolmmqvuomlouupztk: land nmnqlovxkzqxwxwolmmqvuomlouupztk (zone/orc)

## 0.3.2 -- 2026-12-14

- wvxzxtlvlmrnxtmonrqwvxklwksuksnx: land wvxzxtlvlmrnxtmonrqwvxklwksuksnx (moot-agent-skills)
