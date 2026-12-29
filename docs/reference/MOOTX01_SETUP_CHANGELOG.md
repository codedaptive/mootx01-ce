# MOOTX01_SETUP changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from MOOTX01_SETUP_INTERFACE.md on 2026-11-13

### 0.4.3 -- 2026-11-08

- Version moves with MOOTX01_SETUP_SPEC 0.4.3; no surface change.

### 0.4.2 -- 2026-11-08

- The suite holds 46 tests (34, 7, 5). Nine ConvergenceDepthTests rows
  pinning MootInstallerCore plugin-ownership and direct-entry sub-rules are
  gone; those rules belong to MootInstallerCore and are tested there (R-338).
  No surface change.

### 0.4.1 -- 2026-10-27

- Prose-only version synchronization with MOOTX01_SETUP_SPEC 0.4.1, which
  clarifies the attribution wording of two ruling references. No surface,
  behaviour or test-table change.

### 0.4.0 -- 2026-10-24

- Version moves with MOOTX01_SETUP_SPEC 0.4.0 (ruling S-53 closes BUG-7; ruling
  S-54 adds partial success).
- New member `SetupViewModel.isAlreadyWired(_:homeDirectory:)` (§ 4): a direct
  entry, or the plugin owns the connection through
  `PluginDetector.ownsConnection(clientID:homeDirectory:)`. `ClientItem.isAlreadyWired`
  and pre-selection use it. `ClientItem.isAlreadyWired` is decided by it, not by
  `MCPClient.wired(homeDirectory:)` alone.
- New member `SetupViewModel.clientItems(for:homeDirectory:)` (§ 4): the row
  builder `detect()` calls. It sets `isAlreadyWired` through `isAlreadyWired(_:homeDirectory:)`
  and pre-selection (`isSelected` = detected and not already wired) in one place.
- Removed member `SetupViewModel.pluginOwnedClients` (K-554). The app holds no
  copy of the client-to-plugin map. `convergenceDepth` calls the MootInstallerCore
  export (INSTALLER_INTERFACE 2.45.0).
- New case `ConvergenceOutcome.partial(reinstalled: [ConvergedClient], issue: [String])`.
  `convergenceOutcome(from:)` and `convergenceMessageLines(for:bundle:locale:)`
  produce and render it. `convergeAlreadyWired` logs the failed lines of `.issue`
  and `.partial`. No new localization key.
- Files read at `detect()`: the plugin files of § 3 are read there as well as by
  convergence (`isAlreadyWired`, SPEC S-5).
- The tests table gains rows for `isAlreadyWired`, `clientItems`, the plugin-owned
  convergence target, the `.partial` outcome in both directions, and its message
  lines. The suite count is 55 tests in three suites (43, 7, 5). Three
  existing failure tests keep their names, with fixtures in which every run
  fails.

### 0.3.0 -- 2026-10-24

- Version moves with MOOTX01_SETUP_SPEC 0.3.0 (every view label localized).
- New type `SetupText` (§ 4, SetupText): an enum of 22 cases, one per view
  label, with `key`, `resolve(bundle:locale:)` and
  `detectedClients(_:bundle:locale:)`.
- New resource `Resources/en.lproj/Localizable.stringsdict`, holding the
  one/other plural `setup.selecting.detected`. The 22 `SetupText` keys are added
  to `Localizable.strings` (§ 4, Strings).
- `SetupView` and `ClientRowView` render their labels through `SetupText`.
- The convergence-keys test is renamed to cover the setup keys and the plural.
  The `SetupTextTests` suite (five tests) is added; the suite count is 38 tests
  in three suites.

### 0.2.0 -- 2026-10-24

- Background convergence keeps each client at its own depth. The depth is
  `plugin` where the client's plugin owns the connection and `server`
  otherwise; it is never `skills`. The claude-code plugin must be installed
  and enabled; codex needs an enabled plugin in `config.toml` and a cached
  version (§ 2, § 3, § 4; `convergenceDepth`, `convergenceGroups`). Ruling R-94.
- Background convergence runs one `mootx01 install` per depth group, plugin
  group first, and returns a typed `ConvergenceOutcome`
  (`.reinstalled` or `.issue`).
- The outcome is shown on the selecting and complete screens, rendered by
  `convergenceMessage` from localized strings in
  `Resources/en.lproj/Localizable.strings` (§ 4, Strings). The package
  declares `defaultLocalization: "en"` and the resource bundle is copied by
  `distribution/macos/build-pkg.sh`.
- The `ConvergenceDepthTests.swift` suite (26 tests) is added; the
  `SetupViewModelTests` suite keeps its seven tests and names.
- The run loop is `runConvergence` (§ 4), which takes the install as a
  parameter. `convergeAlreadyWired` passes `runInstall`.
- `convergenceGroups` selects its rows through `convergenceTargetIDs(for:)`
  (§ 4), so that function has a production caller.
- A background convergence issue's failure lines are logged with default
  privacy and read as `<private>` in a shipped log (§ 4, Logging).

### 0.1.3 -- 2026-10-24

- Version moves with MOOTX01_SETUP_SPEC 0.1.3 (RULINGS R-2: one version for the
  pair). The only change in that release is the wording of the depth-picker
  comment at `SetupViewModel.swift:44-47`; the interface quotes no comment
  text and carries no source line references, so nothing here changed.

### 0.1.1 -- 2026-10-18

- The test suite's display name loses its mission tag, matching the renamed
  `@Suite` string. The interface carries no source line references, so none
  changed; the types, members and call sites were re-read against the code of
  2026-10-18 and match.

### 0.1.0 -- 2026-10-14

- First version, written from the code of 2026-10-14: launch contract
  (as the `.pkg` postinstall step performs it), subprocess contract
  (including every flag never passed, and exit 0 meaning the CLI finished),
  files read, types, products and targets, and the test suite. References
  SPEC Known defects BUG-1 and BUG-3 to BUG-7 and Ruling needed R-1 to R-4.

## Earlier entries, moved from MOOTX01_SETUP_SPEC.md on 2026-11-13

### 0.4.3 -- 2026-11-08

- BUG-4 records that the `daemonURL` comment now says it is never read; no
  behaviour change; version kept in step with INTERFACE 0.4.3.

### 0.4.2 -- 2026-11-08

- Version kept in step with INTERFACE 0.4.2 (test inventory only); no behaviour change.

### 0.4.1 -- 2026-10-27

- Prose-only attribution wording clarified; all existing identifiers and
  behaviour are unchanged.
- Version synchronized with MOOTX01_SETUP_INTERFACE 0.4.1.

### 0.4.0 -- 2026-10-24

- A client whose mootx01 plugin owns its connection is already wired (S-5),
  decided by `SetupViewModel.isAlreadyWired(_:homeDirectory:)` through
  `PluginDetector.ownsConnection(clientID:homeDirectory:)`, the same predicate
  convergence depth uses. Such a client shows **Already connected**, is not
  pre-selected (S-6), is a convergence target (S-8) and joins the plugin group
  (S-11). The check runs at detection, so the detection-time reads of the
  plugin files are now made in `detect()` as well as by convergence.
- Known defect BUG-7 is closed by ruling S-53 (settled ruling register). Its number is
  kept. `MCPClient.wired(homeDirectory:)` is unchanged.
- The app's copy of the client-to-plugin map is removed; the depth comes from
  the MootInstallerCore export (S-11; per K-554). The client-to-plugin map is
  read from the export only.
- Partial success (ruling S-54, settled by the documents): when one depth group
  succeeds and the other fails, the outcome is `.partial` (S-12). The window
  shows the reinstalled clients with the R-94 lines, then the issue lines of the
  failed group (S-13). Full success and full failure are unchanged.
- S-11 and S-8 now state that a plugin-owned client is a target in the plugin
  group, because it is already wired.
- No ruling R-1 to R-4, invariant or other known defect changed.
- The `SetupViewModel.swift` line citations are refreshed to the current file,
  and the S-6 and S-10 quotes match the current comments.

### 0.3.0 -- 2026-10-24

- Every label in the window is localized, not only the convergence lines. The
  heading, progress, picker and its hints, badges, footer, actions, completion
  and error screens are read through `SetupText` from
  `Resources/en.lproj/Localizable.strings` (S-13 to S-16; the action and screen
  labels are named in S-17 to S-21). The footer's client
  count is a plural in `Resources/en.lproj/Localizable.stringsdict`. English
  behaviour is unchanged: each label's English text is the text the window
  showed in 0.2.0.
- S-13 no longer limits localization to `setup.convergence.*`.
- No ruling, invariant, known defect or behavioural statement changed.

### 0.2.0 -- 2026-10-24

- Background convergence keeps each already-wired client at its depth (ruling
  R-94): `plugin` where the mootx01 plugin owns the
  connection (Claude Code: installed and enabled; Codex: enabled and cached),
  `server` otherwise. The targets run as up to two sequential `mootx01 install`
  subprocesses, plugin group then server group (S-10, S-11). The vault posture
  is unchanged.
- The convergence outcome is the typed `ConvergenceOutcome` (S-12) and is shown
  in the window on the selecting and complete screens, as localized lines
  (S-13). S-13 no longer states that the outcome is hidden.
- Known defects: BUG-2 is resolved by R-94 and is no longer a defect. R-2 is
  closed by R-94 (S-11, S-13, § 8 item 4, § 10).
- The run loop is `runConvergence` (S-10): it awaits each group's install in
  order, and the install is passed in, so the order, the vault flag and the
  failure combination are tested without spawning `mootx01`. Groups select
  their clients through `convergenceTargetIDs(for:)` (S-8).
- The failure lines of a convergence issue are logged with default OSLog
  privacy, so a shipped log shows them redacted as `<private>`. The window
  shows them in full (S-13).
- Source line references are refreshed to the code of 2026-10-24. Quotes of
  source comments that no longer exist are replaced with the current comments.

### 0.1.3 -- 2026-10-24

- The depth-picker comment at `SetupViewModel.swift:44-47` was rewritten to say
  once what the code does (the picker preselects the fullest depth and the user
  confirms it); S-15 and R-2 quote the new wording. No behavioural statement or
  ruling changed.

### 0.1.2 -- 2026-10-18

- BUG-7 now names the app's own purpose as the intent it contradicts: the
  window shows which clients are wired and pre-selects only the unwired ones
  (S-5, S-6, S-14). The convergence and install-command comments stay as
  supporting statements, with their line references refreshed. BUG-7 stays a
  defect; no behavioural statement or ruling changed.

### 0.1.1 -- 2026-10-18

- Refreshed every source line reference to the code of 2026-10-18
  (`SetupViewModel.swift`, `SetupView.swift`, `InstallDepth.swift`,
  `MCPEntryOwnership.swift`, `InstallCommand.swift`, `ClientConfig.swift`;
  `Paths.swift` was already current) and replaced quotes of source comments
  that were reworded or removed: the "REAL `mootx01 install`" header comment
  (now the comment in `install()`), the pre-selection comment, the
  "prior-choice preservation" comment, the vault-posture comment, the
  convergence-outcome comment, the depth-picker comment, and the BUG-5
  fallback comment. The BUG-7 quote of the convergence comment, which no
  longer exists, is restated from the code. No behavioural statement, defect
  classification or ruling changed.

### 0.1.0 -- 2026-10-14

- First version, written from the code of 2026-10-14. States what the code
  does, citing the code's own comments where it states an intent: launch,
  detection (with "already wired" defined as a direct entry), background
  convergence, selection and Connect, the `mootx01 install` subprocess
  contract (exit 0 means the CLI finished), files read, invariants, Known
  defects BUG-1 and BUG-3 to BUG-7 (BUG-2 is a ruling, not a defect),
  conformance note C-1, and the Ruling needed list R-1 to R-4.

## 0.4.4 -- 2026-11-13

- 2026-11-13 — ce-prep-shas-round2 (no K or R id named): EE commit ids in the CE-bound decision, reference, concept and validation documents are reworded in words or dropped, and the public twins are regenerated; no version, date or changelog entry is added, removed or reordered.

## 0.5.0 -- 2026-12-09

- qltuytrmkltqrmsnowmtquzlrykvxxus: land qltuytrmkltqrmsnowmtquzlrykvxxus (zone/orc)
- skspkoqonmpxnoypsszquxstntolxxql: land skspkoqonmpxnoypsszquxstntolxxql (zone/orc)
- qsqtsszvwzzoxuzszounsnrxyulwupkn: land qsqtsszvwzzoxuzszounsnrxyulwupkn (zone/mootx01)

## 0.5.1 -- 2026-12-09

- wptoyunrwmkquwsrlolsvmttsyvqzkyq: land wptoyunrwmkquwsrlolsvmttsyvqzkyq (orc)
