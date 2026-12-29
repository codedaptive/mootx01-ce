# MOOT_MEMORY_ADAPTER changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from MOOT_MEMORY_ADAPTER_SPEC.md on 2026-11-13

### 3.1.0 -- 2026-11-08

- B-8 documents SDK dispatch overrides correcting handler parity (R-112),
  covered by `TestSdkDispatch`; `TestPackageMetadata` checks the optional SDK floor.
- Raises the optional SDK floor to 0.86.0, the first release with
  `anthropic.tools.BetaAbstractMemoryTool`; 0.40.0 lacks `anthropic.tools`.
  Classifiers add Python 3.14 and 3.15. Package 1.0.26 corrects incorrect
  behaviour (R-146; VERSIONING.md § 1.3).
- Clarifies `content[0]` reply reading and the zone review's symbol anchors,
  `zone-test-one`, at-most-one-request wording, `estateID` and test comments.

### 3.0.0 -- 2026-11-08

- MAJOR: withdraws C-3 and C-4 and redefines C-2 under R-338. Server
  tests cover the command texts, find step and marks; package 1.0.25 is unchanged.

### 2.2.2 -- 2026-11-05

- C-2 separates the always-run client-side create size-cap test from the
  live-daemon tests. § 9.3 names the shared 2.2.2 document version; package
  1.0.25 and the public surface are unchanged.

### 2.2.1 -- 2026-10-25

- Attribution and reference wording made neutral in § 9.1 (BUG-5), § 9.2 (SRV-7),
  § 9.3, and the 1.0.27 and 2.0.2 entries. Identifiers in those passages
  (K-55, cec028ebc, 2043f7298) are kept.
- Behaviour, invariants I-1 to I-8, behavioral contracts B-1 to B-8, package
  version 1.0.25, the CE daemon floor v1.0.34+, the `stable/1.1.x` documentation
  URL, and all R-, K- and S- IDs are unchanged. BUG-6 stays open.

### 2.2.0 -- 2026-10-24

- I-2, I-3, § 6: the client refuses, before any request, a `create` `file_text`,
  a `str_replace` `new_str` or an `insert` `insert_text` whose UTF-8 byte length
  is over 102,400, with the shared size-cap text. A lone surrogate in any of the
  three is refused with the codec error. Before this, the size check and the
  codec refusal were create-only.
- § 9.1: BUG-4 closed (K-99). The residual is stated: an edit under the cap whose
  resulting content is over it is refused by the server (SRV-3).
- § 9.2: SRV-2 and SRV-3 source anchors corrected to the current lines.
- I-3 names the three text arguments a lone surrogate is refused in; `old_str` is still forwarded.
- § 9.3 names the shared 2.2.0 document version; package 1.0.25 is unchanged.

### 2.1.0 -- 2026-10-24

- C-4: the end-to-end classes skip when `MOOTX01_URL` is unset. The skip makes
  no probe and no network call, and its reason names `MOOTX01_URL`. A default
  run therefore never reaches a server.
- § 9.3: names the shared 2.1.0 document version; package 1.0.25 is unchanged.

### 2.0.2 -- 2026-10-20

- § 9.2 SRV-7: names the current symbols (`withdraw_drawer`,
  `memWithdraw`) in place of the removed `withdraw_outcome` and its line
  numbers.
- Updates § 9.3 to the shared 2.0.2 document version; package 1.0.25 is unchanged.

### 2.0.1 -- 2026-10-20

- Closes BUG-5 (K-98): the R-144 gate passed on a scratch daemon built from
  AriaMcpKit at ARIA_MCP 6.1.1. The cause was that the Rust `memory_adapter.rs` write paths (`create`, `str_replace`, `insert`, `rename`) filed the drawer in a mode that skipped the corpus ingest, so `moot_memory_search` could not find it.
  The test now polls its search for a bounded time (C-3).
- Updates § 9.3 to the shared 2.0.1 document version; package 1.0.25 is unchanged.

### 2.0.0 -- 2026-10-20

- Corrects the pair's version to MAJOR under VERSIONING.md § 3.3 (K-100):
  R-144 redefines I-7, and R-143 redefines B-4 and § 6.
- Restores I-2's client-and-server cap promise; BUG-4 stays open under K-99.
  BUG-6 stays open under R-150 item 5. Records the pending R-144 daemon-run
  evidence under K-98, and removes the resolved R-145 correction note.
- Updates § 9.3 to the shared 2.0.0 document version; package 1.0.25 is unchanged.

### 1.0.28 -- 2026-10-20

- Applies R-143..R-146 and AriaMcpKit at ARIA_MCP 6.1.0: B-4
  and § 6 use one server-failure category for runner refusals in both ports,
  retaining ordinary-result passthrough for older daemons.
- I-7 states the unconfirmed/agent-provenance marking invariant and the ARIA
  audit path. C-3 and BUG-5 record the existing test's raw unconfirmed search
  assertion; SRV-1..SRV-7 close and BUG-5's server half closes (its client gate
  is open under K-98). I-2 and BUG-4 distinguish the
  client's create-only preflight cap from the server's create/edit cap.
- § 9.3 names package 1.0.25, independent versioning, CE daemon v1.0.34+
  (cec028ebc, backport of 2043f7298), and the stable/1.1.x documentation URL.
  BUG-6 remains open with status text unchanged; only its anchors move.

### 1.0.27 -- 2026-10-19

- § 9.3 states the current version of this document and the INTERFACE
  (1.0.27). It named 1.0.25 after the 1.0.26 bump (per K-55). The package
  stays at 1.0.24.

### 1.0.26 -- 2026-10-19

- I-6 names the restore path ruled in R-88: `moot_update_memory` with
  `mutation=revive`. The 1.0.25 entry on the B-3 and BUG-6 conflict now cites
  R-88 (1) in place of "held for a ruling".

### 1.0.25 -- 2026-10-19

- Client behaviour brought to this document's promise. Closes the client
  deviations BUG-1 (`view_range` is forwarded when supplied, B-2), BUG-2
  (server `isError` replies and JSON-RPC errors start with `Error:`, B-4),
  BUG-3 (`__all__` names `MootMemoryTool` only when it is defined, B-8),
  BUG-8 (wrong-typed input returns text, I-3) and BUG-9 (absent arguments
  are omitted, not defaulted, B-2). The import rule is narrowed to a missing
  `anthropic` package (B-8).
- Closes BUG-7: the README now says the `memory` tool is opt-in (B-7).
- BUG-5 now names the renamed test `test_model_written_lesson_round_trips`
  (formerly `test_model_written_lesson_is_unconfirmed`). The deviation stands.
  The daemon-free contract tests in `tests/test_client_contract.py` are added
  (INTERFACE § 5).
- Clarifies the SDK subclass: `view` forwards any `view_range` that is not
  `None`, and `str_replace` omits `new_str` when it is `None` (INTERFACE § 2).
- Re-verified every server cite in § 9.2 and replaced stale line numbers.
  SRV-7 is added (Rust discards withdraw errors). The client cites in § 9.1
  are symbols, except those re-verified.
- § 9.3 records the version position: this document and the INTERFACE are at
  1.0.25; the package stays at 1.0.24 pending a ruling.
- I-7 is unchanged from 1.0.24. A 1.0.25 edit had changed it to say quarantine
  is not implemented; that wording is withdrawn. The facts it carried (the
  contained filter and the AnomalyScan z-score lens exist, and no code path
  quarantines a drawer) now sit in BUG-5, which records that quarantine is not
  wired to this tool.
- Review rework (I-3): a reply, path or argument nested past the recursion
  limit returns `Error:` text instead of raising. The client code and
  INTERFACE § 3.3 and § 4 carry the texts.
- The B-3 `str_replace` and `insert` rows restore the 1.0.24 wording, which
  says lineage is recorded. § 9.1 BUG-6 says no lineage link is recorded. The
  two statements contradict each other. BUG-6 is unchanged. R-88 (1) rules
  on the conflict: the lineage promise stands, the server builds it, and
  BUG-6 closes when it lands.

### 1.0.24 -- 2026-10-14

- Establishes the document. Records the client contract promised by the
  package readme and the server `memory` tool contract, the transport, the
  declared `estate_id` exclusion, the error model that separates the
  client's own `Error:` refusals from server reply text passed through
  as-is, and the known client (BUG-1 to BUG-9) and server (SRV-1 to SRV-6)
  deviations.

---

*End of moot-memory Adapter Specification.*

## 3.1.1 -- 2026-11-13

- 2026-11-13 — ce-prep-rulings-shas (no K or R id named): the public docs carry the rulings note for the community edition, and the EE commit citations in the listed changelog, decision and reference lines are reworded in words or dropped; no version, date or entry is changed.

## Earlier entries, moved from MOOT_MEMORY_ADAPTER_INTERFACE.md on 2026-11-13

### 3.1.0 -- 2026-11-08

- Documents `call` and `execute` SDK dispatch overrides for handler parity
  (R-112; SPEC B-8), and adds `TestSdkDispatch` and `TestPackageMetadata`.
- Raises the optional SDK floor to 0.86.0, the first release with
  `anthropic.tools.BetaAbstractMemoryTool`; 0.40.0 lacks `anthropic.tools`.
  Classifiers add Python 3.14 and 3.15. Package 1.0.26 corrects incorrect
  behaviour (R-146; VERSIONING.md § 1.3).
- Clarifies `content[0]` reply reading and the zone review's symbol anchors,
  `zone-test-one`, at-most-one-request wording, `estateID` and test comments.

### 3.0.0 -- 2026-11-08

- MAJOR: aligns the test inventory with SPEC 3.0.0 and R-338. All tests
  run without a daemon; package 1.0.25 and the public API are unchanged.

### 2.2.2 -- 2026-11-05

- § 5: adds the always-run client-side `TestCreateSizeCap` to the test
  inventory. No public surface change; package 1.0.25 is unchanged.
- § 1 names the shared 2.2.2 SPEC/INTERFACE version.

### 2.2.1 -- 2026-10-25

- Documentation patch, paired with the SPEC 2.2.1 patch. The 1.0.27 entry's
  citation of K-55 is reworded neutrally; no behaviour, signature, transport,
  error, example or test changed.
- § 1 names the shared 2.2.1 SPEC/INTERFACE version; package 1.0.25 is
  unchanged.

### 2.2.0 -- 2026-10-24

- § 2, § 4: the client's size check covers `create` `file_text`, `str_replace`
  `new_str` and `insert` `insert_text`, counted in UTF-8 bytes, and a lone
  surrogate in any of the three is refused with the codec error. Both refusals
  happen before any request. The error table gains the codec row.
- § 5: lists the new `TestRefusedWithoutRequest` and `TestArgumentForwarding`
  tests.
- Names the shared 2.2.0 SPEC/INTERFACE version; package 1.0.25 is unchanged.

### 2.1.0 -- 2026-10-24

- § 1, § 5: the end-to-end classes require `MOOTX01_URL`; with it unset they
  skip without a probe or connection. The default `http://127.0.0.1:4242` is
  no longer the test target. The client's `base_url` default in § 2 and § 6 is
  unchanged.
- § 1, § 5: adds `tests/test_no_daemon_without_url.py` (class
  `TestNoDaemonWithoutUrl`), which proves the unset case makes no connection,
  that the skip reason names `MOOTX01_URL`, and that both end-to-end classes
  are skipped.
- Names the shared 2.1.0 SPEC/INTERFACE version; package 1.0.25 is unchanged.

### 2.0.2 -- 2026-10-20

- Names the shared 2.0.2 SPEC/INTERFACE version (SPEC SRV-7 anchors corrected);
  package 1.0.25 is unchanged.

### 2.0.1 -- 2026-10-20

- § 5: `TestPoisoningQuarantine` polls its search for a bounded 30 s; SPEC BUG-5
  is closed (K-98) after the R-144 gate passed on a scratch daemon built from
  AriaMcpKit at ARIA_MCP 6.1.1.
- Names the shared 2.0.1 SPEC/INTERFACE version; package 1.0.25 is unchanged.

### 2.0.0 -- 2026-10-20

- Corrects the pair's version to MAJOR under VERSIONING.md § 3.3 (K-100):
  R-144 redefines SPEC I-7, and R-143 redefines SPEC B-4 and § 6.
- Names the shared 2.0.0 SPEC/INTERFACE version while package 1.0.25 stays
  unchanged; identifies K-99 as the tracker for BUG-4 and K-98 for the
  pending R-144 daemon run.

### 1.0.28 -- 2026-10-20

- Applies R-143..R-146 and AriaMcpKit's ARIA_MCP 6.1.0: server
  runner refusals are errors in both ports; ordinary refusal examples are
  retained as compatibility behaviour for older daemons. The size cap covers
  server create/edit operations and both range forms are declared and guarded.
- § 5 records the existing poisoning test's raw ARIA unconfirmed search
  assertion (R-144; BUG-5's client gate open under K-98), without adding a test method.
- § 1 names package 1.0.25, independently versioned from the shared 1.0.28
  SPEC/INTERFACE pair (R-146). SPEC § 9.3 carries the CE v1.0.34+ floor and
  stable/1.1.x documentation branch confirmed for R-145/R-146.

### 1.0.27 -- 2026-10-19

- The package-manifest line names this document's current version (1.0.27).
  It named 1.0.25 after the 1.0.26 bump (per K-55). The package stays at
  1.0.24 (SPEC § 9.3).

### 1.0.26 -- 2026-10-19

- Version moves with the SPEC, which now names the R-88 restore path in I-6
  (`moot_update_memory`, `mutation=revive`). No signature or behaviour change.

### 1.0.25 -- 2026-10-19

- Review rework: a reply, path or argument nested past the recursion limit
  now returns `Error:` text instead of raising (§ 3.3, § 4; SPEC I-3). The
  fallback text is `Error: MCP call failed: reply is nested too deeply to
  display`. A valid text block is still returned unchanged beside a deep
  sibling key.
- The client as it now stands, after the change that closes SPEC BUG-1, BUG-2,
  BUG-3, BUG-8 and BUG-9 and narrows the import rule (F12). The package stays
  at 1.0.24 (SPEC § 9.3).
- § 2: `execute` accepts any input and never raises. `view` forwards
  `view_range` whenever the key is supplied. The SDK `str_replace` omits
  `new_str` when it is `None`. The earlier text (`view_range` sent only when
  truthy, `new_str` sent as `""`) was wrong. The import rule is stated in full.
- § 2 and § 3.2: an absent key is omitted, not defaulted. The BUG-9 paragraph
  is replaced by the absent-keys rule.
- § 3.3: the reply reader is specified, covering JSON-RPC errors, `isError` and
  non-object replies.
- § 4: wrong-typed input returns `Error:` text, with the exact strings. Server
  `isError` replies and JSON-RPC errors are prefixed.
- § 5: the class table lists the `test_client_contract.py` classes. Counts are
  removed, and skips are described by class name, not by line.
- The end-to-end test `test_model_written_lesson_is_unconfirmed` is renamed
  `test_model_written_lesson_round_trips`, in `tests/test_memory_adapter.py`.
  The deviation it documents (SPEC BUG-5) stands.

### 1.0.24 -- 2026-10-14

- Establishes the document: the handler, the SDK subclass and its six
  methods, the module constants, the package exports, the per-command
  argument table with the absent-key deviation (BUG-9), the transport and
  the declared `estate_id` exclusion, the error strings with the split
  between client refusals and server text passed through as-is, and the
  conformance entry points.

---

*End of moot-memory Adapter Interface.*

## 3.1.2 -- 2026-11-13

- 2026-11-13 — ce-prep-shas-round2 (no K or R id named): EE commit ids in the CE-bound decision, reference, concept and validation documents are reworded in words or dropped, and the public twins are regenerated; no version, date or changelog entry is added, removed or reordered.

## 4.0.0 -- 2026-11-28

- rmpqvpovknxkzvnvmzmykkxrryymprov: orc: R-378 in ARIA_MCP_SPEC § 12.4 and MOOT_MEMORY_ADAPTER_SPEC I-8 and B-4 (a live grant lifts reads and never sets a filing's tier); the rulings document removed from the working tree (Bob, ceremony cuts step 3; git keeps every line); GENIUSLOCUSKIT_INTERFACE public twin for GeniusLocusKit szvlpvpr

## 4.0.1 -- 2026-12-09

- myxrnwsuprmypknvtvqqxuzvzukqkxzx: land myxrnwsuprmypknvtvqqxuzvzukqkxzx (orc)
