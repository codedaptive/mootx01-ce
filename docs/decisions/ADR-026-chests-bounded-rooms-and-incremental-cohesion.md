---
status: proposed
question: How does the estate keep every per-write cost linear when a room grows without bound, and how does the anomaly sweep stop paying a square on every write?
authors: MOOTx01 maintainers
date: 2026-11-08
relates_to:
  - docs/reference/LOCUSKIT_SPEC.md
  - docs/reference/LOCUSKIT_INTERFACE.md
  - docs/reference/GENIUSLOCUSKIT_SPEC.md
  - docs/reference/GENIUSLOCUSKIT_INTERFACE.md
  - docs/reference/ARIA_MCP_INTERFACE.md
  - docs/decisions/ADR-007-data-movement-trust-and-version-ladder.md
supersedes: none
context:
  - Found 2026-09-18 while building the 1.1 benchmark artifacts; the same shape exists on the live production estate.
  - Two Rust parity defects found the same day are fixed separately and are not this decision.
---

# ADR-026: Chests: bounded rooms and incremental cohesion

## Summary

Every room gains one level below it, the **chest**, holding at most 500
drawers. Drawers are placed into chests by a Morton-interleaved sort of a
SimHash of their content: the key is the topic. A chest that reaches 500 is
re-binned in one pass, sorted by key and cut into chests of 250, so every
chest is under the limit by construction and nothing is left for a later
pass to repair. The anomaly sweep scores per chest, incrementally per write,
with exact integer sums, so no write ever pays a cost proportional to the
square of anything.
Rooms keep their meaning: they stay the address the AI and the user use, and
the scope every room-level read covers. Chests are below the address and are
not shown on the ARIA surface, except that the topology snapshot may report a
room's chests as unnamed groups (D1).

## What this solves

### 1. The square

The anomaly sweep (`AnomalyFlagSweep.swift`, `anomaly_flag_sweep.rs`,
born 2026-08-20 with the comment "O(n²) per room, acceptable on the
maintenance path") scores a room by comparing every drawer's content to
every other drawer's content, character 3-shingle Jaccard, and flags a
drawer anomalous (bit 26) when its mean similarity to its room mates is two
standard deviations below the room's mean. That statistic is the estate's
one lexical point of view on "belongs with its neighbours" and is kept.

Its cost is n² per room, paid whole every time any write dirties the room.
Nothing is remembered between passes. Measured 2026-09-18:

| room | drawers | pairs | observed |
|---|---|---|---|
| lme-s aggregate, Professional/work | 2,598 | 6.7 M | still running when the Rust harness gate killed it at 11 min |
| lme-s aggregate, 14 rooms | 19,195 | 32.9 M ordered | Swift finisher over 2 h 15 min and not done |
| live estate, fulcrum/general | 20,012 | 400 M | never measured; about 60× the benchmark's worst room |

The live estate has 45 wings and 889 rooms. Six rooms exceed 2,000 drawers;
the largest is 20,012. One capture into that room owes the full 400 million
comparisons on the next sweep.

### 2. The unbalanced tree

The tree is fixed at wing → room → drawer (node invariant I-NT-2: depth =
parent.depth + 1, max 2). Room assignment happens at capture, by the AI's
filing or a seeder's keyword lexicon, and neither is shaped by count. The
result is a handful of rooms that hold most of the estate (`general`,
`documentation`, `diary`) beside hundreds that hold a few drawers. Every
per-room cost, the sweep first among them, is paid on the shape the data
happened to arrive in.

## Decision

### D1. One new level: the chest

The node tree becomes wing → room → chest → drawer. Depth is fixed at three;
I-NT-2 becomes "max 3". Chests never nest. A drawer's `parent_node_id`
points at a chest; a chest's parent is a room; a room's parent is a wing.

A chest holds at most **500 drawers** (the split threshold). Chests are
filled to about half on a re-bin so ordinary growth does not split at once.

Chests are an estate-internal structure. The ARIA surface addresses rooms,
as today; a capture into a room is placed into a chest by the estate. The
estate map reports rooms and their drawer counts; chests are not listed.
Room-scoped reads (recall, filters, `drawers_in_wing_room`, the aggregate
fingerprint fold) cover every chest in the room.

One exception (Bob, 2026-11-12): the topology snapshot may report a room's
chests as unnamed groups, each of at most 500 drawers. A chest is still never
an address the AI or the user names, and the estate map and every other
surface still report rooms. The snapshot names no chest: the chests of
restricted and secret drawers, which LOCUSKIT_SPEC § 12 names `-hidden`, are
carried as unnamed groups like any other (R-354).

### D2. Placement: Morton-interleaved content order

The placement key is computed from the drawer's text. `ContentFingerprint`
(SubstrateML) is a 256-bit feature SimHash of the drawer's character
3-shingles, the same shingles the cohesion statistic scores, so chest
locality and the anomaly statistic measure one thing. It is a pure function
of the text, identical on every device and both ports, computed at capture,
at content rewrite and at re-bin, never stored. The stored drawer
fingerprint is NOT the input: it is structural (bitmaps, lattice, lineage
and capture week, channel and source), so two drawers about different
things filed the same way collide on it; it and every reader of it are
untouched by this decision. Placement key = the Morton (Z-order) interleave
of two bit orderings of the content fingerprint: the natural order and one
fixed permutation.
Both orderings are orderings of the same 256 bits, so every fingerprint bit
appears twice in the key, and its second copy is never the first key bit at
which two drawers differ. (That bit is at min(2a, 2b+1), where a and b are
the first differing positions in the natural and the permuted ordering.)
Sorting by the key is therefore exactly a sort by the fingerprint's bits in
one fixed order (0, 41, 1, 138, 2, 235, ...), and the key's locality is that
of a single sort. The key is deterministic, so Swift and Rust bin
identically.

- **Re-bin a room**: sort its drawers by key, cut into chests of 250, record
  each chest's key range. O(n log n); a 20,000-drawer room re-bins in
  milliseconds.
- **Place a capture**: binary search the room's chest ranges for the key.
  O(log chests).
- **Future**: a Hilbert curve over the same two orderings is expected to give
  slightly better locality at slightly more code; no measurement of that is
  recorded. Implement only if the Morton order measurably misplaces
  neighbours. The routing table and every reader are
  unchanged by that swap. (Noted in code at the key builder.)

### D3. The re-bin: the whole room, in one pass

- A chest at or above 500 drawers means the **room** is owed a re-bin.
- The re-bin takes every drawer in the room: count them, divide by 250,
  that is the number of chests. Sort every drawer by key, deal them into the
  chests in order, acquiring chests as needed and dropping the surplus. The
  room's range table is the cut points. One pass, whatever the room holds.
- Every chest that results is at 250 by construction. There is no second
  pass, no queue of half-finished repairs, and no dependence on the content
  clustering into anything: the key order is the split.
- The re-bin is paid by the dreaming cycle and by `mootx01 drain` as one
  duty batch per room; the resident pays it on its cadence. Oversized chests
  are not scored until the room re-bins.
- Chests can shrink through deletes. They are never merged between re-bins;
  the next re-bin rebalances them. A chest is dropped only when empty.
- **Ruled (Bob, 2026-09-18):** chests are internal structure, like an index
  rebuild. A re-bin writes the parent pointers as placement in one
  transaction and records one audit event for the re-bin, never one per
  drawer. Sync carries the pointer changes as rows, not as user events.
- **Ruled (Bob, 2026-11-12):** the topology snapshot may report a room's chests
  as unnamed groups; a chest is never an address (D1).

### D4. Arrivals and the room's ranges

No range table is stored. A chest's node name is its low key (128 hex
characters of the Morton key), so the room's ranges are its chest children
sorted by name: each runs from its own low key to the next chest's low key,
the last open above. A capture is placed by binary search over those names;
a key below every low key goes to the first chest. A room with no chests
places on the room itself until its first re-bin (D6). Placement is by key
only; there is no similarity pass on capture beyond the binary search. A
re-bin creates chests named by its cut points and tombstones the old ones.
Ruled 2026-09-18: lowest kit holds it (LocusKit, with the drawers), no
blob, no new column; one existing text column carries one new valid value,
self-healing as chests come and go, deterministic on both ports.

### D5. The sweep scores per container, incrementally, in integers

- The cohesion statistic is unchanged: mean pairwise character 3-shingle
  Jaccard, z-score, two-sigma outlier, bit 26.
- The unit is the **container**: a chest, or the room itself while drawers
  are filed directly on it (every room never re-binned). Never the room's
  whole subtree. First scoring of a container is at most 250,000 pairs; a
  container at or above capacity is skipped and its room owed a re-bin. No
  pass anywhere pays more.
- **Roster row.** The sweep keeps one checkpoint row per container in the
  queue store it already uses (no schema): the container, its room, the
  owed mark, and for every drawer scored its id, the digest of the content
  it was scored with, and its cohesion sum.
- **Integer sums.** Each pairwise Jaccard is quantised to 24-bit fixed
  point before it is summed into an integer. Sums are exact and
  order-independent, so incremental and batch, Swift and Rust, produce the
  same bits. This is what makes the conformance gate possible.
- **Flags are derived, never stored state.** Bit 26 is recomputed from the
  sums at the end of every pass. A crash between writing sums and writing
  flags costs nothing.
- **Add**: similarity of the new drawer against every roster member; each
  member's sum gains it; the drawer enters the roster with the total. One
  compare-and-swap of the row.
- **Remove**: the departed drawer's content is read back by id (a
  tombstoned drawer keeps its content); its similarities are recomputed and
  subtracted; it leaves the roster.
- **No modify, no pre-image (found while landing, 2026-09-18).** No verb
  rewrites a drawer's content in place: `moot_update_memory` is `mutate`
  (state and confirmation axes plus a note), supersession files a new
  drawer, expunge zeroes and tombstones. A roster digest can differ from
  the live one only for a drawer that is gone, which remove and the
  fallback cover. The pre-image stream this record proposed has no writer
  and is not built; a content-rewrite verb added later must write one
  first or accept the fallback.
- **Reconcile, not replay.** Each pass compares the roster's digests with
  the container's live digests and derives removed and added from the
  difference, applying them in a fixed order (removed, then added, by
  drawer id) against the roster as it stands. The row is the truth; any
  pass that dies is run again.
- **Fallback.** A case that cannot be done exactly (a departed member whose
  content cannot be read back under its digest; expunged content) rescores
  the container whole: 250,000 pairs, seconds.
- **First scoring of an existing container** is the add procedure applied
  to each drawer in turn, paid by the duty on its cadence, off the
  coordinator lock on both ports. Never inside `mootx01 upgrade`.
- Restricted and secret drawers stay outside the cohort.
- **Re-bin and the rosters.** A re-bin moves drawers between chests; the
  duty that ran it deletes the rows of the containers it retired and marks
  the standing ones owed, and the sweep's audit fold does the same when it
  meets the re-bin's `chestRebin` event, so a re-bin on another device is
  caught too.

### D6. Existing estates

No migration writes chests. On first open under this design a room with no
chests is chested lazily by the dreaming cycle: one re-bin of the room. Until that pass runs, room-scoped reads treat a drawer whose parent is
a room (depth 2) as its own chest of one, so nothing reads wrong in the
interval. `mootx01 upgrade` stays as fast as it is.

### D7. Sync and the version ladder

A chest node is a depth-3 node row. A 1.1 client receiving one through
CloudKit or federation would reject it under its own I-NT-2. Chests are
therefore gated behind the estate format version: an estate at the new
format never syncs to a client below it (ADR-007 version ladder), and the
schema-skew parking path already present in ConvergenceKit is the receiver's
behaviour for a node it cannot place.

**Chests converge across devices (ruled 2026-09-18).** A chest node's id is
derived: UUIDv5 over the room id and the chest's low key. With the key a
function of content, the cut points a function of the room's keys and the
id a function of the name, a re-bin is a pure function of the room's drawer
set: two devices that re-bin the same set write byte-identical node rows and
parent pointers, and sync merges rows that agree. Two devices that re-bin
different sets (one holds captures the other has not received) produce
partly different chests; every drawer's parent pointer merges last-writer-
wins and names a chest whose row also syncs, so both sides resolve, and the
next re-bin on either side over the merged set lands both on the same
chests. A drawer moved on both sides ends with one pointer and one chest
row on both.

**The key is over content, not the stored fingerprint (ruled 2026-09-18).**
See D2: the placement input is `ContentFingerprint`, a pure function of the
text, which is what makes a chest name derived from it the same on every
device.

### D8. v1.2: rooms

The same cut applies one level up: a room over a count of chests, or a
wing over a count of rooms, re-bins by key into siblings. What makes that a
separate decision is that room names are public addresses: the parent must
remain a valid address that routes, sub-rooms are flat path names
(`general/travel`), and room-scoped reads cover the subtree. Not in this ADR.

## Consequences

- Every per-write cost inside a room is linear in the chest, 500 at most.
- The only square left is the first scoring of a chest, bounded at 250,000
  pairs and paid once.
- A bulk import of any size settles in one re-bin batch per overflowing
  chest, with no operator step and no repair loop.
- The estate has one more node level, one more hop in every tree walk, and
  a routing table of chest ranges per room.
- The anomaly view improves: a drawer's peers are drawers whose fingerprints
  resemble it, not whatever arrived under the same name.
- Rooms of 20,000 drawers are still a filing problem. Chests bound their
  cost; they do not decide their meaning.

## Affected code

Counted 2026-09-18 with `rg` over product sources, tests excluded. Counts
are lines that name the symbol in that file; every site changes in the same
change, both ports. Classification: MUST_UPDATE changes with this ADR;
INTENTIONALLY_LEFT stays as is with the reason; VERIFY is a fact settled
before code is written.

### The tree (LocusKit, both ports): MUST_UPDATE

| symbol | Swift | Rust | change |
|---|---|---|---|
| Node depth invariant I-NT-2 | `NodeStore.swift` (4) | `node_store.rs` (6) | max 2 → max 3; depth 3 = chest |
| `Node` depth doc ("0 estate, 1 wing, 2 room") | `Node.swift` | `node.rs` | names the chest |
| `NodeStore.createNode` / `create_node` | 1 | 1 | admits depth 3 under a room |
| `activeNode(room, depth: 2)` in `DrawerStore.swift:2366` | 1 | twin | a drawer's parent is a chest; the room is one hop up |
| `InventorySnapshotInterpreter.swift:128` (`room.depth == 2`) | 1 | twin | walks chest → room |
| `resolveNodeNames(parentNodeIds:)` and every reader of `drawer.parentNodeId` / `parent_node_id` that means "the room" | `DrawerStore.swift` (40), `EstateVerbs.swift` (15), `Drawer.swift` (8) | `drawer_store_inmemory.rs` (55), `estate_verbs.rs` (30), `bitmap_evaluator.rs` (15), `drawer_store.rs`, `hashing_row_store.rs` (9) | resolves chest → room → wing; the `node_names` map the recall filter evaluates is keyed by the drawer's parent and must yield the room |
| `drawersIn(wing:room:)` / `drawers_in_wing_room` | `Estate.swift` (4), `DrawerStore.swift` (5), `EstateVerbs.swift`, `BundleMaterializer.swift` | `estate.rs` (4), `estate_verbs.rs` (9), `drawer_store*.rs` (19), `bundle_materializer.rs` (3), `telemetry.rs` | covers every chest of the room (subtree) |
| room aggregate fingerprint fold (`capture_n_drawers_room_aggregate_is_or_fold_of_all`, `node_bundle_store` rooms) | `BundleMaterializer.swift` | `node_bundle_store.rs`, `bundle_materializer.rs` | the room fold is the fold of its chests; chest folds are new rows in the same store |
| `reanchor` (drawer moves) | `EstateVerbs.swift` (19), `DrawerStore.swift` (5) | `estate_verbs.rs` (29), `drawer_store_inmemory.rs` (5) | target is a chest; a move between rooms picks the chest by key; both rooms dirtied for the sweep as today |
| Merkle rollup per room | `DrawerStore.swift` | `estate_verbs.rs` (rollup, NT_R1) | rolls chest → room → wing; the deferred bulk pass unchanged |

**Landed 2026-09-18 (LocusKit, both ports, suites green: Swift 990, Rust
801).** Every row above, plus dependants the suites and the read-through
found while landing: the wing read and the wing and room summaries (they
joined drawers on rooms only), the room Merkle root (now over the room's
subtree; a re-bin leaves it unchanged), the contradiction proposal's endpoint
resolver (it required a depth-2 parent), the inventory decoders (they refused
depth 3), the dataset-handle capture (a drawer like any other), and Rust
`resolve_node_names_for_drawers` (now the store's chest-aware resolver).
Surface: `Estate.chests(in:room:)`, `Estate.rebinRoom(wing:room:now:)`,
`Estate.chestRebinVerb`, `ChestRange`, the `NodeStore` chest functions,
`MortonKey.hex`; documented in LOCUSKIT_SPEC 3.12.0, LOCUSKIT_INTERFACE
3.16.0, ENGRAMLIB_SPEC 1.1.0, ENGRAMLIB_INTERFACE 1.2.0.

### Capture placement (GeniusLocusKit, both ports): MUST_UPDATE

| symbol | Swift | Rust | change |
|---|---|---|---|
| capture and `captureBatch` room resolution (create-on-demand, §7) | `Verbs/VerbSurface.swift` (17 parent-id sites) | `coordinator.rs` (28) | after the room resolves, place into a chest by Morton key: binary search of the room's chest ranges, the open chest when none matches |
| Morton key builder over the content fingerprint (new) | new | new | two bit orderings interleaved; Hilbert noted as the future swap; conformance vectors pin the key for fixed fingerprints |
| room chest-range table (new, in the queue checkpoint store) | new | new | per room: ordered chest ranges; rebuilt on split and re-bin |
| `resolveRoomNames` / `resolve_room_names` (sweep helper) | twin | `coordinator.rs` (2), `anomaly_flag_sweep.rs` (2) | walks chest → room |

**Landed 2026-09-18 (GeniusLocusKit and hosts, both ports).** `DutyKind.chestRebin`, `DutyLimits.anomalySweepChests` / `chestRebinBatch` and the settings keys `anomaly_sweep_chests` / `chest_rebin_batch`; the sweep rewritten per container over roster rows (D5 as amended); `reanchor` dirties containers; the resident, `dream` and `drain` pay the re-bin before the sweep; the harness count join (`smoke_verify.py`) hops a chest to its room; the Rust memory-list projection hops a chest to its room. Documented in GENIUSLOCUSKIT_SPEC 4.8.0, GENIUSLOCUSKIT_INTERFACE 4.6.0, LOCUSKIT_SPEC 3.12.1, LOCUSKIT_INTERFACE 3.17.0.

### The re-bin duty (GeniusLocusKit, both ports): MUST_UPDATE

| symbol | change |
|---|---|
| `DutyKind` (`DutyQueue.swift`, `duty_queue.rs`) | new kind `ChestRebin`; debt = chests at or above 500; one batch re-bins one chest completely |
| dreaming (`dream.rs`, `DreamCommand`, the dreaming cycle) | pays the re-bin batches |
| the duty workers in the residents (`ResidentDaemon.swift`, `runtime.rs`) | one worker for the new kind; scoring already off the lock on both ports |
| `mootx01 drain` (`drain.rs`, Swift twin) | settles `ChestRebin` before the sweep, so a finished estate has no oversized chest |

### The sweep (GeniusLocusKit, both ports): MUST_UPDATE

| symbol | Swift | Rust | change |
|---|---|---|---|
| `AnomalyFlagSweep.swift` / `anomaly_flag_sweep.rs` (whole file) | 14 | 12 | unit becomes the chest; roster row, integer sums, add/remove/modify, reconcile, fallback; oversized chests skipped |
| `ShingleSimilarity` | `NeuronKit` | `shingle_similarity` | a quantised 24-bit fixed-point form beside the float form; conformance vectors |
| `AnomalySweepSignal` (`Signals/AnomalySweepSignal.swift`, `signals/anomaly_sweep.rs`, `default_set.rs`) | 2 | 5 + 8 | debt counted in chests owed |
| the content-rewrite verb behind `moot_update_memory` (name fixed before implementation) | VerbSurface | coordinator | writes the pre-image to the checkpoint store before the drawer write; never for restricted or secret drawers |
| `MootProductIdentity` settings `duty_anomaly_sweep_rooms` | 4 | twin | becomes chests per batch |

### Surfaces and readers: VERIFY, then MUST_UPDATE where the read means "room"

| symbol | note |
|---|---|
| `AriaV2EstateDiagnostics.swift` / `estate_diagnostics.rs` (estate map, rooms with counts) | rooms only; counts sum their chests; chests not listed (D1). Open ruling: a chest count per room as a diagnostic |
| `CrossEstateFederation.swift` (11 parent-id sites) | federated reads must resolve chest → room the same way |
| `NeuronKit/maintenance_cycle.rs` (19) and Swift twin: I-NT-3 non-empty parent | VERIFY: a drawer's parent may now be a chest; the check stays non-empty parent only (the Rust-only sibling display-name check is removed, S-588) |
| `NeuronKit` `NodeMotion` / `node_motion.rs`, `node_anomaly.rs` (reanchor readers) | a move within a room between chests is not motion the lens should report; a move between rooms is |
| `VaultKit` `DrawerMapping` (10, both ports) | export writes wing/room; chests are not exported (they are re-derived on import) |
| `AriaMcpKit` `ToolDispatch.swift` (9 parent-id sites) | v1 residue; verify dead or route through `resolveNodeNames` |
| `Mootx01-App` `AppModel.swift` (reanchor, 9) | the app moves drawers between rooms; the chest is chosen by the estate |
| ConvergenceKit / sync of the `nodes` table | VERIFY: no synced-table entry for `nodes` was found in the GLK manifest by grep; whether node rows replicate at all is settled before implementation. If they do, D7's format gate applies; if they do not, chests are re-derived on each replica and D7 reduces to the format version |

### Substrate units: MUST_ADD (pure calculation, conformance-vectored, both ports)

| function | home | consumers |
|---|---|---|
| Morton key: interleave two bit orderings of a 256-bit fingerprint; the pinned permutation; a Hilbert variant later behind the same signature | EngramLib `MortonKey.swift` / `morton_key.rs` (the 256-bit engram home; landed 2026-09-18) | LocusKit placement, the re-bin |
| Deal into bins: cut points and ranges for sorted keys at a fill size; binary search of a key into ranges | EngramLib, beside the key (landed 2026-09-18) | the re-bin, capture placement |
| Content fingerprint: feature SimHash of a text's character 3-shingles, four FNV-1a salted feature hashes per shingle, integer bit votes | SubstrateML `ContentFingerprint.swift` / `content_fingerprint.rs` (landed 2026-09-18; SubstrateML spec § 5.5d) | LocusKit placement, the re-bin |
| Quantised similarity: 24-bit fixed-point form of the shingle Jaccard | no new function: `CohesionRoster.quantise` over the existing similarity (Swift `NeuronKit.ShingleSimilarity`, Rust `substrate_ml::shingle_similarity`; moving the Swift one down is the 1.2 maintenance item) | the sweep |
| Cohesion roster arithmetic: add / remove / replace a member's integer contributions; mean, standard deviation, z over the sums | SubstrateML `CohesionRoster.swift` / `cohesion_roster.rs` (landed 2026-09-18) | the sweep |

The kits call these and never reimplement them.

### Documents: MUST_UPDATE

- `docs/reference/LOCUSKIT_SPEC.md`, `LOCUSKIT_INTERFACE.md` (names I-NT-2; the tree; `drawersIn`), version bump + changelog.
- `docs/reference/GENIUSLOCUSKIT_SPEC.md`, `GENIUSLOCUSKIT_INTERFACE.md` (names the tree, the sweep, the duties), bump + changelog.
- `docs/reference/ARIA_MCP_INTERFACE.md` (estate map shape, if a chest count is added).
- `docs/engineering/SYSTEM_ENGINEERING_REFERENCE.md` (names the fixed-depth tree).
- `docs/concepts/` is read-only: the tree description there is a decision for the docs custodian, noted here, not edited by this change.

### Harness: INTENTIONALLY_LEFT (one check to keep true)

- Seeders write `wing` and `room`; placement into chests is the estate's. No seed changes.
- `seeding/smoke_verify.py:131-143` counts drawers per room by joining `drawers.parent_node_id` to `nodes.display_name`. With chests that join lands on the chest, not the room, and the per-room count check fails. MUST_UPDATE: join one more hop, or count by the room subtree. This is the single harness edit the ADR requires.
- The status board, measures and catalogs never read nodes.

### Not in scope (INTENTIONALLY_LEFT)

- Room and wing splits (D8, v1.2).
- The 502nd benchmark database with a wider room set (a seed decision).
- The governor's centrality graph cap (10,000 nodes): a separate cost, unaffected by chests.

## Rulings still open

- Whether the estate map exposes chest counts per room as a diagnostic.
- Whether a route-to-nearest-chest similarity pass is ever added on capture
  (D4 says no for now).

## What chests open up later (not decided here)

A chest is a locality bucket the estate did not have: drawers whose
fingerprints are neighbours, in groups of 250, with a range table over them.
That is an index, and these could read it. Each is its own decision.

- **Near-duplicate detection and consolidation.** Duplicates have
  near-identical fingerprints, so they share a chest. Dedup and the
  consolidation cycle's candidate set become per chest, O(250²), instead of
  per room.
- **Contradiction candidates.** The conflict sweep pairs within typed
  buckets; a chest is a second, content-based bucket that catches
  near-restatements the typed buckets miss.
- **Recall narrowing.** A query's own fingerprint maps to a chest range: a
  cheap first cut for the lexical lane on a very large room, before BM25
  runs.
- **Change detection.** Chest-level Merkle roots and fingerprint folds sit
  between drawer and room, so sync and drift checks can find which chest
  changed and rescan 250 drawers instead of a room.
- **Topology.** The governor's centrality graph, capped at 10,000 nodes
  today, could run over chest centroids: 80 nodes for a 20,000-drawer room,
  no cap needed, and the graph reflects content clusters rather than
  arrival.
- **Room health.** Chest count and per-chest cohesion are a two-number
  summary of a room's shape for the estate map: how big, how tight.
- **A chest vector.** The centroid of a chest's corpus vectors: no model
  call, a mean over vectors that exist, refreshed on the re-bin. A coarse
  first stage for vector recall (score a few hundred centroids, search only
  the top chests' drawers) that cuts the brute-force and MIH paths hard and
  gives HNSW a pruning hint; and a summary point a lens can name. Stored
  and answer-changing, so it needs two artifact sets to compare
  (2026-09-18, deferred to 1.2 with the prefilter fold).
- **Room and wing splits (D8).** The same re-bin one level up.

## Changelog

- 2026-09-18 v0.1: proposed, from the design conversation of 2026-09-18.
- 2026-09-18 v0.2: the split is the Morton re-bin alone; the topic split, the halving fallback and the multi-pass repair loop are removed (Bob).
- 2026-09-18 v0.3: the re-bin is the whole room, ⌈n/250⌉ chests, one pass (Bob); the audit/sync cost of re-bin moves is a ruling for the implementation.
- 2026-09-18 v0.4: re-bin moves are placement, one audit event per re-bin, no per-drawer events (Bob).
- 2026-09-18 v0.5: the list of computations chests open up later, for the roadmap.
- 2026-09-18 v0.6: no range table; a chest's node name is its low key (Bob: lowest kit, no blob, no new column). Substrate units landed in EngramLib and SubstrateML.
- 2026-09-18 v0.7: chest ids derive from room id + low key so re-bins commute across synced devices; the key is over a content SimHash of the shingles, not the structural stored fingerprint.
- 2026-09-18 v0.8: approved (Bob): D2 is the content fingerprint, a feature SimHash of the shingles, landed in SubstrateML as `ContentFingerprint`; the stored structural fingerprint and its readers are unchanged.
- 2026-09-18 v0.9: the LocusKit tree landed on both ports (placement, re-bin, derived ids with revival, room reads over the subtree, the `chestRebin` marker); the dependants found while landing are recorded under the tree table.
- 2026-09-18 v0.10: the duties landed on both ports (per-container roster sweep, the chest re-bin duty, hosts); D5 amended: the unit is the container and there is no pre-image, because no verb rewrites content in place.
- 2026-09-18 v0.11: measured on the lme-s aggregate (19,195 drawers, 14 rooms, five above 1,800 drawers): the per-room sweep of the 09-17 binary ran 7 h 48 m on one core without a write and was stopped; the chest re-bin plus per-chest sweep of this record's binary paid every duty in 195 s, 14 rooms chested, every lane settled.
- 2026-10-13 v0.11.1: Changelog wording: process references removed. No contract change.
- 2026-11-08 v0.11.2: D2's locality sentence corrected to what the key does: the interleave of two orderings of the same bits sorts exactly as one fixed bit order. The Hilbert note is marked unmeasured. No contract change.
