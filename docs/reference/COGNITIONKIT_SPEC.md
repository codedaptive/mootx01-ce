---
title: CognitionKit Specification
version: 9.0.0
status: active
date: 2026-12-11
description: "Behavior and invariants for COGNITIONKIT."
spec_type: kit
authors: MOOTx01 maintainers
relates_to:
  - COGNITIONKIT_INTERFACE.md  (the API surface this spec contracts)
  - NEURONKIT_SPEC.md  (the reasoning surface every recipe sequences: daemons, reasoning functions, the lens taxonomy)
  - GENIUSLOCUSKIT_SPEC.md  (the estate verb surface and branch COW verbs recipes dispatch through)
  - GENIUSLOCUS_ARCHITECTURE_SPEC.md  (the substrate contract; the active/subconscious control path)
purpose: |
  CognitionKit is the conscious mind of the MOOTx01 substrate: the
  behaviour-recipe layer that sequences NeuronKit reasoning and
  GeniusLocusKit estate verbs into named, reusable behaviours. It
  contains no algorithms and owns no substrate state. A recipe is a
  deliberate, intent-invoked behaviour with a declared capability set; it
  reads through the estate handle, reasons through NeuronKit (for lens
  recipes) or delegates to SubstrateML (for analytics recipes), and
  returns a typed result. The recipe surface is five families: two
  foundational behaviours (grounded synthesis, migration benchmark); a
  taxonomy of twenty reasoning-lens recipes, each a deliberate read that
  sequences one gated NeuronKit reasoning surface over the estate (eighteen
  implemented in both ports, two registered catalog-only); three analytics
  recipes (association_rules, apriori_rules, formal_concepts) that mine
  structural patterns by delegating to SubstrateML engines; the recall
  recipes (shaped, exploratory, inline distilled, similar, scoped, composed,
  precise, walk, temporal, connected, transcript and assisted recall, plus
  the session hybrid-fusion helpers); and the non-catalog dataset utilities
  over tabular rows. Thirty recipes are registered in the catalog. The
  companion INTERFACE document carries the signatures.
---

# CognitionKit Specification

> This specification settles the recipe surface as first-class design. The
> twenty reasoning-lens recipes (§ 4.2) are specified here as a deliberate
> taxonomy with a shared construction archetype (§ 5, "read-sequence-
> shape"), parallel to the NeuronKit lens taxonomy they consume
> (`NEURONKIT_SPEC.md` § 7). Both the Swift and Rust versions realise the
> full recipe surface (C-7); the catalog parity anchor (§ 8) holds across
> versions byte-for-byte. The places where the shipped code does not yet
> meet this specification are listed in § 10.1.

## § 1: What this package is

CognitionKit is the conscious, deliberate layer of the MOOTx01 substrate.
It sits above NeuronKit and assembles NeuronKit reasoning and
GeniusLocusKit estate verbs into named, reusable **recipes**: behaviours
a caller invokes by intent.

It offers five recipe families:

- **Foundational recipes (§ 4.1).** The two deliberate substrate
  behaviours that gate on capability and explicit confirmation:
  **grounded synthesis** (hybrid-recall a query, synthesize the recalled
  drawers into one grounded context document) and **migration benchmark**
  (derive one branch per migration plan, benchmark each against the origin
  corpus under a zero-silent-loss gate, rank survivors, gated-promote the
  winner).

- **Reasoning-lens recipes (§ 4.2).** A taxonomy of twenty deliberate
  reads, each of which shapes the estate into the input of one gated
  NeuronKit reasoning surface, calls that surface, and returns the
  reasoning result. The structural lenses (keystones, constellation,
  free association), the topic lenses (latent themes, theme weather,
  complexity), the preference lens (bias), the surprise lenses (drift,
  cohesion, lens_contradiction, node_motion), the grounding lens (trust),
  the associative lens (feels-like), the prediction lenses (anticipate,
  tunnel successor), the federated lenses (mind overlap, estate
  divergence), and the temporal lenses (moment, rhythm, precedence).
  Eighteen of the twenty are implemented in both ports; `node_motion` and
  `lens_contradiction` are registered in the catalog with no implementing
  recipe yet (C-7).

- **Analytics recipes (§ 4.3).** Three knowledge-discovery recipes
  (`association_rules`, `apriori_rules`, and `formal_concepts`) that mine
  structural patterns across a recalled drawer set or the estate's audit
  log by delegating to SubstrateML engines. Each declares a capability
  (`associationRuleMining` or `formalConceptAnalysis`) that gates
  execution before any estate touch.

- **Recall recipes (§ 4.4 to § 4.16).** Read-only recall compositions
  over the GeniusLocusKit recall verbs. The exploratory-recall recipe
  (`recall_exploratory`, § 4.4) runs a random walk with restart from a seed
  drawer over a wing's tunnel graph, returning the most-visited drawers
  ranked by visit frequency; it delegates entirely to
  `SubstrateML.RandomWalks.walkWithRestart` and declares the
  `exploratoryRecall` capability. Inline distilled recall
  (`distilled_recall`, § 4.5) ranks original drawers and compresses their
  text at read time; it is read-only and declares no required reasoning
  capabilities. The family also holds similar recall (§ 4.6), shaped recall
  (§ 4.7), scoped recall (§ 4.8), composed recall (§ 4.9), precise recall
  (§ 4.10), walk recall (§ 4.11), temporal recall (§ 4.12), connected recall
  (§ 4.13), transcript recall (§ 4.14), assisted recall (§ 4.15) and the
  session hybrid-fusion helpers (§ 4.16). Five of them are catalog entries
  (`shaped_recall`, `recall_exploratory`, `distilled_recall`, `walk_recall`,
  `recall_composed`); the rest run from the recipe type or free function
  directly and are not catalog descriptors.

- **Dataset utilities (§ 4.17, non-catalog).** Three pure entry points
  (associations, cohesion, column entropy) over caller-supplied tabular
  rows rather than over an estate read. They are not catalog descriptors.

Beside the families sits **the catalog (§ 8)**: an enumerable registry of
the recipes that have graduated to a product surface, with each recipe's
descriptor (name, version, description, required capabilities). The catalog
is the conscious mind's self-knowledge. It holds thirty entries: the two
foundational recipes, the twenty lenses, the three analytics recipes and
five recall recipes.

### § 1.1: The placement gate (active vs subconscious)

The rule that decides whether a behaviour lives in CognitionKit or
NeuronKit:

- **NeuronKit is the subconscious**: the autonomic layer. Automated,
  self-running algorithm trees live here, alongside the raw algorithm
  nodes. The subconscious runs itself two ways: off its own deterministic
  scheduler, or off an internal feedback loop that computes an intent to
  act.

- **CognitionKit is active thinking**: the deliberate layer. It acts on
  intent from outside, and it can reach down into the subconscious and
  alter its behaviour by routing a directive to NeuronKit.

A subconscious tree is therefore triggered or modified from exactly three
places: a directive sent down from CognitionKit; NeuronKit's own
scheduler; or NeuronKit's own feedback loop.

The sort is **active vs automated**, not one-step-vs-many-steps: an
automated tree of many steps is still subconscious. A single analysis may
have both faces, an automated form the subconscious runs continuously
(NeuronKit) and a deliberate on-demand form a caller invokes
(CognitionKit), in which case it is split across the two kits, never
duplicated.

### § 1.2: Consumers and lifecycle

CognitionKit is consumed by product surfaces and the agent tool layer
(`moot_list_recipes` enumerates the catalog; an intent router invokes a
recipe by name). It is the first in-tree consumer of NeuronKit's reasoning
surface.

This package is a **Kit**: it composes upstream kits and manages the
lifecycle of a recipe invocation. Its recipes are pure sequencers: they
hold no state between calls (B-4); all state between a recipe's steps
lives in local values or in the NeuronKit/GeniusLocusKit nouns it is
handed (a `BranchHandle`, a `TournamentReport`).

## § 2: Scope

This specification defines:

- The active/subconscious **placement gate** (§ 1.1 above) that decides
  whether a behaviour lives in CognitionKit or NeuronKit.
- The **Recipe contract** (§ 4): the declared metadata, the capability set,
  the run boundary, and the verification that precedes execution.
- The **foundational recipes** (§ 4.1) and their gates (capability,
  confirmation, zero-silent-loss).
- The **reasoning-lens recipe taxonomy** (§ 4.2) and the read-sequence-shape
  archetype (§ 5) that governs every lens recipe.
- The **analytics recipes** (§ 4.3), the **recall recipes** (§ 4.4 to
  § 4.16) and the **dataset utilities** (§ 4.17): behaviour and contract,
  at the level of what each reads, what it returns and where the two ports
  differ.
- The **error model** (§ 6): the closed recipe-guard set and the
  propagated substrate failure.
- Determinism obligations for the lens recipes.
- Cross-version conformance obligations, including the obligation that
  both versions realise the full recipe surface and that the catalog is a
  byte-for-byte parity anchor.

This specification does NOT define:

- API signatures: those live in `COGNITIONKIT_INTERFACE.md`.
- The reasoning surfaces a recipe sequences, hybrid recall, synthesis,
  branch operations, the benchmark, the tournament, and every reasoning
  lens (keystones, constellation, spreading activation, latent themes,
  theme weather, representation bias, learned preference, drift,
  anomalies, partial recall, anticipation, the DP summary / overlap),
  those are NeuronKit's (`NEURONKIT_SPEC.md`). A recipe shapes their
  inputs and outputs; it does not own the reasoning.
- The estate verb surface, branch COW mechanics, and the recall/tunnel
  reads a recipe issues: those are GeniusLocusKit's
  (`GENIUSLOCUSKIT_SPEC.md`).
- Any algorithm. A recipe that implements an algorithm has leaked across
  its boundary; the algorithm belongs in NeuronKit (B-1).
- Storage, SQL, the `Drawer` schema: those are the substrate kits'.
- Cross-estate transport and mediation: that is aria-mcp's; a federated
  lens recipe (§ 4) shapes two estate handles it is handed and does not
  own the transport between them.
- Any specific product behaviour (obligation framing, daily planning, a
  product's domain scoring): that belongs to the product layer atop the
  substrate (architecture spec § 33).

## § 3: Position in the kit family

```
            NeuronKit (subconscious: daemons + reasoning functions + lens surfaces)
                ▲
            CognitionKit  ← sequences NeuronKit reasoning + GLK verbs into recipes
                ▲
        product surfaces / agent tool layer (moot_list_recipes, intent router)
```

**Depends on:** NeuronKit (every reasoning surface a recipe sequences) and
GeniusLocusKit (the `EstateHandle`, the estate verbs, the recall and
tunnel reads, branch COW verbs). A recipe reaches the estate only through
the handle it is passed and reasons only through NeuronKit; it never calls
a substrate kit (LocusKit, SynapseKit, CorpusKit, PersistenceKit, QueueKit)
directly (B-2).

The shipped packages also import LocusKit for its read-only value types
(`Drawer`, `RecallFrame`, `Filter` and the like, which the GLK verbs take and
return), SubstrateML for the analytics and walk engines (sanctioned, § 4.3),
SubstrateTypes, IntellectusLib for telemetry (§ 11) and ContextDistillLib for
distilled rendering (§ 4.5). Where a recipe calls a LocusKit or storage API
rather than naming a LocusKit value type, § 10.1 records it.

**Consumed by:** product surfaces and the agent tool layer. The catalog
(§ 8) is the discovery surface.

## § 4: The Recipe contract

A recipe is a named, deliberate behaviour with a declared capability set,
run against a passed-in estate. It owns no estate and instantiates no
NeuronKit; both are handed in.

A recipe declares:

- `name`: a stable identifier surfaced to callers and tool surfaces
  (e.g. `grounded_synthesis`).
- `version`: bumped when the recipe's observable behaviour changes.
- `description`: one human-readable line.
- `requiredCapabilities`: the set of NeuronKit reasoning capabilities the
  recipe will sequence, declared completely (no undeclared capability call,
  C-2).

A recipe runs against a typed `Input` and returns a typed `Output`: plain
value types carrying parameters in and results out, never a live substrate
handle the recipe would own. The run boundary takes the input, an
`EstateHandle` addressing the estate to operate against, and the
GeniusLocusKit surface through which verbs and branch operations dispatch.

**The capability gate.** A recipe's required capabilities are verified
against the host's available set before any execution begins. A recipe
that cannot be fully executed fails immediately at the gate
(`missingCapability`, § 6) and never partially runs (B-5). The check walks
a stable capability order, so the first-missing report is deterministic.

A capability names a NeuronKit reasoning surface a recipe may sequence.
The capability set is closed to surfaces that actually exist; a recipe
cannot declare a dependency on a surface that does not exist, so the gate
is a real check and not a rubber stamp.

**Every recall a recipe issues names its door.** The `GLKRecallRequest.door`
of a recipe's request is the recipe's tool name without its `moot_` prefix
(`recall_precise`, `recall_shaped`, `recall_temporal`, `recall_connected`,
`recall_distilled`, `recall_scoped`, `memory_recall_transcript`,
`synthesize`), on every request the recipe issues, including its coarse grabs
and second stages; walk recall's stages carry the door of the recipe each
stage runs (`recall_shaped`, then `recall_precise`). The door names the
reward-cycle trace row and, in a developer build, the recall signal log file
the request writes (GeniusLocusKit SPEC 4.36.0). Composition stays unset on
an internal-origin request.

## § 4.1: Foundational recipes

These are deliberate, intent-driven behaviours that gate on capability and,
where a step is destructive, on explicit human confirmation.

**Grounded synthesis.** Hybrid-recall a query against the estate, then
synthesize the recalled drawers into a single grounded context document.
Sequences the hybrid-recall and synthesis reasoning surfaces. Read-only:
it issues no write verb and consults no substrate state beyond the recalled
page.

The grounded pool has two lanes. The lexical lane reranks the recalled
frame by distinct cue-term matches (`cueTerms`; empty keeps input order);
the optional scored lane runs the raw `query` text as a GeniusLocusKit
`unionBest` recall (scoring `raw` by default, `matrixAware` when the caller
selects it) to reach rows that share no cue term with the question. Each
lane's pool is bounded by the grounding-pool bound (200, Swift
`GroundedSynthesis.groundingPoolBound`, Rust `GROUNDING_POOL_BOUND`). An
optional `cap` truncates the ranked pool before synthesis; a cap that is not
positive is refused with `invalidCap` before any read. An optional
provenance gate drops rows whose provenance sensitivity, decoded fail-closed
by LocusKit (Swift `Sensitivity.failClosed(provenance:)`, Rust
`Sensitivity::from_provenance_fail_closed`), is not normal or elevated (an
undeclared value decodes as secret) before
synthesis (Swift `excludeProvenanceSensitive`; Rust
`run_grounded_synthesis_with_provenance_gate` and
`run_grounded_synthesis_with_provenance_gate_and_scoring`, the latter also
selecting the scored lane's scoring). The output carries the context
document, the number of drawers synthesized and the ranked drawer ids of the
pool that fed synthesis.

**Tuning.** The recall tuning follows one precedence: the caller's explicit
tuning, then the estate's provisioned recall-tuning manifest, then the spec
constant. A caller passing the default tuning gets the provisioned manifest
in its place; an estate with no manifest yields the default manifest, which
keeps the caller's tuning. Rust `run_grounded_synthesis*` reads the manifest
itself through GeniusLocusKit `provisioned_recall_tuning`; an error from that
read propagates as `RecipeRunError::Substrate` with operation
`provisioned_recall_tuning`, and the recipe returns no output. Swift
`GroundedSynthesis` reaches the manifest through NeuronKit `hybridRecall`,
which propagates the error of that read and of its `chest_recall_diversity`
preference read; the recipe rethrows GeniusLocusKit's error and returns no
output. Which errors the GeniusLocusKit verb raises at all, and which mount
states raise in each port, is § 10.1 K-18.

**Migration benchmark.** Derive one branch per migration plan, benchmark
each branch's recall fidelity against the origin corpus under the
zero-silent-loss gate, and rank the survivors; promotion of the winner is
a separate, explicitly confirmed step. Sequences the branch-derivation,
benchmark, tournament, and branch-promotion surfaces.

Input size is bounded before any branch derivation begins: a plan list
exceeding MAX_MIGRATION_PLANS (20) is rejected with `tooManyPlans`; an
origin corpus exceeding MAX_MIGRATION_ORIGIN_ENTRIES (5000) is rejected
with `tooManyOriginEntries`. These DoS bounds protect against unbounded
resource usage: each plan derives a COW branch (O(plans) work) and each
origin entry is captured into every branch (O(plans × entries) work).

A plan set with duplicate plan names is rejected before any branch is derived
(`duplicatePlanName`); a plan whose branch silently lost an origin concept
is disqualified from ranking and can never be promoted
(`silentConceptLoss`, a non-recoverable gate, C-5); a tournament with no
rankable survivor surfaces `tournamentNoWinner`; promotion without
confirmation surfaces `userConfirmationRequired` (B-3).

Guard evaluation order: `insufficientBranches` → `tooManyPlans` →
`tooManyOriginEntries` → `duplicatePlanName` → recipe start emit →
branch derivation loop.

**The caller's `now`.** The run reads no wall clock; the caller supplies the
instant as a required input. Swift takes it as `MigrationBenchmark.Input.now:
Date`: the recipe-run telemetry `ts` is `now.timeIntervalSince1970`, and every
branch benchmark is stamped `evaluatedAt = now` (passed to NeuronKit
`benchmark(now:)`). Rust `run_migration_benchmark(substrate, plans, origin, now)`
takes `now` as epoch milliseconds and stamps both recipe-run emits with
`ts = now / 1000` (epoch seconds, § 11.1); the caller passes the same instant it
gave `LiveRecipeSubstrate::new`. Rust `run_migration_benchmark_sqlite(db_path,
owner_id, now, plans, origin)` takes `now` as epoch milliseconds, uses it for
the origin capture event time, branch derivation and each benchmark's
evaluation time, and forwards it to `run_migration_benchmark`. Every callee on the
live path takes `now` unchanged as epoch milliseconds, the unit LocusKit stores in
`filed_at` and `event_time`: branch derivation (NeuronKit `branch_ops::derive_branch`),
the branch capture, promote and discard (`confirm_migration_promotion`,
`confirm_migration_promotion_by_id`, `confirm_migration_discard`) and the benchmark
recall. Only the recipe-run telemetry `ts` is converted, to `now / 1000` (R-265,
K-433). Swift takes `now: Date`, passes no number to a branch verb, and uses
`timeIntervalSince1970` (seconds) for `ts`. Swift forwards `Input.now` unchanged to
NeuronKit `deriveBranch(name:from:in:now:)`, which forwards it to GeniusLocusKit
`glkDeriveBranch(name:from:now:)`, and to `BranchHandle.capture(_:now:)`. Derived
snapshot rows are filed at `Input.now` and keep their source `eventTime`; migrated
entries are filed at `Input.now` and use it as their event time.

**The confirmation instant.** The confirmation is a separate caller operation,
so each Swift `confirmPromotion` overload takes its own required `now: Date`
and does not reuse `Input.now` of the run. The by-name and by-id overloads
forward it unchanged to NeuronKit `promoteBranch(_:replacing:in:now:)`, which
forwards it unchanged to the GeniusLocusKit promote verb, and to each discarded
loser's `discard(now:)`. There is no default and no wall-clock read. The stored filing time of promoted rows is not yet the
caller's instant: NeuronKit's clock limit (S-282, K-811, open downstream) states
that the stored row's time is set downstream of the forward. Rust
`confirm_migration_promotion` and `confirm_migration_promotion_by_id` already
take `now` as epoch milliseconds and forward it unchanged to
`branch_ops::promote_branch` (§ 4.1 *The confirmation instant*, parity).

**Disqualified branches.** A run discards no branch. Each plan the
zero-silent-loss gate disqualifies keeps its branch `active` and is marked
with a disqualification reason, built by
`disqualificationReason(lostConcepts:)` (Swift) and
`disqualification_reason` (Rust) as `silentConceptLoss: lost <N>
concept(s): <ids>`. Survivors are never marked. A marked branch counts toward
the 64-branch active limit until it is discarded. Promotion and merge refuse a
marked branch (C-5), so a disqualified plan cannot become the parent's
content. The only way out of the marked state is the confirmed discard
below (B-3, I-4).

**The confirmation step.** Promotion is a separate call that names the
winner and the losing branches to discard. The by-id form's guards run in the
order given under *By-id promotion* below, and the by-name form's guards run in
the order given under *By-name promotion* below. When they all pass, the call
promotes the winner and then discards the losing branches: each named loser for
the by-id form, and every other plan's branch for the by-name form. A discarded
branch releases its
copied rows, keeps its status in the coordinator registry, and has its
disqualification marker cleared. Discarding is idempotent. Swift offers two
forms, `confirmPromotion(winnerPlanName:output:estate:kit:now:)` (from the run's
output) and `confirmPromotion(winnerBranchID:discardBranchIDs:estate:kit:now:)`,
the latter returning one `MigrationDiscardOutcome` per distinct id in the
discard list (`discarded`, `already_discarded`, `winner_skipped`, `unknown`,
`failed`). Rust offers `confirm_migration_promotion` (from the report,
returning `Result<(), RecipeRunError>`) and `confirm_migration_promotion_by_id`,
which returns the same per-id outcomes as
`Result<Vec<MigrationDiscardOutcome>, RecipeRunError>`.

**By-id promotion (R-115).** The by-id form, `confirmPromotion(winnerBranchID:discardBranchIDs:estate:kit:now:)`
in Swift and `confirm_migration_promotion_by_id` in Rust, applies five guards
in this order. Guards 1 to 3 change nothing.

1. An unknown winner id is refused with `userConfirmationRequired`, action
   `promote unknown branch <id>`.
2. A winner that is discarded is refused with `silentConceptLoss` for the
   winner id, with an empty lost-concept list. A winner that is `won` or
   `merged` is refused with `userConfirmationRequired`, action
   `promote branch <id> in terminal status <status>`.
3. The distinct discard ids are sorted by id text. If any of them names a
   `won` or `merged` branch, the whole call is refused with
   `userConfirmationRequired`, action `discard branch <id> in terminal status
   <status>`, naming the first such id in sorted order. Nothing is promoted
   and nothing is discarded. Unknown ids are not refused: they report
   `unknown`. Discarded ids are not refused: they report `alreadyDiscarded`.
   Active ids are not refused, whether or not they are disqualified.
4. The winner is promoted. A disqualified winner is refused by the
   GeniusLocusKit promote guard with `silentConceptLoss` (C-5), and no loser
   is discarded.
5. The discard pass reports one outcome per distinct id, sorted by id text:
   the winner id `winnerSkipped`, an unknown id `unknown`, a discarded id
   `alreadyDiscarded`, and an active branch `discarded` (or `failed`). An
   active loser is discarded whether or not it is disqualified. The
   non-winning survivors of a tournament are its losers, so this form must be
   able to discard them. A survivor is discarded only as part of a promotion
   decision (B-3, I-4).

Duplicate ids in the discard list collapse to one outcome per distinct id,
and the outcomes are sorted by branch id string.

**By-name promotion (R-131, R-135).** The by-name form, `confirmPromotion(winnerPlanName:output:estate:kit:now:)`
in Swift and `confirm_migration_promotion` in Rust, applies the guards below in
this order, and changes nothing when it refuses:

1. A plan that the run's report marks disqualified is refused with
   `silentConceptLoss`, carrying its branch id and its lost concepts (C-5).
2. A plan name that the report does not name is refused with
   `userConfirmationRequired`, action `promote unknown plan '<name>'`.
3. Rust only: a winner branch id that does not parse as a UUID is refused with
   `SubstrateError`, operation `promote_branch`, text
   `bad branch id '<s>': <parse error>`. Swift has no such step.
4. A winner whose branch is discarded is refused with `silentConceptLoss`, with
   an empty lost-concept list.
5. A winner whose branch is `won` or `merged` is refused with
   `userConfirmationRequired`, action `promote branch <id> in terminal status
   <status>`.
6. Rust only: a winner branch that the coordinator does not hold is refused with
   `promote unknown branch <id>`. This is the unheld case of the winner's status
   lookup. It has no Swift form, because the Swift form holds the live branch
   handle, and the difference is sanctioned.
7. The other plans' branches are checked in sorted id order, distinct. In Rust,
   each other plan's id that parses is checked; an id that does not parse is
   skipped, as the discard pass skips it. The first branch with status `won` or
   `merged` refuses the whole call with `userConfirmationRequired`, action
   `discard branch <id> in terminal status <status>` (the by-id text, R-135).
   Active, discarded and unknown branches pass. Nothing is promoted and nothing
   is discarded.

**Order note.** Guard 1 runs before guard 7, so a by-name call whose winner is
report-disqualified and whose other plan is `won` or `merged` returns
`silentConceptLoss`. The by-id form has no report, so the same disqualified
winner is refused only at its promote, after the loser guard, and the same call
returns the loser text. For a winner marked disqualified outside the report, the
loser refusal comes first in both forms.

Otherwise the winner is promoted. The GeniusLocusKit promote guard still refuses
a branch marked disqualified outside the report, with `silentConceptLoss` (C-5).
That refusal comes after guard 7, so no loser is discarded when it fires. When
the promote succeeds, the branches of the other plans are discarded.

**Error text (R-115).** The refusal texts of the by-id form, of
`confirmDiscard` / `confirm_migration_discard`, and of the by-name form (Rust
`confirm_migration_promotion`, Swift `confirmPromotion(winnerPlanName:output:estate:kit:now:)`,
R-131 and R-135) write a branch id as a lowercase hyphenated UUID and a status as a
lowercase name (`won`, `merged`). The by-name loser guard (by-name item 7 above)
uses the by-id text `discard branch <id> in terminal status <status>`. The Rust
winner-id parse refusal (by-name item 3) is the exception: it echoes the id as
the report carries it, because that text did not parse as a UUID. When several
ids are refused, the error names the first in sorted order, whatever its reason.
These texts are part of the contract, so a caller may match them exactly.

**The discard step.** `confirmDiscard(branchIDs:kit:now:)` in Swift and
`confirm_migration_discard` in Rust discard marked branches and nothing else.
Each discard receives the caller's instant (Swift `discard(now:)`, Rust
`glk_discard_branch(bid, now)`); the released branch stamps its sentinel
estates with it (GENIUSLOCUSKIT_SPEC I-8, B-11). Swift's public entry takes a
required `now: Date`, with no default.
Both run in two passes: every id is validated first, in sorted id order, and if
any id is refused the call fails with `userConfirmationRequired` and nothing is
discarded. The error names the first refused id in sorted order, with one of
three action texts:

- `discard unknown branch <id>`, for an id the coordinator does not hold;
- `discard branch <id> that is not disqualified`, for an active branch that is
  not disqualified;
- `discard branch <id> in terminal status <status>`, for a `won` or `merged`
  branch.

A repeated id collapses to one outcome, an empty list returns no outcomes, and
an already discarded branch reports `alreadyDiscarded`. The outcomes are sorted
by branch id string. Both steps report `MigrationDiscardStatus`; the Swift enum
is unchanged, Rust carries a twin with the same cases, and `failed` stays a
declared case in both ports (R-115).

## § 4.2: The reasoning-lens recipe taxonomy (20)

Each lens recipe is a deliberate read that shapes the estate into the input
of one gated NeuronKit reasoning surface, calls that surface, and returns
its reasoning result. The lenses are grouped by the cognitive question they
answer; the category numbers match the NeuronKit lens headers
(`NEURONKIT_SPEC.md` § 7). Every lens recipe obeys I-1 (no algorithm),
I-2 (no direct substrate), I-6 (read-only, deterministic), and the
read-sequence-shape archetype (§ 5). The catalog-registered name for each
lens is given in parentheses where it differs from the prose name.

All twenty are catalog entries in both ports. Eighteen have an
implementing recipe in both ports (a static Swift entry point and a Rust
`run_*` free function); `node_motion` and `lens_contradiction` are
catalog-only descriptors with no body yet (C-7). The lens recipes are not
`Recipe` conformers, and each calls an already-gated NeuronKit or
SubstrateML function on pre-shaped input. One lens declares a capability:
`trust_grounded_synthesis` declares `synthesize` in both catalogs and gates
on it before it runs (Swift `TrustLens`, Rust
`run_trust_grounded_synthesis`). The other seventeen implemented lens
descriptors, and the two catalog-only ones, declare none.

### Structure (category 1): over the drawer/tunnel graph

- **Keystones**: read a wing's drawer-to-drawer tunnel graph and rank the
  load-bearing memories by surfacing NeuronKit's keystones. "The spine of
  your thinking." A wing with no tunnels yields an empty result.

- **Constellation**: read the same drawer-to-drawer graph and recover its
  emergent communities by surfacing NeuronKit's constellations. "The
  clusters I never named."

- **Free association**: from a seed drawer in a wing, surface NeuronKit's
  spreading activation over the weighted drawer graph and return the most-
  activated other drawers. "What this memory reminds me of."

### Time (category 3): temporal fingerprint and periodicity

- **Moment**: read the estate's captured fingerprints for a primary time
  window, OR-reduce them into a temporal signature, and rank comparison
  windows by Hamming proximity to that signature. "How similar was this
  period to those others."

- **Rhythm**: read the estate's bit-activity series for a fingerprint bit
  and surface NeuronKit's FFT to find the dominant periodic patterns.
  "What repeats."

- **Precedence**: read the estate's audit lag pairs, fold them into
  T-matrix deltas via TemporalCausalityFold, and surface NeuronKit's
  precedence to rank the antecedents most predictive of a target
  field-value coordinate. "What tends to happen just before X."

### Topics (category 2): over categories / co-occurrence

- **Latent themes**: recall a frame, derive a label co-occurrence, and
  surface NeuronKit's latent-themes factorisation into soft topic loadings.
  "The themes underlying the co-occurrence."

- **Theme weather**: recall a frame, derive per-category recency-weighted
  and raw masses, and surface NeuronKit's theme-weather momentum. "Which
  themes are rising vs fading."

- **Complexity**: recall a frame, derive the frequency distribution of a
  label field (and an optional second field for mutual information), and
  surface NeuronKit's complexity (Shannon entropy and optional mutual
  information). "How varied the filing is, and whether two fields co-vary."

### Preference (category 4): what the estate leans toward / away from

- **Bias**: recall the estate's category distribution against a passed-in
  reference and surface NeuronKit's representation bias and learned
  preference. "What I lean toward, away from, and actually keep." The learned
  preference step stamps NeuronKit's Bradley-Terry telemetry with the caller's
  `now`: Swift `Bias.run(... now: Date)`, Rust `run_bias(... now: i64)` in epoch
  milliseconds, converted to seconds for the telemetry (§ 11.1). The recipe
  reads no clock.

### Surprise (category 5): distributional movement and outliers

- **Drift**: recall a frame, split it at a time boundary, and surface
  NeuronKit's drift between the two halves. "How far the distribution has
  moved."

- **Cohesion** (`cohesion`): recall a frame and surface NeuronKit's
  anomaly detection (with a shingle-similarity tie-break) to find the
  memories whose content cohesion with the recalled set is anomalously low.
  "Which memory is the odd one out." (Previously named `contradiction` in
  the catalog; renamed to distinguish statistical cohesion anomaly detection
  from the semantic contradiction lens below. The implementing recipe keeps
  the type name: Swift `Contradiction`, Rust `run_contradiction`.)

- **Lens contradiction** (`lens_contradiction`): surface genuine
  contradictions in the estate: drawer pairs linked by an explicit
  `contradicts` tunnel and KG facts with conflicting objects for the same
  subject+predicate key. "What explicitly contradicts what."
  Catalog-only registration; the implementing recipe is forthcoming.

### Diffusion node layer: per-memory motion

- **Node motion** (`node_motion`): read a single memory's recent audit
  history and surface its mutation volatility (decay-weighted recent-churn
  mass), its topic trajectory (the UDC anchors it has occupied over time),
  whether it has reanchored, and a write-time anomaly verdict
  (churning / reanchored / stable). "How this memory has moved."
  Catalog-only registration; the implementing recipe is forthcoming.

### Grounding / trust (category 6)

- **Trust** (`trust_grounded_synthesis`): grounded synthesis with a provenance overlay: synthesize a
  recalled frame and surface how well-grounded the set is by source. "How
  trustworthy this grounding is."

### Associative (category 7)

- **Feels-like** (`partial_cue_recall`): from an anchor drawer and a cue mode, surface NeuronKit's
  partial-state recall to find drawers that match on some facets and differ
  on others. "What matches on these facets but differs on those."

### Prediction (category 8): action → outcome and successor

- **Anticipate**: recall a frame of action→outcome observations and
  surface NeuronKit's anticipation, ranked by the conservative success
  bound, for a target outcome. "To reach Y, what action tends to work."

- **Tunnel successor**: from an anchor drawer in a wing, read the explicit
  tunnel graph and return the drawers that tend to follow it by explicit
  link. "What tends to follow this, by explicit links." (A pure graph read;
  it sequences no reasoning surface.)

### Federated (category 9): over two estates

- **Mind overlap**: shape two estate handles into two frames and surface
  NeuronKit's differentially-private summary overlap. "Where two minds
  converge, privately."

- **Estate divergence**: shape two estate handles into two frames and
  surface NeuronKit's drift between their room distributions. The recipe
  resolves each estate's room names on its own handle; a node it cannot
  resolve keys by its parent node id. Either estate empty gives zero
  divergence before any name is read. A recall or name-resolution failure
  propagates (Rust: `RecipeRunError::Substrate`, operation `"recall"` or
  `"try_resolve_drawer_node_names"`). "How two estates' distributions
  differ."

## § 4.3: Analytics recipes (3)

Three analytics recipes mine structural patterns across a recalled drawer set or
the estate's audit log. Each delegates to a SubstrateML engine after reading the
estate through the passed handle and GeniusLocusKit surface. The analytics recipes
obey B-5 (capability gate before any estate touch), I-2 (no direct substrate kit
access), and I-3 (complete capability declaration), parallel to the lens recipes.

**Association rules** (`association_rules`). Recalls a frame via the estate handle,
projects each drawer's categorical facets (kind, channel, sensitivity, room) into a
per-call sorted label vocabulary, builds a co-occurrence matrix using `MatrixO`, and
surfaces SubstrateML's `mineAssociationRules` over the matrix. Returns relabeled
pairwise rules with the five standard metrics (support, confidence, lift, conviction,
leverage). Declares the `associationRuleMining` capability.

**Apriori rules** (`apriori_rules`). Reads the estate's audit log `RowAttributeView`
via `GeniusLocusKit.mineAprioriRules` and surfaces SubstrateML's multi-antecedent
Apriori mining. No label projection; the engine works directly on the audit log's
`(field, value)` items. Declares the `associationRuleMining` capability.

**Formal concepts** (`formal_concepts`). Recalls a frame, builds a `FormalContext`
where each drawer is one row and its categorical facets (trust, lattice anchors
udc/qid, sensitivity, kind, channel, room) are its attributes, and surfaces
SubstrateML's `BoundedConceptMiner`. Returns formal concepts with drawer-ID extents,
cover deltas (a structural lens over the mined concept order), and the bounded
Duquenne–Guigues canonical basis of sound logical implications. Declares the
`formalConceptAnalysis` capability. Rust additionally exposes
`run_formal_concepts_receipt`, which performs the same capability gate and
one estate recall and returns `FormalConceptsReceipt` (the engine-native
mined concepts, the `FormalContext` and the row-ordered drawer ids) for
callers that derive structural lenses from the same mined context; Swift has
no counterpart. The Rust `FormalConceptsOutput` carries the concepts and the
drawer count only: the cover deltas, the implication basis and the per-concept
stability the Swift output carries are not yet produced in Rust. Both are
C-7 gaps recorded in § 10.1.

**Engine location.** The analytics engines (`mineAssociationRules`, `AprioriMining`,
`BoundedConceptMiner`) live in SubstrateML and are reached without a NeuronKit lens.
This is sanctioned: B-2's prohibition names the substrate kits (LocusKit, SynapseKit,
CorpusKit, PersistenceKit, QueueKit); it does not prohibit calling the gated math
libraries in SubstrateML. The analytics recipes remain conformant with B-1 (no
algorithm in the recipe body: the recipe shapes inputs; the engine owns the
computation) and I-1 (no re-implementation of the mining algorithms). Do not alter
B-1 or B-2 on account of the analytics recipes.

## § 4.4: Exploratory-recall recipe (1)

The exploratory-recall recipe walks a wing's tunnel graph with restart from a seed
drawer, accumulating visit counts per RowId and returning the most-visited drawers
(excluding the seed) ranked descending. It obeys B-1 (no math in the recipe, all
walk math lives in `SubstrateML.RandomWalks.walkWithRestart`), B-5 (capability gate
before any estate touch), B-6 (PRNG seed derived deterministically from the seed
drawer id via FNV hash64, no wall clock), I-1, I-2, I-3, and I-6.

**Exploratory recall** (`recall_exploratory`). Reads the tunnel graph for a named
wing via `GeniusLocusKit.recallTunnels`, builds a RowId-keyed adjacency from
drawer-to-drawer tunnel edges (only edges whose source and target drawer ids are
valid UUID strings), derives an FNV RNG seed from the seed drawer id string, and
delegates to `RandomWalks.walkWithRestart`. Returns `ExploratoryResult` records
(drawer UUID string, visit count) ranked by visit count descending with drawer id
as a stable tie-break. A seed absent from the adjacency returns an empty result. A
`k > 0` input truncates to the top-k results. Declares the `exploratoryRecall`
capability.

**RNG seed derivation.** The PRNG seed is `FNV.hash64(seedDrawerID)` in Swift and
`substrate_types::fnv::hash64(seed_drawer_id)` in Rust: both produce the same
64-bit value for the same UUID string, so the walk is reproducible and cross-version
deterministic on the same input. The hash input is the seed text as given; ARIA
passes `seed_memory_id` as its canonical lowercase UUID text in both ports. Free
association matches the seed and the tunnel endpoints up to letter case (LocusKit
`LocusID.key` / `id_key`): drawer ids are stored in their writer's case and a tunnel
can hold either, so a node is one drawer whatever spelling names it, and it reports
its smallest stored spelling. The node order is key order (text order for ids in
one spelling), and the edges come in the tunnel read order (`filedAt`, then id), so
when filing times tie the walk depends on the tunnel ids: one estate walks the same
in both ports and on every rerun, while two estates holding the same graph under
different tunnel ids can walk differently.
One request walks the same path in both ports: CK-FA-4 pins the recipe output for
a lowercase seed over uppercase ids to one literal in both ports (Swift
`lowercaseSeedWalksThePinnedPath`, Rust `ck_fa4_a_lowercase_seed_walks_the_pinned_path`).

## § 4.5: Inline distilled recall

`DistilledRecall` uses the same original-record recall geometry as exact
search. Each hit is rendered through ContextDistillLib at read time.
Its result carries the source drawer ID and compact text alongside a token
count and recall score. Normal recall containment gates apply.

The recipe result carries, per match, the token estimate of the distilled text (`tokenCount`) and of the full `content` (`originalTokenCount`), both through the one estimator (`ContextDistillLib.estimateTokens`, `TokenCompaction v1`). The kit defines the savings measurement (`DistilledSavings`) and the display grammar as pure functions gated by the shared vector; the recipe does not sum them. The ARIA surface sums over the rows it actually emits, so withheld bodies never count on either side. Growth is an increase (positive `savedTokens` is a saving; negative is growth). The skim field is defined but absent until `PassageViews.skim` is applied; its value is set by the caller when present. Both ports produce identical values from identical inputs; whether the ARIA surfaces feed them identical inputs depends on the emitted row set, which the Swift 50-row recall cap can shorten.

**Caller inputs and clock.** `DistilledRecall.Input` requires
`referenceExpansionLimits: ReferenceExpansionLimits` and `now: Date`. Rust
`run_distilled_recall(input, coord, handle, now, limits)` and
`run_distilled_recall_with_compression(input, coord, handle, now, limits, scorer)`
take `limits: ReferenceExpansionLimits` and `now: i64` in epoch milliseconds. The
recipe holds no limit settings and reads no wall clock. The Swift entry point
`run(input:estate:kit:)` is unchanged and passes no scorer; `run(input:estate:kit:scorer:)`
is the scorer overload. The limits construct `ContextDistiller` for the whole-document
fallback rendering on every strategy. The fallback converter is `intentSpanV23Attributed`,
which does not read the limits, so this contract claims no change to the rendered text
from them. The limits are forwarded to `ContextDistiller` and bind only its complete-form
dispatch (`completeFormV6` / `CompleteFormV6`), which the retained v23 converter does not
reach. The clock routes per port. Swift's recall runs at `now` (`recall(_:_:now:)`),
which also sets the learned-compression scorer deadline. Rust `now` reaches `recall_scored` and the scorer deadline. The
deadline is `now` plus 30 seconds in Swift (`LearnedEvidenceCompressor.scorerDeadlineAllowance`)
and `now` plus 30000 ms in Rust (`SCORER_DEADLINE_ALLOWANCE_MILLIS`, saturating).

**Opt-in learned compression.** `DistilledRecall.Input` adds
`compressionStrategy`, `targetTokens`, `preservationPolicy` and `compressionWorkLimit`.
The default
`.deterministic` retains the existing recipe path and savings estimator. Learned
selection runs after authorized retrieval and changes payloads, not recall ranks
or stored source text. Swift accepts an optional `TokenScorer` on `run`; Rust
provides `run_distilled_recall_with_compression`. Process composition supplies the
local scorer; the recipe owns neither a model session nor model installation.

`learned_preferred` uses the declared fallback when scoring is unavailable or
invalid. The default `preservationPolicy` is `bounded` in both ports, which permits
the existing deterministic projection. `completeSourceOnFailure` (Rust
`PreservationPolicy::CompleteSourceOnFailure`) is the opt-in alternative: it
preserves the complete source, including whitespace, on fallback. `compressionWorkLimit`
(Rust `compression_work_limit`) bounds the whitespace-delimited input words learned
compression examines. Its default is 16384 and it is clamped to 1 through 16384 (Swift
at initialization, Rust when the compression request is built). It is independent of
the model tokenizer and context limits.
`learned_required` refuses an unavailable provider rather than silently returning
a deterministic result. Protected names, dates, negation and attribution remain
source-bound; protected content that exceeds the budget reports `budget_unmet`.
Each `CompressionResult` carries attributed source spans, applied strategy,
status, requested/actual budget counts and provider identity when available.
The current consumer declares `unicode-whitespace-with-separators-v1` budget
units; these counts are distinct from the existing TokenCompaction savings
estimates and from LLMLingua WordPiece inference tokens. Compression executes on
the serving host at read time, independently of background producer preference.


**Text-pair display helper.** It returns only the display string, checks the
caller-supplied enable flag internally before counting, and returns an empty
string when disabled. Original and reduced text must describe the same authorized
content. An optional actual skim preview supplies the additional omitted count;
absence means no skim stage. If the preview grows, report direct original-to-final
growth/reduction rather than a negative omission. Counts include any legends in
the supplied text, exclude this display line itself, and remain advisory estimates.
The helper neither applies Skim nor changes recall or a stored preference.

`Consolidate`, `Recollect` and `Redistill` are removed. The stored factoid
tier and stored-distillation sweeps are no longer recipe contracts. See
[the retirement ledger](../decisions/DECISION_RETIRED_TECHNIQUES_LEDGER.md).


## § 4.6: Similar-recall recipe (1)

**Similar recall** (`similar_recall`, version `1.0.0`): the paraphrase door.
Swift `SimilarRecall` (`Recipe`, `Input(query:limit:filter:)` →
`Output(matches:)`) and Rust `run_similar_recall` (`SimilarRecallOutput`)
wrap `GeniusLocusKit.similarRecall` / `EstateCoordinator::similar_recall`:
the estate's corpus engine is probed on its default float slot (the
whole-record LSA lane) for the `limit` nearest drawers, which are hydrated
through `filter` and returned in the lane's own nearest-first order as
`PreciseMatch` rows (`id`, `room`, `content`, `score`, span hit) whose `score` is the
raw cosine similarity in [−1, 1]; `room` is the room display name, or the
empty string for an unknown parent node id, by the rule of § 4.10, and the
span hit follows § 4.10 too. No fusion
and no rerank (B-1: the recipe
carries no math of its own). `requiredCapabilities` is empty. An estate with
no registered corpus engine, or a lane that is dark for the query, yields
zero matches rather than an error. Its named consumer is the ARIA
`moot_recall_similar` operation. Like precise recall it runs from the
recipe type / free function directly and is not a catalog descriptor.

## § 4.7: Shaped recall (1)

**Shaped recall** (`shaped_recall`, catalog entry): one parameterized recipe
over GeniusLocusKit's named `RecallShape` preset roster. A named preset
selects the lane weights of one GLK `unionBest` / `matrixAware` recall
(door `recall_shaped`, bodies hydrated); an unknown preset name falls back to
`balanced` at the recipe level. `requiredCapabilities` is empty in both
ports and in both catalogs. Swift `ShapedRecall` (`Recipe`); Rust
`shaped_recall::run` (crate root `run_shaped_recall`) and
`shaped_recall::run_signal`.

The `session_hybrid` preset takes a separate path. Swift routes it through
NeuronKit `hybridRecall` (a scored lane plus cue terms derived from the
query), then applies the session hybrid-fusion boosts (§ 4.16) as a
secondary sort key. Rust runs the ordinary shaped GLK recall with the
preset's lane weights and applies the same fusion boosts to that output; it
does not call hybrid recall. The two ports therefore reach a
`session_hybrid` result by different paths, and the Swift path calls a
NeuronKit capability its declaration omits (§ 10.1).
BUG K-155: the Rust path emits no recall telemetry stamped with the caller's `now`
(the GeniusLocusKit recall metrics read the wall clock), so the Swift gate
`shapedRecallSessionHybridStampsCallerNow` has no Rust twin (§ 10.1 K-17).

The caller's `now` is a required input on both ports (Swift
`ShapedRecall.Input.now: Date`, on the preset and explicit-signal initializers; Rust
`shaped_recall::run(... now: i64)` and `run_signal(... now: i64)`), and the ports
route it as follows.

- Swift: on the `session_hybrid` path `Input.now` is forwarded to NeuronKit
  `hybridRecall(now:)`, which stamps its recall telemetry. The preset path and
  `runAssisted`'s `balanced` recall (§ 4.15) run at `now` through GLK
  `recall(_:_:now:)`. Only the explicit-signal path (GLK `querySignal`) and
  `runAssisted`'s `querySignal` reads cannot consume it, because Swift
  `querySignal` takes no caller clock (§ 10.1, K-5).
- Rust: `run` passes `now` to the GLK scored recall (`recall_scored`), which uses
  it for the cross-encoder idle release, lane dispatch and the fetch-cache window.
  `run_signal` passes `now` to GLK `query_signal`, which accepts and discards it.

**Room.** A shaped-recall match's `room` is the room display name, or the empty
string for an unknown parent node id, by the rule of § 4.10, on the preset path,
the `session_hybrid` path, the assisted presets (§ 4.15, which keep the rooms of
the rows they boost) and the `matches` projection of an explicit stored-signal
selection (§ 4.7.1). The signal result items themselves keep the raw parent node
id as their `room`. Swift resolves the node-name map inside the recipe through
GeniusLocusKit `resolveNodeNames`; Rust `shaped_recall::run` and `run_signal`
take it as the caller's `node_names` argument (a parent node id absent from the
map yields the empty string).

### § 4.7.1: Explicit stored-signal selection

`ShapedRecall` retains its named-preset initializer and adds an explicit
`signal` plus `mode` initializer. The selected branch calls GLK's governed
`querySignal` operation directly. `mode: only` obtains candidates from that
stored signal and bypasses every preset-driven fusion/reranking stage. The
supported signal is estate RI FP32; other combinations return the GLK
availability result, never the legacy balanced fallback.

Preserve the selected source evidence and authoritative read receipt. Source
items may also populate the existing `matches` projection; `appliedPreset` is
empty on a selected request. Legacy calls retain their matches/preset shape and
recipe-level unknown-preset-to-balanced behavior. ARIA continues its stricter
preset validation. `frontierK` becomes the explicit selected candidate budget,
validated by GLK rather than using the legacy preset clamping rule.

The recipe owns no vector math, model session or stored state. Conformance uses
its real public caller and the same pre-cap authorization/current-basis fixture
as GLK. Container/term recipes, structured fact questions and learned compression
remain separate future extensions.

## § 4.8: Scoped recall (1)

**Scoped recall** (`recall_scoped`): two inputs, two stages. Swift
`ScopedRecall.run(kit:handle:cue:query:filter:wing:limit:scopeHits:seedFacts:factMatches:now:)`
with `now` required (R-139) → `[ScopedMatch]`. The cue
recall, the fact-match read and the question search all run at `now`.
Rust `scoped_recall::run_scoped_recall` → `Vec<ScopedMatch>`.
Each match carries the span hit of § 4.10.

1. **Scope.** The short `cue` is searched through the corpus lanes only
   (`corpusOnly`, `raw`, body-free, `failClosed`) for `scopeHits` hits
   (default 20). An estate with no Corpus refuses that recall
   (`recallLaneUnavailable(.corpus)` / `RecallLaneUnavailable { lane: Corpus }`);
   the recipe reads the refusal as no cue hits, and the scope comes from the
   seed facts, their sources, the fact-matched memories and the tunnels below,
   never from the locus lane's newest rows. Any other recall error propagates.
   The cue then seeds facts: the `seedFacts` (default 10) nearest by fact vector
   (`factsNearest`) and the `seedFacts` matching its text by BM25
   (`factsMatchingText`), deduplicated by fact id, first occurrence winning;
   each seed fact's source memory joins. For each seed fact, the
   `factMatches` (default 10) memories that state it by span vector join
   (`memoriesForFacts(_:factIDs:limit:now:)`, one pass over the span-indexed drawers). Every drawer
   an active tunnel of any kind links to a hit or a fact source joins, from
   ONE batched read in both directions for all those anchors (LocusKit
   `activeTunnels(kinds:touching:direction:)` / `active_tunnels_touching`,
   through the GLK forward), bounded only by the denial-of-service guard
   `tunnelCap` / `SCOPED_TUNNEL_CAP` (65,536, the recall pool ceiling).
   Fact-matched memories are not walked. Membership comes from the cue, never
   from the question.
2. **Search.** The full `query` is searched inside the scope only: one
   `unionBest` / `matrixAware` recall whose frame carries `Filter.idIn(scope)`
   beside the caller's filter (and `inWing` when `wing` is set), hydrated
   `full`. Rank comes from the question.

Each match carries its id, room, body, fused score and how it entered the
scope: `hit`, `fact`, `fact-match` or `tunnel`, the first route in that order.
The room is the room display name, or the empty string for an unknown parent
node id, by the rule of § 4.10; each port resolves the node-name map inside the
recipe (Swift GeniusLocusKit `resolveNodeNames`, Rust
`EstateCoordinator::try_resolve_drawer_node_names`) and neither signature takes a
map. An empty scope returns no matches. The recipe sequences GLK verbs and owns no
math (B-1/B-2); read-only (B-6). It runs from the free function directly and
is not a catalog descriptor; its consumer is the ARIA `moot_recall_scoped`
operation. Gates: unit `Tests/CognitionKitTests/ScopedRecallTests.swift` (the read-fake cases); integration `Tests/Integration/CognitionKitIntegrationTests/ScopedRecallTests.swift`, `Tests/Integration/CognitionKitIntegrationTests/ScopedRecallTests+NoCorpus.swift` / `rust/tests/integration/scoped_recall/cue_neighbourhood.rs`, `rust/tests/integration/scoped_recall/seed_fact_memories.rs`, `rust/tests/integration/scoped_recall/no_corpus_scope.rs`.

## § 4.9: Composed recall (1)

**Composed recall** (`recall_composed`, version `1.0.0`): the composable
recall executor of DECISION_REVISION_TRACE_RECALL. Swift
`ComposedRecall: Recipe` (`Input = ComposedRecallRequest`,
`Output = ComposedRecallResult`); Rust
`composed_recall::run_composed_recall(coord, handle, request, now)`.
`requiredCapabilities` is empty. Registered in the catalog (§ 8).

The request carries the wire configuration `ComposedRecallConfig` (Codable /
serde, the same JSON in both ports: the GeniusLocusKit parameter enums'
shape, a `TunnelKind` as its raw integer, a `TunnelReadDirection` as its raw
string; every key required), the recall filter the caller built (lifecycle
plus the `as_of` bound as `eventBefore`) and the `as_of` instant. The
configuration names, per slot:

- **gather**: one or more sources, each a set of ids. `search(door, query?,
  limit)` runs an existing recall door as one GLK recall (`unionBest`,
  `matrixAware`, body-free, `door` as the request's door name, `query`
  defaulting to the configuration's) and takes its hit ids as a set;
  `chain(anchorIDs, kinds, direction, depth)` is GLK `chainWalk`. `combine`
  is `union` (source order, each id once), `intersect` (the first source's
  order) or `feed` (each source after the first scoped to the previous set:
  a search through `Filter.idIn`, a chain walk by keeping only the ids the set
  holds; the result is the last source's set). Gather never ranks.
- **sequence**: `boundRows` under the filter; `tunnelsAmong` only when the key
  is `chainPosition` or the split is `chainBreak`; `order` oldest first by
  `key`; `split` by `split`; `orderUnits` by `unitOrder`, newest first when
  `newestFirst`.
- **select**: one `scoreUnits*` read per signal in `score` (one column each,
  never fused; a signal whose source is not registered leaves its column
  absent and is reported in `absentSignals`); `threshold` with
  `thresholds` (membership only, order unchanged); `applyRevisions` when
  `revisions`; `pick` with `pick` and `limit`.
- **return**: `hydrateUnits` under a frame of the filter, `unitBudgetChars`
  per unit: the only body read.

The result carries the picked units (members' ids and times, every score
column, `replacedBy`, the bodies within the budget and the cut member), the
count of member rows the sensitivity ceiling withheld, the absent signals,
and the per-stage counts (gathered, bounded, units, after threshold, picked).

The recipe sequences GLK verbs and the GLK pure operators and does set
algebra on id lists; every scoring, thresholding, ordering and picking
computation is GeniusLocusKit's (B-1/B-2). Read-only (B-6). A configuration
is refused with `invalidConfiguration` (§ 6), before any read, when: `gather`
is empty; a search names an empty door or a limit below 1; a chain names no
anchor, no kind or a depth below 1; `select.score` names a signal twice; a
`floor`, `topN` or `topBand` threshold reads a column `select.score` does not
request; a `timeWindow` threshold has no `as_of`; `limit` or
`unitBudgetChars` is below 1. A threshold on a requested column whose source
is not registered is refused at the threshold. Nothing is defaulted. Gates:
`ComposedRecallTests+SharedCases.swift` / `rust/tests/composed_recall/shared_cases.rs`, both over the
GeniusLocusKit composed-recall fixture and the shared case file
`Tests/CognitionKitTests/Fixtures/composed_recall_cases.json`.

## § 4.10: Precise recall (1)

**Precise recall** (door `recall_precise`): a coarse grab followed by a named
precision reduction. The grab is one GLK `unionBest` recall with `raw`
scoring over a candidate pool (default 30, raised to at least `limit`); each
pooled hit becomes a NeuronKit `ReductionCandidate` carrying its dense
signal, and the named reduction composition from NeuronKit's
`CompositionGrid` (default `text`) re-ranks the pool; the top `limit` are
returned as `PreciseMatch` rows (`id`, `room`, `content`, `score`, event
time, span hit). The composition math is NeuronKit's (B-1). The recipe does not
reject an unknown composition name; validating it is the caller's
boundary. Swift `PreciseRecall.run`, Rust `precise_recall::run` (crate root
`run_precise_recall`). It runs from the free function directly and is not a
catalog descriptor; its consumer is the ARIA `moot_recall_precise`
operation.

**Tuning.** Before the reduction the recipe reads the estate's provisioned
recall tuning through GeniusLocusKit (Swift `provisionedRecallTuning(for:)`,
Rust `provisioned_recall_tuning`) and builds the composition with it, so a
tuned `mmr_lambda` applies (NeuronKit `CompositionGrid.named(_:applyingTuning:)`
/ `composition_grid::named_with_tuning`). An estate with no manifest yields
GeniusLocusKit's default manifest, with which the composition is unchanged. An
error from the read propagates: Swift rethrows GeniusLocusKit's error, Rust
returns `RecipeRunError::Substrate` with operation `provisioned_recall_tuning`;
the recipe returns no rows.

**Room.** A match's `room` is the display name of the room that holds the
drawer, looked up by the drawer's parent node id in a node-name map (node id
to wing and room name); it is the empty string when the hit carries no drawer
or the map does not know the parent node id. It is never the raw parent node
id. Swift resolves the map inside the recipe: `PreciseRecall.run` calls
GeniusLocusKit `resolveNodeNames(handle, parentNodeIds:)` over the pooled
hits' parent node ids and passes the map to NeuronKit
`ReductionCandidate.from(hit:coarseRank:nodeNames:)`; a resolution error
propagates to the caller. Rust takes the map from the caller as the
`node_names` argument and passes it to `ReductionCandidate::from_hit`.
Rust recipes that resolve the map themselves (§ 4.2 estate divergence, § 4.13
connected recall, § 4.8 scoped recall) call GeniusLocusKit
`EstateCoordinator::try_resolve_drawer_node_names`, which resolves a chest-filed
drawer to its room and returns a storage error, as Swift does (K-104 closed:
the infallible `EstateCoordinator::resolve_drawer_node_names` is removed). The
same rule holds for similar recall (§ 4.6), shaped and assisted recall (§ 4.7,
§ 4.15), scoped recall (§ 4.8), walk recall (§ 4.11), temporal recall (§ 4.12),
connected recall (§ 4.13) and transcript recall (§ 4.14), in both ports.

Where a recipe resolves the map itself, it first drops nil and empty parent node
ids, deduplicates and sorts the rest, and does not call the resolver when none
remain. Each port does this in one internal helper shared by every resolving
recall recipe (Swift: precise, temporal, connected, shaped, similar, transcript
and scoped recall; Rust: connected and scoped recall); in Rust the § 4.2
estate divergence lens uses it too. A Rust resolver already skipped an empty
id, which is not a UUID; the helper makes the skip explicit and saves the call
when nothing remains.

**Span hit (S-510, S-511).** Every recall match type carries the GeniusLocusKit
span hit (`SpanRerankHit`) of the recall hit the row came from, matched by id:
Swift `PreciseMatch`, `TemporalMatch`, `ScopedMatch`, `DistilledMatch`,
`WalkMatch` and `ConnectedMatch` (`spanHit`), Rust `PreciseMatch`,
`TemporalMatch`, `ConnectedMatch`, `ScopedMatch` and `DistilledMatch`
(`span_hit`; Rust walk recall returns `PreciseMatch` rows). It is absent when
the row has no recall hit (the selected-signal rows of shaped recall's
stored-signal path, § 4.7.1, and connected recall's walk-only rows, § 4.13), when
the hit was withheld (no drawer), and when the hit had none. Whether a hit has a
span is GeniusLocusKit's span stage's call: no recipe changes its recall request
to get one. Swift `session_hybrid` rows (§ 4.7) read the span from NeuronKit
`RecallStream.Page.spanHit(for:)`, and `GroundedSynthesis` passes the drained
pages' span hits into its synthesis page with its output unchanged. Partial-cue
recall's `CueMatch` carries none: it is built from the LocusKit frame recall's
drawers, not from recall hits.

## § 4.11: Walk recall (1)

**Walk recall** (`walk_recall`, catalog entry, version `1.0.0`): an
escalation ladder that runs the cheap stage first and stops at the first
confident result. Stage 1 is shaped recall with the `session_hybrid` preset
over a pool of 20. Stage 1 is confident when its top gap
`(s0 − s1) / max(|s0|, ε)` reaches 0.25 (the high-margin threshold of the
ARIA recall discrimination, repeated as a constant so CognitionKit does not
depend on the ARIA kit); a single result is confident and an empty result
is not. Otherwise Stage 2 runs precise recall (§ 4.10) with the
`hamming+text` composition and its result is returned. The outcome names
the stage that produced it and whether the ladder stopped early. At most two
recall calls are made; each stage carries the door of the recipe it runs
(`recall_shaped`, then `recall_precise`). `requiredCapabilities` is empty.
Federation tiers are not exercised; only the local estate is read.

The result shape differs between ports: Swift returns `WalkMatch` rows,
each carrying the stage that produced it; Rust returns `PreciseMatch` rows
and carries the stage on the outcome only. This is a C-7 gap (§ 10.1).
Rows of both stages carry the room display name and the span hit (§ 4.10) in
both ports.

Both ports take the caller's `now` and forward it into Stage 1 shaped recall
(Swift `WalkRecall.run(... now: Date)`, passed through `ShapedRecall.Input.now`;
Rust `walk_recall::run(... now: i64)`, passed into `run_shaped`). Stage 1 is the
`session_hybrid` shaped recall, so in Swift the `now` reaches NeuronKit
`hybridRecall(now:)`, and in Rust it reaches the GLK recall that `run_shaped` makes.
BUG K-155: the Rust Stage 1 path emits no recall telemetry carrying that `now`
(§ 4.7, § 10.1 K-17).
The walk's own stage gap, confidence test and ranking do not read it in either port.

## § 4.12: Temporal recall (1)

**Temporal recall** (door `recall_temporal`): recall that reads the date in
the question. Swift `TemporalRecall.run`, Rust `temporal_recall::run`
(crate root `run_temporal_recall`). Read-only and deterministic; it reads
no clock.

1. **Window resolution.** Explicit `from` / `to` bounds win (each
   `YYYY-MM-DD` or `YYYY-MM-DDTHH:MM:SSZ`; any other shape is refused);
   otherwise NeuronKit's query-date parser reads the query text. A
   month-only expression ("in July") expands against the event-time year
   span of the coarse pool itself, so the estate's own timeline, not a
   clock, supplies the candidate years. A query that asks for a date but
   states none ("when did X happen?") resolves no window and is marked
   `date-seeking`. The outcome reports the window source: `explicit`,
   `parsed`, `date-seeking` or `none`.
2. **Grab.** The same coarse, body-free `unionBest` / `raw` grab as precise
   recall over a wider default pool (120). The `dated` grab arm additionally
   unions in the drawers whose event time falls inside the window padded to
   its maximum, so evidence the lexical lanes missed can still join; the
   `pool` arm uses the lexical grab only.
3. **Window application.** The window may widen one day at a time, up to
   ±10 days, until the in-window members reach `limit`; each match reports
   the pad at which it fell inside (0 for the stated window). At most 200
   members are re-ranked by NeuronKit's affinity fold; the rest keep coarse
   order within their pad tier. `loose` mode ranks in-window members first
   and keeps the rest after them; `tight` mode returns in-window members
   only. A date-seeking query ranks memories carrying a real event date
   (event time different from filing time) first.
4. **Late hydration** of the surviving `limit` rows only.

`tight` mode with no resolvable window is caller misuse and fails. Swift
throws `TemporalRecallError` (`tightModeRequiresWindow`,
`invalidExplicitWindow`); Rust has no twin error type and returns a
`RecipeRunError` substrate failure carrying the same message text. Each
match carries id, room, body, event time, whether it fell inside the
window, and its pad. The room is the room display name, or the empty string
for an unknown parent node id, by the rule of § 4.10: Swift
`TemporalRecall.run` resolves the node-name map itself through GeniusLocusKit
`resolveNodeNames` over the pooled hits' parent node ids; Rust takes it as the
caller's `node_names` argument. It runs from the free function directly and
is not a catalog descriptor; its consumer is the ARIA temporal-recall
operation.

## § 4.13: Connected recall (1)

**Connected recall** (door `recall_connected`): multi-hop recall by graph
diffusion. Similarity search finds the first hop of a multi-hop question
and misses the second, which often shares no words with the question; this
recipe reaches it through the estate's connection structure. Swift
`ConnectedRecall.run`, Rust `connected_recall::run_connected_recall`.

1. **Anchor.** The same scored, high-recall grab precise recall uses,
   bodies hydrated.
2. **Graph.** Tunnels (validated edges) united with dream-produced
   associations (pending-review edges), read through GLK for the named
   wing, added in both directions; edges without a drawer endpoint are
   skipped. Association edges are walked unweighted.
3. **Diffusion.** One SubstrateML random walk with restart per anchor seed
   (default 3 seeds, 4,000 steps per seed, clamped to the 50,000-step
   ceiling exploratory recall uses, restart probability 0.15), each walk
   seeded from its seed drawer id by FNV-64, visit counts summed and ranked
   with an id tie-break. A seed with no edges contributes nothing; when no
   seed is connected the result is the anchor ranking unchanged.
4. **Fusion.** Reciprocal-rank fusion (k = 60) of the anchor ranking and
   the walk ranking, equal lane weights, id tie-break.
5. **Hydration.** Walk-only survivors are hydrated under the caller's
   filter plus the default gates (currently believed, trustworthy,
   sensitivity at most elevated); an id the filter excludes is dropped in
   both ports, so a stale edge cannot disclose a withdrawn, sensitive or
   filtered drawer. Hydration goes through the GeniusLocusKit verb (Swift
   `hydrate(_:ids:matchingFrame:)`, Rust
   `EstateCoordinator::get_drawers_matching_frame`); the recipe makes no
   direct LocusKit call. A failed hydration is the recipe's error: Swift
   rethrows GeniusLocusKit's error, Rust returns `RecipeRunError::Substrate`
   with operation `get_drawers_matching_frame`. It never yields a partial
   result.

Each match carries id, room, body, its source lane (`anchor`, `walk` or
`both`) and the span hit of § 4.10; walk-only rows carry none. The room is the room display name, or the empty string for an
unknown parent node id, by the rule of § 4.10, on anchor rows and walk-only
rows alike, in both ports. Each port resolves the node-name map inside the
recipe: Swift through GeniusLocusKit `resolveNodeNames` (errors propagate),
Rust through `EstateCoordinator::try_resolve_drawer_node_names`; neither
signature takes a map. Gates: `RecallRoomDisplayNameTests+ConnectedRecall.swift`, `RecallRoomDisplayNameTests+Recipes.swift` /
`rust/tests/connected_recall_room/room_display_name.rs`. Swift exposes the seed count and restart probability as
parameters; Rust fixes them at the defaults and takes the per-seed step
count (and `now`) as arguments. It runs from the free function directly and
is not a catalog descriptor; its consumer is the ARIA `moot_recall_connected`
operation. The fusion step is computed in the recipe (§ 10.1).

## § 4.14: Transcript recall (1)

**Transcript recall** (`transcript_recall`, version `1.0.0`; door
`memory_recall_transcript`): the fixed transcript composition. It issues
the ordinary balanced `unionBest` / `matrixAware` recall carrying a strict
transcript rerank directive, and requires GeniusLocusKit's pinned strict
reranker before it exposes any match. When the strict stage applied, the
recalled hits are returned as `PreciseMatch` rows in the reranked order,
together with the strict-stage evidence; each row's `room` is the room
display name, or the empty string for an unknown parent node id, and its span
hit follows the rule of § 4.10. When the strict stage is
unavailable, the recipe returns no matches and the evidence, never the
ordinary fused order presented as reranked output; the caller turns that
into an explicit unavailable response. A recall result that carries no
strict-stage report at all is a failure (Swift
`TranscriptRecall.Error.missingStrictOutcome`; Rust a `RecipeRunError`
substrate failure). `requiredCapabilities` is empty. Swift
`TranscriptRecall` (`Recipe`); Rust `transcript_recall::run` (crate root
`run_transcript_recall`), whose output also carries the cross-encoder
report.

**Catalog exemption.** Like similar recall (§ 4.6), transcript recall runs
from the recipe type / free function directly and is not a catalog
descriptor, although the Swift type conforms to `Recipe` and carries a
name. Its named consumer is the ARIA transcript-recall operation, which
fixes the composition; it is not a recipe a caller discovers and picks
from the catalog. Registering it later is a graduation in both ports
together (§ 8).

## § 4.15: Assisted recall (1)

**Assisted recall** (Swift `ShapedRecall.runAssisted`, Rust
`shaped_recall::run_assisted`): three named presets
(`assistedPresetNames` / `ASSISTED_PRESET_NAMES`: `routed`,
`topic_routed`, `lexicon_expanded`) that consult a derived signal and keep
the ordinary source retrieval path. `routed` reads the centroid signal and
`topic_routed` the topic signal through GLK `querySignal` (mode `only`,
top 3); the members or representative sources of those items then receive
a small rank boost over a `balanced` shaped recall of a widened pool.
`lexicon_expanded` reads the lexicon signal for up to eight distinct query
terms and appends up to eight expansion terms (at most 256 bytes) to the
query before the `balanced` recall; reads from two different signal
generations abandon the expansion. When the signal is unavailable the
recipe returns the plain `balanced` result. Both ports take the caller's `now`
(Swift `runAssisted(... now: Date, estate:, kit:)`, Rust
`run_assisted(... now: i64)`). In Swift the `balanced` base recall runs at `now`
(GLK `recall(_:_:now:)`); the `querySignal` reads cannot consume it, because Swift
`querySignal` takes no caller clock (§ 4.7, § 10.1 K-5).
Rust passes it to the base recall's `recall_scored`, which uses it, and to the
`query_signal` reads, which discard it. The receipt
(`AssistedRecallReceipt`) names the preset, the status (`applied` or
`unavailable`), the fallback (`none` or `balanced`) and the signal read
receipt, so an unavailable derived space is reported and never presented
as having run. The rank boost is computed in the recipe (§ 10.1). Not a
catalog descriptor; its consumer is the ARIA recall-lens operation.

## § 4.16: Session hybrid-fusion helpers

The post-processing behind the `session_hybrid` preset (§ 4.7), applied
after the primary recall and before the final limit. Two boosts, both
deterministic functions of the drawers, the filter and the query string:

- **Temporal window boost**: drawers whose event time falls inside the
  window expressed by the filter chain's created-after / created-before
  bounds are lifted; inactive when the filter carries no temporal bound.
- **Speaker-aware boost**: drawers captured through the MCP agent channel
  are lifted when the query refers to the assistant's own earlier
  statements; inactive otherwise.

Each boost is capped at 0.003 and added to a base score of
`1 / (rank + 61)`, so the boosts act as a secondary sort key: they reorder
near-equal neighbours and cannot lift a zero-evidence hit past a scored one.
The re-sort is stable. Cue terms derived from the query are capped at the
grounding-pool bound (200). Swift keeps the helpers internal
(`SessionHybridFusion`); Rust exposes them publicly as
`session_hybrid_fusion::{query_to_cue_terms, extract_temporal_window,
is_self_reference_query, boost}`. They are not recipes and not catalog
descriptors. The boost arithmetic is computed in CognitionKit (§ 10.1).

## § 4.17: Dataset utilities (non-catalog)

Three pure entry points over caller-supplied tabular rows (the tool layer
fetches them from a dataset store); they read no estate and are not catalog
descriptors.

- **Dataset associations** (Swift `DatasetAssociations.run`, Rust
  `run_dataset_associations`): the dataset twin of association rules. Each
  row is one transaction; each `column:value` pair is one item; the
  co-occurrence matrix goes to SubstrateML's `mineAssociationRules`.
- **Dataset cohesion** (Swift `DatasetCohesion.run`, Rust
  `run_dataset_cohesion`): a per-row anomaly score over numeric columns
  (robust z-score, `|x − median| / (1.4826 × MAD)`) and categorical columns
  (information-theoretic rarity), returning the top rows. This scorer is
  computed in CognitionKit (§ 10.1).
- **Dataset column entropy** (Swift `DatasetComplexity.runColumn`, Rust
  `run_dataset_column_entropy`): the dataset twin of the complexity lens:
  Shannon entropy of one column, and mutual information when a second
  column is given, through NeuronKit's complexity function; null values are
  excluded and counted.

## § 5: The read-sequence-shape archetype

Every lens recipe in § 4.2 is built to one archetype, and the archetype is
itself a design contract:

1. **Read the estate through the handle.** The recipe issues a read
   (a hybrid recall over a frame, a tunnel-graph read for a wing, a
   per-category distribution) through the passed estate handle and the
   GeniusLocusKit surface. It issues no write verb and touches no substrate
   state beyond what the read returns (I-2, I-6).

2. **Shape the read into the reasoning surface's input.** The recipe turns
   the substrate's natural form (a drawer-id edge list, a sparse
   co-occurrence, per-category masses, a set of action-outcome events) into
   the NeuronKit surface's input. The recipe adds no math (I-1).

3. **Surface the gated reasoning.** The recipe calls the one NeuronKit
   reasoning surface for its lens and returns that surface's reasoning
   result, named for the cognitive question. The numeric content is the
   reasoning surface's; the recipe shapes it into the recipe's typed output.

This archetype is why the lens-recipe surface is thin, pure, deterministic,
and parallel across versions: the port-sensitive reasoning lives once in
NeuronKit (which itself surfaces the gated SubstrateML / matrix-tier math),
and the recipe is a deliberate read on the conscious side of it. A new lens
recipe is added by reading the estate for an existing NeuronKit reasoning
surface: never by importing reasoning into CognitionKit.

## § 6: Error model

A recipe surfaces two kinds of failure, and the distinction is a contract,
not an accident:

- **A recipe-guard failure**: a fault the recipe itself detects before or
  during sequencing. This is a closed set: a required capability is
  unavailable (`missingCapability`, raised at the gate before any
  execution); a branch-deriving recipe got fewer inputs than its minimum
  (`insufficientBranches`); the plan list exceeds the DoS bound of 20
  (`tooManyPlans`); the origin corpus exceeds the DoS bound of 5000 entries
  (`tooManyOriginEntries`); two plans share a name (`duplicatePlanName`); a
  branch silently lost an origin concept (`silentConceptLoss`, non-
  recoverable, a disqualified branch can never be promoted, C-5); a
  tournament produced no rankable survivor (`tournamentNoWinner`); a
  destructive step requires confirmation that was not provided
  (`userConfirmationRequired`, a recipe never auto-confirms on the
  caller's behalf, B-3); a `cap` is not positive (`invalidCap`); or a
  recipe configuration cannot run as written (`invalidConfiguration`,
  carrying the configuration path and the reason; composed recall, § 4.9).

  The DoS-guard cases (`tooManyPlans`, `tooManyOriginEntries`) are checked
  after `insufficientBranches` and before `duplicatePlanName`, so they fire
  before any branch is derived. Their maximum values are constants in both
  ports (`MAX_MIGRATION_PLANS = 20`, `MAX_MIGRATION_ORIGIN_ENTRIES = 5000`)
  and their human-readable messages match across versions byte-for-byte.

- **A propagated substrate failure**: a read or verb behind the estate
  boundary failed (a recall, a tunnel read, a branch derivation). The
  failure names the operation and its cause and surfaces unchanged; a
  failed read is surfaced as a substrate failure, never as a silent empty
  result.

Outside the closed set, a few recipes name a caller-misuse or
unavailable-stage fault with a recipe-specific error. Swift throws a
distinct type; Rust reports the same fault through its existing error
types:

- Feels-like with an anchor absent from the recalled set: Swift
  `AnchorNotInRecalledSetError`; Rust builds the same typed value and wraps
  its text in a `SubstrateError`.
- Temporal recall's tight-mode and explicit-bound misuse: Swift
  `TemporalRecallError`; Rust a `SubstrateError` with the same message
  (§ 4.12).
- Inline distilled recall with `learned_required` whose compressor returns an
  Unavailable receipt: Swift
  `DistilledRecallCompressionError.learnedProviderUnavailable(reason)`; Rust
  `DistilledRecallError::LearnedProviderUnavailable(reason)`, the same reason
  text, from `run_distilled_recall` and `run_distilled_recall_with_compression`.
  A GeniusLocusKit recall failure in Rust passes through unchanged as
  `DistilledRecallError::Recall(VerbDispatchError)`.
- Transcript recall with no strict-stage report: Swift
  `TranscriptRecall.Error.missingStrictOutcome`; Rust a `SubstrateError`
  (§ 4.14).

The recipe-guard set is closed and parity-gated: its members and their
human-readable messages match across versions. A lens recipe, being
read-only, can only ever surface a propagated substrate failure or its
empty/neutral result; it raises no recipe-guard failure.

## § 7: Behavioral contracts

**B-1 (recipes implement no algorithms):** a recipe sequences reasoning;
all computation delegates to a NeuronKit surface. A recipe that implements
an algorithm has leaked across its boundary.

**B-2 (no direct substrate access):** a recipe reads and writes only
through NeuronKit or the passed estate handle. It never calls a substrate
kit (LocusKit, SynapseKit, CorpusKit, PersistenceKit, QueueKit) directly and
executes no SQL.

**B-3 (no autonomic destructive action):** a recipe never auto-promotes a
branch or auto-discards substrate state. Every destructive step is gated
behind explicit human confirmation (`userConfirmationRequired`).

**B-4 (recipes are stateless between calls):** a recipe holds no state
across invocations. State between a recipe's own steps lives in local
values or in the NeuronKit / GeniusLocusKit nouns it is handed.

**B-5 (capability declarations are verified before execution):** a recipe's
required capabilities are checked against the host's available set at the
top of the run, before any substrate touch. A recipe that cannot be fully
executed fails at the gate and never partially runs.

**B-6 (lens recipes are read-only and deterministic):** a lens recipe issues
no write verb and is a deterministic function of its inputs. It reads no
wall clock (a `now` value is passed in) and any walk or DP seed is derived
from its inputs, so the recipe is reproducible and the two versions agree on
shared vectors.

## § 8: The catalog and graduation

The catalog is an enumerable registry of recipe descriptors (name,
version, description, required capabilities) in stable declaration order.
It is the single place a recipe is registered for discovery, and the
`moot_list_recipes` tool reads exactly these values.

The catalog is a **parity anchor**: a descriptor's strings and field shape
match across the Swift and Rust versions byte-for-byte, so a descriptor
round-trips identically across the versions' wire shapes. The catalog
therefore lists exactly the recipes that exist in both versions.

A recipe **graduates** into the catalog only when: it has a named consumer; its caveats
are retired rather than relabeled; it fits the descriptor model; and both
versions of the recipe land together, so the anchor never sees a recipe
present in one version and absent from the other. A recipe registered in
the catalog is registered in both versions or in neither. This applies to
all recipe families: the two foundational recipes, the twenty lens
recipes, the three analytics recipes, and the five catalog-registered
recall recipes (shaped recall, exploratory recall, inline distilled recall,
walk recall and composed recall). That is thirty catalog entries, in this
order in both ports: `grounded_synthesis`, `migration_benchmark`, the
sixteen lenses from `keystones` to `estate_divergence` (including the
catalog-only `node_motion` and `lens_contradiction`), `association_rules`,
`formal_concepts`, `apriori_rules`, the four temporal and information
lenses `moment`, `rhythm`, `precedence`, `complexity`, then
`shaped_recall`, `recall_exploratory`, `distilled_recall`, `walk_recall`
and `recall_composed`. The recall recipes that run from the recipe type or
free function directly (similar, scoped, precise, temporal, connected,
transcript and assisted recall), the session hybrid-fusion helpers and the
dataset utilities have not graduated and are not catalog entries. The
catalog entries are listed in the concordance in
`COGNITIONKIT_INTERFACE.md` § 7.

## § 9: Invariants

**I-1 (recipes own no reasoning):** every recipe is a sequencer over gated
NeuronKit reasoning surfaces. A recipe never re-implements recall, synthesis,
centrality, community detection, the random walk, NMF, decay, drift, anomaly
detection, partial recall, the action-outcome model, the DP summary, the
benchmark, or the tournament: it shapes the estate into the surface's input
and the surface's output into a reasoning result. A recipe that reaches into
math a lower layer owns is non-conformant. (See § 5.)

**I-2 (recipes hold no substrate):** a recipe reads and writes only through
the passed estate handle and NeuronKit. It owns no estate, opens no estate,
instantiates no kit, and reaches no substrate kit's API directly.
(Consistent with B-2.)

**I-3 (the capability declaration is complete):** a recipe's
`requiredCapabilities` names every NeuronKit capability it will sequence.
A recipe that calls an undeclared capability is non-conformant; the gate
(B-5) is only sound if the declaration is complete.

**I-4 (no destructive step without confirmation):** every branch promotion
or multi-branch discard is gated behind explicit confirmation. A recipe that
performs a destructive substrate change without a confirmation token is
non-conformant. (Consistent with B-3.)

**I-5 (the catalog is a parity anchor):** the catalog lists exactly the
recipes present in both versions, and each descriptor matches across versions
byte-for-byte. A recipe registered in one version's catalog and absent from
the other's is non-conformant. (See § 8, C-7.)

**I-6 (lens recipes are pure and read-only):** every lens recipe is a
deterministic function of its explicit inputs. It issues no write verb,
reads no substrate state beyond the estate read it is handed, and reads no
wall clock (a `now` value is passed in; any seed is input-derived). A lens
recipe that writes or that depends on the clock is non-conformant.

**Clock rule (R-139, all recipes):** no recipe reads the wall clock for ranking,
filtering, gating or telemetry. A recipe that needs a time takes it from the
caller as a required `now` parameter (Swift `Date`; Rust the unit the receiving call
documents, epoch milliseconds where it feeds the recall clock) and passes it on to the
reasoning surface that stamps the
telemetry or reads the recall clock. No recipe body in either port reads the wall
clock. What remains is recorded as K-5 in § 10.1: Swift `querySignal` takes no caller
clock, and the staged clockless recipe entries call the clockless GLK `recall(_:_:)`
until AriaMcpKit passes `now`.
That is a known gap, not an allowed pattern.

## § 10: Conformance requirements

**C-1 (recipe-protocol conformance):** every recipe declares its metadata
and capability set and runs against a passed estate handle and kit; no
recipe opens an estate or instantiates a kit. (I-2.)

**C-2 (capability-declaration completeness):** every NeuronKit capability a
recipe sequences appears in its `requiredCapabilities`; the capability gate
is verified before execution. (B-5, I-3.)

**C-3 (no algorithm in a recipe):** a recipe's body is read, shape, and
sequence, no algorithm. A recipe whose result diverges from a direct call
to the underlying NeuronKit surface on the same shaped input is non-
conformant. (B-1, I-1.)

**C-4 (no direct substrate touch):** no recipe calls a substrate kit
directly or executes SQL; every substrate touch is a NeuronKit call or an
estate-handle read. (B-2, I-2.)

**C-5 (zero silent migration loss):** the migration-benchmark recipe
disqualifies any branch whose recall silently lost an origin concept; a
disqualified branch is retained with a typed reason and can never be
promoted. The disqualification gate is applied before ranking.

**C-6 (lens determinism):** every lens recipe is a deterministic function of
its inputs, no wall-clock read, no unseeded randomness; ties resolve on
stable keys so a lens recipe's result is reproducible. (B-6, I-6.)

**C-7 (full recipe surface on both versions):** both the Swift and Rust
versions realise the complete recipe surface (the two foundational recipes,
the twenty lens recipes, the three analytics recipes, the recall recipes of
§ 4.4 to § 4.16, and the dataset utilities of § 4.17) with matching recipe
names, descriptors, and result shapes, and bit-for-bit-equal numeric results
on shared vectors where a recipe surfaces a deterministic reasoning result.
A recipe present in one version and absent from the other is non-conformant.
The two catalog-only lens entries (`node_motion` and `lens_contradiction`)
are registered as descriptors in both versions; their implementing recipes
are forthcoming and will be added to both versions together when they land.
The distillation family is inline distilled recall alone: the stored
distillation recipes (`Consolidate`, `Recollect`, `Redistill`) were removed
from both catalogs and are no longer part of the surface this requirement
covers (the INTERFACE lists them under "Retired recipes" in § 6a), and
[the retirement ledger](../decisions/DECISION_RETIRED_TECHNIQUES_LEDGER.md)
records the retirement of the stored-distillation technique they
implemented. A recipe of this family returning in either version is bound
by this requirement again, in both versions together.
The places where the shipped ports do not yet meet this requirement are
recorded in § 10.1; recording them does not relax it.

**C-8 (catalog parity anchor):** the catalog descriptors match across
versions byte-for-byte; the catalog lists exactly the recipes present in
both versions; a recipe graduates into the catalog in both versions together
or in neither. (§ 8, I-5.)

**C-Det (cross-version determinism):** for every shared test vector, the
Swift and Rust versions of a lens recipe agree bit-for-bit on the reasoning
result they return, the keystone centralities, community partitions,
activation frequencies, theme loadings and reconstruction error, momentum,
bias differences and preference strengths with intervals, drift divergences,
anomaly scores, partial-recall matches, the Wilson-ranked predictions, and
the federated summary overlaps. Agreement holds because the recipe shapes
identically and the reasoning surface it sequences is itself cross-version
deterministic (`NEURONKIT_SPEC.md` C-Det).

### § 10.1: Known nonconformance in the shipped ports

The requirements above stand as written. The shipped code departs from
them in the places below; each is a defect to be fixed in the code, or a
ruling to be made, not a relaxation of the rule. Symbols are named rather
than line numbers.

**Rule departures**

- **K-2. Rust opens its own estate (I-2, C-1, C-4).**
  `run_migration_benchmark_sqlite` opens a `SqliteDrawerStore` from a path
  and constructs its own `EstateCoordinator`. Swift opens no storage.
- **K-3. Capability declaration and gate (I-3, C-2, B-5).** Two
  departures. (a) Swift `ShapedRecall` calls NeuronKit `hybridRecall` on
  the `session_hybrid` path while declaring `requiredCapabilities` empty
  (both catalogs also declare none). Rust shaped recall does not call hybrid
  recall, so the ports take different paths (§ 4.7); BUG K-155: the route
  difference leaves the Rust path without recall telemetry stamped with the
  caller's `now` (§ 10.1 K-17). (b) Rust migration
  benchmark never calls `verify_capabilities`: neither
  `run_migration_benchmark` (`migration_orchestration/run_migration_benchmark.rs`) nor the live path
  in `migration_live/run_migration_benchmark_sqlite.rs` (`run_migration_benchmark_sqlite`) checks the
  capabilities the `migration_benchmark` descriptor declares before it
  runs, while Swift `MigrationBenchmark.run` does. Every other Rust recipe
  that declares a capability (grounded synthesis, trust, association rules,
  apriori rules, formal concepts, exploratory recall) calls the gate.
- **K-4. Tournament not sequenced (§ 4.1, I-1).** Migration benchmark does
  not call the NeuronKit tournament; it ranks survivors itself in
  `MigrationRanking.rank` / `migration_ranking::rank` by
  `recallOverlap × meanReciprocalRank`, so the recipe owns ranking math.
- **K-5. Caller `now` not forwarded to clockless GLK verbs (R-139; § 9 clock
  rule).** No recipe body reads the wall clock in either port. Swift recipes
  cannot forward the caller's `now` into GLK `querySignal`, which takes no caller
  clock: `ShapedRecall` on the explicit-signal path and `runAssisted`'s
  `querySignal` reads. The staged clockless recipe entries call the clockless GLK
  `recall(_:_:)`, which reads the wall clock at its verb boundary, until
  AriaMcpKit passes `now`; they are then removed. Every other Swift recipe calls
  GLK `recall(_:_:now:)` with its `now`. Rust passes `now` to `recall_scored`, and
  to `query_signal`, which accepts and discards it.
- **K-6. Math computed in CognitionKit (B-1, I-1, C-3).** Reciprocal-rank
  fusion of the anchor and walk rankings in connected recall (§ 4.13); the
  rank boost in assisted recall (§ 4.15); the temporal and speaker boosts of
  the session hybrid-fusion helpers (§ 4.16); the robust z-score and rarity
  scorer of dataset cohesion (§ 4.17).
- **K-7. Direct LocusKit call (B-2, C-4).** Feels-like (`PartialCueRecall`
  / `run_partial_cue_recall`) computes each recalled drawer's fingerprint
  families with LocusKit's `EstateFingerprintFamilies` directly rather than
  through a GeniusLocusKit or NeuronKit surface. Both ports do this.

**Port parity gaps (C-7)**

- **K-8. Formal concepts.** Rust `FormalConceptsOutput` lacks the cover
  deltas, the implication basis and the per-concept stability Swift returns;
  Rust alone exposes `run_formal_concepts_receipt` /
  `FormalConceptsReceipt` (§ 4.3). The shared `formal_concepts` catalog
  descriptor (I-5, Swift's text) names cover deltas and the Duquenne–Guigues
  implication basis, which the Rust recipe does not yet return.
- **K-10. Walk recall result shape.** Swift returns `WalkMatch` rows with a
  per-row stage; Rust returns `PreciseMatch` rows with the stage on the
  outcome only (§ 4.11). Rows of both ports carry the span hit (§ 4.10).
- **K-11. Lens entry shapes.** Rust `run_precedence` takes pre-read audit
  entries and Rust `run_rhythm` takes pre-read slices (with
  `run_rhythm_from_estate` as the estate-reading form); the Swift
  `Precedence.run` and `Rhythm.run` read the estate themselves. Rust
  `run_rhythm` and `run_precedence` return no `Result`.
- **K-12. Temporal recall errors.** Swift has `TemporalRecallError`; Rust
  surfaces the same misuse as a `RecipeRunError` substrate failure (§ 4.12).
- **K-13. Connected recall parameters.** Swift exposes the seed count and
  restart probability; Rust fixes both at the defaults (§ 4.13).
- **K-14. Session hybrid-fusion visibility.** The helpers are internal in
  Swift and public in Rust (§ 4.16).
- **K-15. Capability-gate error shape (C-7 error parity, § 6, B-5).** A
  failed gate is `RecipeError.missingCapability` in Swift and
  `RecipeRunError::Recipe(RecipeError::MissingCapability)` in Rust grounded
  synthesis and trust, which propagate it unchanged. Rust
  `run_association_rules`, `run_apriori_rules`, `run_formal_concepts` (and
  `run_formal_concepts_receipt`, which shares its gate) and
  `run_exploratory_recall` instead map it to
  `RecipeRunError::Substrate(SubstrateError)` with operation
  `capability_gate` and the debug text of the `RecipeError` as detail, so a
  caller cannot match the `missingCapability` case. Unreachable today:
  the Rust callers pass `shipped_capabilities()`, which returns every
  capability, so the gate cannot fail; the divergence surfaces as soon as
  a capability is withheld.
- **K-17. Rust grounded synthesis and `session_hybrid` call GLK recall, not hybrid
  recall (C-7, R-139).** BUG K-155. Swift `GroundedSynthesis` and the
  `session_hybrid` path of `ShapedRecall` (and so `WalkRecall` Stage 1) go through
  NeuronKit `hybridRecall(now:)`, which stamps `neuronkit.recall.candidate_count`
  with the caller's `now`. Rust `run_grounded_synthesis` calls GLK `recall_scored`
  and `recall` directly, and Rust `session_hybrid` calls `recall_scored` and then the
  fusion boosts (§ 4.16); neither calls `neuron_kit::hybrid_recall`, and the GLK
  recall metrics are stamped from the wall clock. No Rust recall telemetry carries
  the caller's `now`. Swift gates `groundedSynthesisStampsCallerNow` and
  `shapedRecallSessionHybridStampsCallerNow`
  (`CognitionKitTelemetrySuite+CallerClockRecallTelemetryTests.swift`) therefore have no Rust twin until the
  ruling on K-155 lands.
- **K-18. Provisioned-tuning read in GeniusLocusKit (C-7 error parity, § 6;
  GeniusLocusKit lane).** Rust grounded synthesis propagates an error from
  GeniusLocusKit `provisioned_recall_tuning` as `RecipeRunError::Substrate` with
  operation `provisioned_recall_tuning` (§ 4.1). Swift `GroundedSynthesis` does not
  read the manifest itself: NeuronKit `hybridRecall` reads it, and since NeuronKit
  3.1.6 it propagates that error and the error of its `chest_recall_diversity`
  preference read, so the Swift recipe rethrows GeniusLocusKit's error and returns
  no output. NeuronKit 3.1.6 closed the NeuronKit half of this item. Rust grounded
  synthesis does not call `neuron_kit::hybrid_recall` (K-17) and does not read the
  `chest_recall_diversity` preference; Swift grounded synthesis reads it through
  `hybridRecall`. What remains is the GeniusLocusKit verb (Swift
  `provisionedRecallTuning(for:)`, Rust `provisioned_recall_tuning`), which raises
  an error only when it cannot reach the estate, and the ports differ on when that
  is. Swift raises `estateNotOpen` only when the handle names no open estate.
  Rust raises `EstateNotOpen` for a handle that names no open estate, and
  `EstateQuiesced` for an estate that is still open but quiesced or draining; the
  mount-state check runs before the open-estate check. In Swift a quiesced estate
  passes the tuning read and the recipe fails at `recall` with `estateQuiesced`, so
  grounded synthesis errors on a quiesced estate in both ports; only the verb that
  raises differs. In both ports a refused or failed manifest read, or an
  undecodable manifest, yields the default manifest, so a storage refusal of that
  read is not surfaced. The errors precise recall (§ 4.10) and grounded synthesis
  propagate are therefore the ones that verb raises; widening it is the
  GeniusLocusKit lane's.
- **K-19. Apriori refusal shape (C-7 error parity, § 6; S-683).** When
  GeniusLocusKit refuses the audit-log mine because the estate is quiesced or
  draining, Swift `AprioriRules.run` rethrows GeniusLocusKit's
  `estateQuiesced` unchanged. Rust `run_apriori_rules` returns it as
  `RecipeRunError::Substrate` with operation `mine_apriori_rules` and the
  debug text of `VerbDispatchError::EstateQuiesced` as detail, so a Rust
  caller cannot match the GeniusLocusKit case. In both ports a refused mine
  is an error and returns no rules, never an empty rule set. The twin tests
  `aprioriRulesQuiescedMineIsErrorNotEmptyRules` and
  `apriori_rules_quiesced_mine_is_error_not_empty_rules` pin it.

## § 11: Self-report telemetry

CognitionKit emits self-report metrics through IntellectusLib at recipe-run
boundaries. Monitoring is **off by default**; off-path cost is a single
atomic load plus branch (~1 ns, zero allocation).

### § 11.1: Emit contract

Every foundational recipe emits a **start** and a **complete** metric using
the stable name `"cognitionkit.recipe.run"`:

| tag | start value | complete value |
|---|---|---|
| `recipe` | recipe name (e.g. `"grounded_synthesis"`) | same |
| `status` | `"start"` | `"complete"` |
| `step_count` | absent | number of items processed |

The metric value is `1.0` on start and the step count on complete. Only the
two foundational recipes emit; no lens, analytics or recall recipe emits.
The metric name is public as `CognitionKitMetrics.recipeRun` in Swift; in
Rust it is a crate-internal constant, and the emit helpers are internal in
both ports.

The `step_count` for **GroundedSynthesis** is the number of drawers that fed
synthesis, after the optional `cap` (Swift `rowsToSynthesize.count`, Rust
`drawer_count`); it equals the output's drawer count. For
**MigrationBenchmark** it is the number of plans benchmarked (`plans.count`).

The `ts` field is epoch seconds captured once at the validated recipe-entry
point (after capability and guard checks pass). The value is caller-supplied
to the emit helper: no clock is read inside the emit function itself, nor in
the recipe body. Both recipes in both ports stamp the caller's `now` in epoch
seconds: Swift `input.now.timeIntervalSince1970` (grounded synthesis and
migration benchmark), Rust the caller's `now` (epoch milliseconds) divided by
1000 (`run_grounded_synthesis*` and `run_migration_benchmark`).
The Bradley-Terry telemetry that `Bias` causes NeuronKit to emit is not a recipe
emit, but its timestamp is the caller's `now` in both ports: a `Date` in Swift,
and in Rust epoch milliseconds converted to seconds at the `learned_preference`
call.

### § 11.2: Emit placement

- **Start** is emitted AFTER all precondition guards (capability gate, the
  `invalidCap` check for grounded synthesis; for migration benchmark the
  `insufficientBranches`, `tooManyPlans`, `tooManyOriginEntries` and
  `duplicatePlanName` checks). A metric is only emitted if the recipe body
  will actually run.
- **Complete** is emitted AFTER the return value is fully assembled and
  BEFORE the `return` statement. The return value is identical whether
  monitoring is on or off (C-Det invariant).

### § 11.3: Test isolation

Tests that call recipe `run()` functions must hold the process-wide
`CognitionTestMutex` (declared in `CognitionTestMutex.swift` in the shared
`Tests/CognitionKitTestSupport` target, instance `cognitionTestMutex`) for their entire
duration. The mutex prevents a
concurrent telemetry test that holds the Intellectus singleton enabled from
receiving emissions from non-telemetry tests in its capturing sink.

The Rust telemetry integration tests use a `static GLOBAL_LOCK:
OnceLock<Mutex<()>>` acquired at the top of every test that touches the
singleton.

### § 11.4: Conformance (C-Tel)

**C-Tel (telemetry conformance):** when monitoring is disabled, both Swift
and Rust recipe implementations emit zero metrics. When monitoring is
enabled, each recipe emits exactly one start metric and one complete metric
per invocation. The recipe's return value is bit-identical whether monitoring
is on or off (C-Det extension: the telemetry path does not affect output).

---

*End of CognitionKit Specification.*
