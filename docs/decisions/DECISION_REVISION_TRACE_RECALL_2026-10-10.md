---
title: "Composable recall: atomic operators and a variable executor (revision trace first)"
version: v0.4.1
status: accepted
date: 2026-10-13
description: Moot gains a variable executor that composes recall from atomic operators in three slots (gather, sequence, select); the existing recall surfaces are reused as operators, the missing atomics are built, and revision trace (the newest version of X for an anchor as of time T) is the first use, measured on PersonaMem.
changelog:
  - version: v0.4.1
    date: 2026-10-13
    description: "Changelog wording: process references removed. No contract change."
  - version: v0.4
    date: 2026-10-10
    description: "Accepted: the design is built and the contract now lives in the reference documents named in § 9: LocusKit B-12a, the GeniusLocusKit composed-recall atomics, CognitionKit § 4.9 ComposedRecall, and ARIA_MCP § 4.3 / Interface § 5.2 moot_recall_composed. This record is history; the reference documents govern."
  - version: v0.3
    date: 2026-10-10
    description: "Decisions (Bob, 2026-10-10): one function, `moot_recall_composed`, whose parameters say how each step works; no presets. `split` offers only what moot stores (time gap, tunnel-chain break, room change); seed ids are never a split key. Build order: missing atomics first, then the executor, then the PersonaMem measure."
  - version: v0.2
    date: 2026-10-10
    description: "Recast as a composition (Bob, 2026-10-10): not one door with settings but atomic operators in three slots and a variable executor that combines them. Operator catalogue (existing and missing), layering, composition rules, the PersonaMem preset, and where the cost sits. Thresholds and match signals are operators chosen per configuration, not rulings."
  - version: v0.1
    date: 2026-10-10
    description: "Created from the PersonaMem form-3 discussion (Bob, 2026-10-10)."
---

# Composable recall: atomic operators and a variable executor

## 1. What this is

Not one new search. Moot already holds most of the parts a revision-style
recall needs, as pieces of existing doors. This record takes stock of them as
**atomic operators**, names the atomics that are missing, and puts a
**variable executor** on top that combines operators in three slots. It is one
function, `moot_recall_composed`; its parameters say which operators fill each
slot and how each works. There are no presets: a caller (an AI, or a benchmark
lane) passes the parameters it needs.

The first use is **revision trace**: given an anchor and a subject, the
newest version of X as of time T, and on request every version or the last
change. PersonaMem is its first measure (866 of 2,727 questions ask for the
latest preference before the chop, 341 for the whole evolution, 269 for the
reason a preference changed). The same composition serves PrecisionMemBench's
supersede and contest/resolve chains, LongMemEval's knowledge-update
questions, and real use ("what does this person currently think about X",
"what is the latest decision on Y").

## 2. Layering

| Layer | Holds | Rule |
|---|---|---|
| GeniusLocusKit (and LocusKit beneath it) | the computing atomics: tunnel walks, unit splits, per-unit signal reads, hydration | estate verbs; both ports; each tested alone |
| CognitionKit | the variable executor | a recipe SEQUENCES verbs and owns no algorithm (COGNITIONKIT_SPEC § 2, B-1/B-2); registered in `RecipeCatalog` |
| AriaMcpKit | `moot_recall_composed` over the executor | the configuration crosses the wire as the door's arguments |

## 3. The three slots and their operators

Each slot takes one or more operators. Parameters belong to the operator, not
to the executor. Every operator is deterministic and takes `now` / `as_of` as
inputs.

### 3.1 Gather: returns sets, never a ranking

| Operator | Input → output | Status |
|---|---|---|
| `search(door, args)` | any recall door → id set | **exists**: memory_search, recall_shaped, recall_precise, recall_scoped's cue stage, wing/room/locus filter, fact reads |
| `chain_walk(anchor, kinds, direction, depth)` | anchor (id, or a cue resolved by `search`) → ids reached along the named tunnel kinds | **partly exists**: the graph signal and recall_scoped's tunnel stage do one hop of any kind; a kind-filtered, depth-bounded, batched walk is **missing** |
| `union`, `intersect`, `feed` | sets → set; `feed` passes one operator's set as the next one's scope | **missing** |
| `bound(as_of, lifecycle)` | set → set: nothing after `as_of`; active/superseded/contested filter | **exists** as `end_date` and the lifecycle filters; **missing** as a standalone operator |

### 3.2 Sequence: orders and groups; no similarity signal enters here

| Operator | Input → output | Status |
|---|---|---|
| `order(key, direction)` | set → ordered list; key = event time or position along a chain kind | event-time ordering **exists** in recall frames; chain-position ordering **missing** |
| `split(rule)` | ordered list → units; rule = time gap(d), tunnel-chain break(kind), room change, whole. Only what moot stores: an import's source ids are never a split key | **missing** |
| `order_units(by, direction)` | units → ordered units (by first or last time) | **missing** |

### 3.3 Select: scores units, filters, picks

| Operator | Input → output | Status |
|---|---|---|
| `score_units(signal)` | units + query → one column per unit for that signal (bm25, span, hamming, fact, cross) | the signals **exist** per drawer; unit-level scoring is **missing**. One operator per signal; columns are never fused (no-pre-fusion ruling, 2026-09-29) |
| `threshold(kind, signal)` | scored units → units passing; kinds: score floor, top band, top N, time window, recency | **missing**; any number may be chained, each naming the signal column it reads |
| `revision(kinds)` | units → units with explicit revisions applied: a unit superseded, retired or resolved falls behind the one that replaced it | the links **exist** (`supersedes`, fact retirement, contested/resolved); the operator is **missing** |
| `pick(mode)` | ordered units → result; mode = latest, trace (oldest → newest), change (newest + the one it replaced) | **missing** |

### 3.4 Return

| Operator | Input → output | Status |
|---|---|---|
| `hydrate(units, budget)` | picked units → bodies in order, within a token budget per unit, with every signal column and any revision link that decided the pick | hydration **exists**; per-unit budget **missing** |

## 4. Executor rules

1. A configuration is gather → sequence → select → return. Gather and select
   take lists of operators; sequence takes `order`, optionally `split`, and
   `order_units`.
2. Gather never ranks and select never reorders by a score: the order a pick
   reads is the sequence's. A score only decides membership, through a
   `threshold` operator.
3. Bodies are read once, in `hydrate`, for what is returned. Every earlier
   operator works on ids, timestamps, tunnel endpoints and indexed signal
   reads.
4. Every signal column read is reported in the result per unit, by name.
5. A configuration missing a required slot is refused at the door, not
   defaulted.

## 5. PersonaMem's parameters (revision trace, pick latest)

```text
gather   : chain_walk(anchor = cue("<person>"), kinds = [parent], direction = in, depth = 1)
           bound(as_of = question end_date, lifecycle = active)
sequence : order(event_time, newest_first); split(time_gap(d)); order_units(last_time, newest_first)
select   : score_units(bm25); score_units(span); threshold(recency over units passing top_band(span or bm25))
           revision([supersedes, retired, resolved]); pick(latest)
return   : hydrate(budget = per-unit token cap)
```

Each session is filed on its own day, so a time gap shorter than a day splits
sessions. Evolution questions use `pick(trace)`; reason questions use
`pick(change)`.
Scored against the session-level gold (`PERSONAMEM_DATA_MODEL` §2.8): did the
returned unit include the reference session. How a word-for-word copy of that
session in another of the person's histories is counted is decided with the
measure.

## 6. Where the cost sits

| Operator | Cost | Rule |
|---|---|---|
| `chain_walk` | per-drawer tunnel reads (1,200 for one PersonaMem history); the Rust scoped recall today reads every active tunnel in the estate per request (`all_active_tunnels`), fine at 24k drawers, slow at MemBench's 1.2M | one batched read per depth step on `idx_tunnels_kind_target_drawer` / `idx_tunnels_kind_source_drawer`; the Rust scoped recall moves to the same indexed read |
| `score_units` | reading bodies to score whole units as text | score from per-drawer indexed signals (BM25 index, resident span vectors), aggregated per unit; no body read |
| `score_units(cross)` | a unit is far past the cross-encoder's 512-token window | off unless named; when named, scores only the best span of the top units |
| `hydrate` | a whole session is 20+ exchanges | per-unit budget |
| `search` | form-3 searches already take about one second | unchanged; the cue search is small |

## 7. Decided

1. One function, `moot_recall_composed`; parameters per step; no presets.
2. `split` offers only what moot stores.
3. Build order: the missing atomics in GeniusLocusKit first, each tested alone in both ports; then the executor in CognitionKit and the ARIA door; then the PersonaMem measure.

## 8. Open

1. Which other benchmarks' question types use the function, and their measures: after PersonaMem is measured with it.

## 9. Where the contract lives

Accepted 2026-10-10. The design is built in both ports, and the reference
documents below govern; where they and this record differ, they win.

| Layer | Document | Section |
|---|---|---|
| LocusKit | `docs/reference/LOCUSKIT_SPEC.md`, `LOCUSKIT_INTERFACE.md` | § 5 B-12a, the batched active-tunnel read by kind subset and direction (`TunnelReadDirection`) |
| GeniusLocusKit | `docs/reference/GENIUSLOCUSKIT_SPEC.md`, `GENIUSLOCUSKIT_INTERFACE.md` | Composed recall atomics (chain walk, bound, tunnels among, order, split, order units, the score reads, threshold, revisions, pick, hydrate); door index 12 `recall_composed` |
| CognitionKit | `docs/reference/COGNITIONKIT_SPEC.md`, `COGNITIONKIT_INTERFACE.md` | § 4.9 `ComposedRecall` (the executor, `ComposedRecallConfig`, refusals) |
| ARIA | `docs/reference/ARIA_MCP_SPEC.md`, `ARIA_MCP_INTERFACE.md` | Spec § 4.3 (the five invariants), Interface § 5.2 `moot_recall_composed` (arguments, defaults, rows, `meta.composed`) and § 11.10 (its data schema) |

The PersonaMem parameters of § 5 are the first caller's configuration, not a
preset: the door has none.

