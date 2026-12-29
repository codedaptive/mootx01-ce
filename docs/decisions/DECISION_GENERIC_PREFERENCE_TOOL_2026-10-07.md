---
title: "Decision: one generic estate preference tool pair, or one tool pair per setting"
version: 0.6.2
status: proposed
date: 2026-10-26
description: "Whether the next estate setting reaches MCP through a generic preference get/set pair rather than its own tool pair; artifact churn, permission tiers, the CLI-only Jev key (J1 B) and catalog identity."
question: "Does a new estate setting reach MCP through one generic preference get/set pair, or through its own tool pair?"
authors: MOOTx01 maintainers
relates_to:
  - docs/reference/GENIUSLOCUSKIT_SPEC.md (Estate preferences table)
  - docs/reference/ARIA_MCP_SPEC.md (Jev judge; the setting tool pairs)
  - docs/reference/INSTALLER_INTERFACE.md (the permission allow list)
supersedes: none
context:
  - every setting added to MCP so far has added its own status/set tool pair
  - the CLI's `preference` command reaches most settings; recall effort, candidate pick and the Jev rows have their own commands
---

# Decision: one generic estate preference tool pair, or one tool pair per setting

Raised in a review of the per-kind finder quality levels.
This record changes no code. It asks for a ruling before the next
estate setting reaches MCP.

## Context

Estate settings are wider than one table, and the CLI does not reach them through one command
either. `mootx01 preference get|set|list <key>` reaches:

- the provisioned on/off switches (`EstatePreferenceKey`: `fact_extraction`, `consolidation`,
  `contradiction_sweep`, `cross_encoder_routing`, `maintenance`, `adaptive_recall`,
  `fact_extractor`, `chest_contradiction_candidates`, `chest_recall_diversity`);
- two of the estate preferences table's closed rows, `fact_extraction.judge` and
  `fact_extraction.threshold_mode` (`PREFERENCE_TABLE_KEYS` / `preferenceTableKeys`);
- keyed families and other rows: `fact_extraction.level.<kind>`, `runtime_memory_budget_bytes`,
  `feature_preference.<taskId>`, `device_execution.<deviceId>.<taskId>`.

The table's other four closed rows (GENIUSLOCUSKIT_SPEC § Estate preferences table,
`EstatePreferenceRow`) have their own commands: `recall.effort` and `recall.candidate_pick` through
`mootx01 recall-effort` and `mootx01 candidate-pick`, and `fact_judge_jev.key` and
`fact_judge_jev.switch` through `mootx01 jev-judge`.

The Jev rows are the exception on MCP as well: setting the key and turning the judge on are
CLI-only; MCP can only turn the judge off and clear the key (`moot_jev_judge_set`). Some rows are
resource levers: an unasked write to `runtime_memory_budget_bytes` could starve the serve. So
"every key the CLI accepts" is the wrong set for an MCP tool.

MCP follows a different pattern: **one tool pair per setting**, a read `*_status` and a write
`*_set`. Today four such pairs set preference rows (a fifth, `moot_monitoring_status` /
`moot_monitoring_set`, sets no preference row):

- `moot_recall_effort_status` / `_set`
- `moot_recall_candidate_pick_status` / `_set`
- `moot_jev_judge_status` / `_set`
- `moot_fact_quality_level_status` / `_set`

## What one pair costs today (measured)

The reference is the change that added `moot_fact_quality_level_status` /
`moot_fact_quality_level_set`. It touched 37 files, 18 of
them outside the tests, so "about 15 regenerated artifacts" undercounts.

| Class | Files |
|---|---|
| Tool code, both ports | `AriaV2<Name>.swift`, `rust/src/v2/<name>.rs`, `v2/mod.rs`, `lib.rs` |
| Catalog and dispatch, both ports | `AriaV2SelectedCatalog.swift`, `AriaSurface.swift`, `ToolDispatch.swift`; `v2/catalog.rs`, `surface.rs`, `dispatcher.rs`, `tool_list.rs` |
| Mutation inventory (the Ask tier) | `ToolMutationInventory.swift`, `tool_mutation_inventory.rs` |
| Installer allow list (the Allow tier) | `MootInstallerCore/PermissionsWriter.swift`, `apps/mootx01/rust/src/core/permissions.rs` |
| Embedded installer artifacts (regenerated) | `Generated/EmbeddedArtifactsV2.swift`, `rust/src/embedded/install-bundle-v2.json` |
| Release registry (catalog identity pin) | `Registry/aria-v2-selected-release.json` |
| Plugin fixtures (recaptured) | four `plugin/tests/fixtures/` files (moot_help and tools_list, both ports), `test_v2_catalog_parity.py` |
| Conformance vectors | `aria_v2_argument_error_parity.json`, `aria_v2_frozen_refusal_calls.json`, `aria_v2_mission02_vectors.json` |
| Pinned tests | capability digest (both ports), surface selection, dispatch, memory tool env gate, tool projection, first-party catalog |

Each pair also moves the tool count, the catalog identity and every client's tool list. Every
pair is two more tools in the model's context.

## Options

### A. One generic pair: `moot_preference_get` (read) and `moot_preference_set` (write)

- **The argument is not named `key`.** J1 B (ARIA_MCP_SPEC § Jev judge, 5.28.0) forbids any
  catalog operation a key-shaped string argument (`key`, `api_key`, `secret`, `token`, names
  ending in `_key`, and the rest of that list), and both ports test it over the whole catalog
  (`AriaV2JevJudgeTests.isKeyShaped` / `is_key_shaped`). The pair names the row `setting`; this
  record does not propose amending that rule.
- `moot_preference_get { setting? }` returns one row, or every row the surface may show. It is a read
  (Allow tier).
- `moot_preference_set { setting, value }` is a write (Ask tier). The value is checked by the same
  table rules the CLI uses (`EstatePreferenceTable` / `estate_preference_table.rs`). An unknown
  key or value is refused and nothing is written. The table's own errors name the value (for
  example "invalid level '<value>' for fact kind '<kind>'"), so the tool re-words every table
  refusal without the value (see Refusals).
- **Artifact churn.** The pair is added once, at the same cost as one pair today. After that, a
  new row adds no tool, so the classes above stay unchanged: no tool code, catalog descriptor,
  mutation inventory or allow list entry, no regenerated installer artifact, no registry pin, no
  plugin fixture. The table, its spec and the `setting` argument's description change. If
  `setting` is an enum in the schema, the descriptor changes, which moves the identity
  (see Catalog identity below). If it is a string checked by the table, it does not.
- **Permission tiers.** These stay correct because there are two tools, not one. A single
  combined get/set tool would have to be one tier: if it is a write (Ask), every read asks too,
  and if it is a read (Allow), every write runs unasked. That is why this option is a pair.
  Neither tier can then differ per row: a row whose write must never be allowed, or whose read
  must ask, cannot be expressed inside the pair (see Key exposure).
- **Key exposure: the Jev key stays CLI-only (ruling J1 B, 2026-10-06; ARIA_MCP_SPEC § Jev judge;
  `AriaV2JevJudge.swift` / `v2/jev_judge.rs`).** Both tools reach only an explicit allowlist, the
  same list for get and set. The `fact_judge_jev.*` rows are absent from it, not redacted inside
  it, so neither `moot_preference_get {}` (every row) nor `moot_preference_get { setting:
  "fact_judge_jev.key" }` can ever return the key, and a secret-bearing row added later is
  unreachable until someone adds it on purpose. A denylist fails open: a row added later would be
  readable and writable unless someone remembered it. `moot_jev_judge_status` / `_set` (off and
  clear only) stay as they are and already report whether a key is set.
- **Keyed families.** A family such as `fact_extraction.level.<kind>` is allowed as a family with
  a validated suffix (a fact kind in the static `FactQualityLevelSetting.kinds` / `FactQualityLevelSetting::KINDS` list, the
  table's own check, which refuses `unknown fact kind`; the list is static so a level can be set
  before a finder package is installed and from MCP, which cannot see the package), never by
  prefix match, so a later row that happens to share the prefix is not let in.
- **Refusals.** The allowlist is checked before the table. An excluded key is refused exactly as
  an unknown key, so a caller cannot probe which keys exist. No refusal, argument error, audit
  entry or log line echoes the submitted value: a model prompted into `moot_preference_set { setting:
  "fact_judge_jev.key", value: "<secret>" }` must not put the secret into the transcript.
- **Gates for the change that builds it.** `moot_preference_get {}` and `{ setting: "fact_judge_jev.key" }`
  never contain the stored key bytes. `moot_preference_set { setting: "fact_judge_jev.key", value: "s"
  }` returns the standard unknown-key refusal, and `s` appears in neither the response nor the
  log. A family key whose suffix is outside `FactQualityLevelSetting.kinds` /
  `FactQualityLevelSetting::KINDS` is refused with the standard unknown-key refusal, which echoes
  neither the suffix nor the family.
- **Catalog identity.** The descriptors of `moot_preference_get` / `_set` enter the selected
  catalog once, and the catalog identity digest (`Registry/aria-v2-selected-release.json`,
  currently `cad5df36…c352`) moves once. After that it moves only when the pair's own descriptor
  changes. With an enum `setting` that includes every key change. With a string it excludes them,
  and the key list then lives in the tool's description text or in `moot_help`. Whether a
  description edit moves the digest is checked in the change that builds the pair.
- **Migration.** The existing `moot_recall_effort_*`, `moot_recall_candidate_pick_*` and
  `moot_fact_quality_level_*` pairs either stay (two ways to set one row) or are removed in the
  same change, which is a breaking change for any client prompt that names them. Under the No
  Bridges rule, keeping both is a bridge. The choice is part of this ruling (A1 or A2 below).

### B. Keep one pair per setting

- Every new setting pays the cost in the table above, in both ports.
- Each pair can carry its own tier and its own argument schema. A row whose write must never be
  allowed (the Jev key) is simply never given a set tool.
- The catalog identity moves on every new setting, and the tool count grows by two each time.

## Recommendation

**A, with one explicit key allowlist for both tools (families by validated suffix), a string
`setting` argument checked by the table, and the existing pairs removed in the same change (A2).**

- The CLI's `preference` command already has the generic shape for most settings, and the MCP
  rules are the table's.
- A pair keeps the Allow/Ask split.
- The allowlist keeps the Jev rows and the resource levers out by construction (J1 B), on the read
  side as well as the write side.
- The identity then moves once, not once per setting.

A1 (keep the old pairs beside the generic pair) is not recommended: it is a bridge.

**Binding after the estate-preference fold (GENIUSLOCUSKIT_SPEC 4.100.0).** The estate
settings (`EstateSettingKeys`: the nine switches, `fact_confidence_floor`, `modes_config`, the two
preferred-worker families) are now table rows. The table's `setSetting` / `set_setting` is a storage
primitive: it checks the key, not the value, bumps no recall generation, and admits a family by
prefix. A generic tool binds to the GLK verbs that own each setting (`provisionPreference`,
`provisionFactConfidenceFloor`, `provisionModesConfig`, the preferred-worker setters), never to the
table directly, and its allowlist is a declared per-key descriptor (key or family, suffix check,
value check, default, owning verb), not `EstateSettingKeys.contains`.

## Ruling needed

1. A or B.
2. If A: A1 (keep the existing pairs) or A2 (remove them in the same change; a breaking change to
   the tool list, released with a version note).
3. If A: is `setting` an enum in the schema (the model sees every key; the identity moves per key) or
   a string checked by the table (the identity is stable; the keys are listed in the description
   or `moot_help`)?

## Changelog

### 0.6.2 -- 2026-10-26

Team-process words reworded for publication (K-722).

### 0.6.1 -- 2026-10-13

Changelog wording: process references removed. No contract change.

### 0.6.0 -- 2026-10-07
A binding paragraph under the recommendation
says a generic tool binds to the owning GLK verbs and a per-key descriptor, never to the table's
settings primitive. No ruling changes; the record stays proposed.

### 0.5.0 -- 2026-10-07
Correctness review round 3: the front matter's context matches the body; a family key
with an unknown suffix gets the standard unknown-key refusal; both ports' names for the kind list.

### 0.4.0 -- 2026-10-07
Correctness review round 2: Context states which rows `mootx01 preference` reaches and
which have their own commands; a level key's suffix is checked against the static
`FactQualityLevelSetting.kinds` list, not the installed package; table refusals are re-worded
without the value.

### 0.3.0 -- 2026-10-07
Correctness review: the argument is `setting`, because J1 B forbids a key-shaped argument
such as `key` anywhere in the catalog; MCP's own Jev writes (off, clear) are stated; the setting
pair count names the monitoring pair; the reference change's test list is corrected.

### 0.2.0 -- 2026-10-07
Security review: one allowlist governs both tools, and secret rows are absent from it
rather than redacted; keyed families are allowed by a validated suffix; refusals never echo the
value and treat an excluded key as unknown; gates for the change that builds it. Context lists every
key the CLI accepts.

### 0.1.0 -- 2026-10-07
First draft. Status proposed.
