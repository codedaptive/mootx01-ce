---
title: "ADR-034: developer mode scores every formula on one retrieval; normal mode selects one"
version: 0.2.1
status: accepted
date: 2026-10-14
description: "One retrieval, one pool, every formula the Ranker knows scored over it and logged per row under the developer trait; normal mode runs the one formula the selector names. The benchmark reads every formula's recall from one pass instead of one pass per formula."
---

# ADR-034: developer mode scores every formula on one retrieval; normal mode selects one

## Status

Proposed 2026-09-30, Bob's ruling; built 2026-10-01 in both ports
(GeniusLocusKit SPEC 4.37.0 / INTERFACE 4.33.0): decisions 1 and 4 are in
the code, decision 2 holds as before, decision 3's selector matrix stays the
manifest key until its own record. The fit script reads the logged
per-formula ranks when a log carries them and replays the arithmetic for
older logs. The gold pass estates logged before this build keep their
replayed figures.

Change 0.2.0: the row fields are `formulaScores` and `formulaRanks` (objects
keyed by formula name), not `scores.<formula>` / `ranks.<formula>`, because
the row already carries a `ranks` object of lane ranks.

## Context

The Ranker (GENIUSLOCUSKIT_SPEC "The Ranker: one scoring site, a formula
library", 4.28.0) is the one place a recall is scored. A call runs one
retrieval, assembles one candidate pool with every atomic column, and applies
the ONE formula the Shape or the manifest names. Under the developer trait the
call also writes the pool to the recall signal log, one row per candidate, and
the private fit script replays any formula over those rows offline.

The 2026-09-29 gold pass measured eleven formulas by running the whole
benchmark eleven times, once per formula. Every pass repeated the same
retrieval and differed only in the last step's arithmetic. Measured on
ConvoMem at estate scope: about two hours per pass, so twenty-two hours for
eleven numbers that one logged pass plus the replay reproduces to within a
point (LoCoMo, live versus replay: raw 0.9541/0.7625 against 0.9528/0.7651,
crossRerank 0.9612/0.8376 against 0.9609/0.8391, rankConsensus 0.9632/0.5738
against 0.9614/0.5757).

The replay is not exact where a formula's own rules shape its inputs: under
the log every candidate is cross-scored, while a live `rrf` sees only the
budget slice, so live rrf read 0.6574/0.3445 and the replay 0.7669/0.4468. A
number that is the product's own therefore still needs the product to run the
formula, on its own terms, over the pool.

Scoring a pool is microseconds; retrieving it is the cost. A formula's code
in the binary is cheap whether it runs or not.

## Decision

1. **Developer mode scores every formula on one retrieval.** Under the
   developer trait (Swift package trait `Developer`, Rust feature `developer`)
   with the signal log configured, `RecallRanker.rank` scores the pool under
   every formula in the library, each with its own resolved parameters and
   its own reading of the cross budget, and writes each formula's score and
   rank on every logged row beside the atomic columns. The formula the Shape
   or manifest names is still the one whose order the call returns, so the
   answer a developer-mode serve gives is the product's answer.
2. **Normal mode runs one formula.** Without the trait, or with the log off,
   nothing changes: one retrieval, the selected formula, no extra scoring.
3. **The selector is a matrix, not a constant.** The manifest's
   `recall_formula` is today's selector, one formula per estate. The
   selection becomes a policy over (estate shape, Shape, budget, user
   preference for speed against accuracy) that names the formula per call.
   The formulas that read the cross-encoder are the slow ones; the preference
   is what lets a user trade them away. The matrix's first version is the
   manifest key it replaces; its learning is a later record.
4. **The harness reads every formula from one pass.** `results_table.py`
   reads recall@k and MRR per formula from the developer log's per-formula
   ranks; a live pass per formula is a confirmation the harness runs for the
   default and the selected formula only.

## Consequences

- One logged pass per estate and scope replaces eleven live passes. ConvoMem
  at estate scope goes from about twenty-two hours to about two, MemBench
  from days to hours, before any retrieval speed-up.
- Every formula's number is the product's own, on the product's own
  budget rules, not a replay's approximation. The replay stays for formulas
  the binary does not know yet.
- The developer-mode call is slower than a normal call by the extra
  scorings and by cross-scoring the union of every formula's budget slice.
  That cost is developer mode's, never a user's.
- The log row grows by one score and one rank per formula (eleven today).
  The fit script reads them by name; older logs without them replay as now.
- Speed is measured separately, on a quiet machine, and never from a
  developer-mode run.

## Changes

- GENIUSLOCUSKIT_SPEC: the Ranker section gains the developer-mode rule
  (every formula scored, the selected one returned) and the selector matrix;
  the signal log section gains the per-formula columns. GENIUSLOCUSKIT_INTERFACE:
  the row fields (`scores.<formula>`, `ranks.<formula>`), the trait behaviour.
  Both bumped per VERSIONING.md.
- `RecallRanker.swift` / `recall_ranker.rs`: `rank` scores every formula
  under the log; `RecallSignalLog` / `recall_signal_log.rs`: the columns.
- `RecallDirector` / `coordinator.rs`: under the log, the cross lane scores the
  union of every formula's budget slice.
- The benchmark program's `results_table.py` and `signal_fit.py`, kept with the benchmark program outside this repository:
  read the per-formula ranks when present.
- Tests: a logged pool carries one score and rank per formula; the returned
  order equals the selected formula's; the per-formula rank of the selected
  formula equals the returned rank; normal mode writes no extra columns and
  scores once; both ports byte-identical on the conformance fixture.

## Related

ADR-032 (derived signals at the unit that owns them), the Ranker ruling of
2026-09-29 (no pre-fusion; every similarity is its own column), the
compute-unit decision of 2026-09-30 (bulk lanes prefer the GPU).

## Changelog

### 0.2.1 -- 2026-10-14

The two analysis scripts left this repository with the benchmark program; they
are named without a path. No change to the decision.
