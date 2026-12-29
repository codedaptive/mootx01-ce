---
status: proposed
question: What does a large estate pay per record to be encoded, counted and served, and what must never be implied by an unset value?
authors: MOOTx01 maintainers
date: 2026-09-20
relates_to:
  - docs/reference/GENIUSLOCUSKIT_SPEC.md
  - docs/reference/SYNAPSEKIT_SPEC.md
  - docs/decisions/ADR-028-span-encode-throughput.md
supersedes: none
---

# ADR-030: Resident work is paid per record, never per array; residency is set, never implied

## Context

The membench aggregate (152,196 records in one estate, both ports) was the
first estate large enough to show three costs that grow with the array on
every batch, and one setting the product left to be implied. Measured
2026-09-20 on the 1.1.x tree with `sample` on the live residents:

- **The duty census.** Every governor tick (500 ms on the bench) asked
  every resident duty what the estate owed, and each answer was a census:
  the chest re-bin census counted the drawers of every chest (611 COUNT
  queries), the fact-extraction status folded every source, the subject
  census counted every drawer. 1,588 of 1,602 main-thread samples sat in
  the census and none in the span encoder; the span lane paid 64 spans per
  42 seconds with the machine idle. Nineteen hours per port.
- **The encode lane.** The fingerprint write per drawer went through the
  vector store's single-add path, which copied the whole resident array,
  rebuilt its partition table over every key, scanned every slot for the
  replaced key, and rebuilt the MIH index; the brute-force index copied the
  array again on its own add. Per record, the size of the array: ten hours
  per port for a few minutes of encoder work.
- **The span encode.** The span-encode duty wrote each drawer through the
  same immediate path: per drawer, a sidecar rewrite and both index
  rebuilds.
- **Residency.** `mootx01 serve` reads `MOOTX01_RESIDENCY`; unset means
  ram-resident with a budget of a quarter of physical RAM. Nothing in the
  installer, the daemon plist or the harness sets it. On this estate the
  resident indexes cost about 4.5 GB on Swift and 5.5 GB on Rust, roughly
  30 KB per drawer; that is the product's behaviour for every installed
  daemon, reached by omission.

## Decision

**D1. The census is incremental** (GENIUSLOCUSKIT_SPEC 4.12.0). Per open
estate the kit folds the audit events since its last look; a flag-only
verb (`setSubject`, `subjectRefused`) dirties the duty its flag feeds,
`encodeComplete` and `reindexComplete` dirty nothing, every other verb
dirties every duty; a duty's own batch dirties itself. A clean duty
answers from its last count. Landed in both ports.

**D2. A span-encode batch is one publication** (SYNAPSEKIT_SPEC 2.4.0,
GENIUSLOCUSKIT_SPEC 4.13.0). The duty opens the store's deferred window
before its first span write and publishes after its last; the window
appends in place, extends the partition table for the appended keys only,
flushes the sidecar once, swaps the array-store snapshot into the
brute-force index and adds to MIH incrementally; the live-key map outlives
windows. Landed in both ports.

**D3. The single-add path never pays the array** (SYNAPSEKIT_SPEC 2.5.0).
`appendDeferred` routes through the in-place batch path; a tombstone by
key resolves through the store's live-slot index; replacement detection
reads the live-key map; the brute-force index's own add and remove work
in place. Landed in both ports. The incremental
partition forms are pinned equal to a full rebuild by test on both ports,
as are the search results of N windows or N single adds against one build.

**D4. Residency is set, never implied.** Every launcher of a resident
writes `MOOTX01_RESIDENCY` explicitly: the installer's launchd plist, the
harness's serve environment, the app's managed server. The value written
is today's behaviour, `ram`, so nothing changes on disk or in memory; what
changes is that the setting is visible where the process is defined and a
future change of default is a diff, not a silent shift. Landed on the
Apple side: the installer's daemon plist environment (`InstallCommand`),
the harness `BENCH_PACE_ENV` (`RESIDENCY ?= ram`), and the app's
`ManagedServerProcess`. The Rust port does not read the key at all: its
residency is the code default (`ResidencyHint::default()`, ram-resident)
with no environment override, so its service unit carries nothing until
the port parses the key; that parity gap is recorded here, not papered
over by writing a key nothing reads.

**D5. Harness: the aggregate is fed per set and a stopped drain keeps it**
(ARTIFACT_BUILDER_SPEC v0.15, v0.16). One seam call per set (202 instead of
20,137 on membench); an imported aggregate whose import receipt names every
record as written stands on resume, its stale spool retired. Landed
in two changes.

**D6. The Rust span encoder's thread count is a set value** (CORPUSKIT_SPEC
2.14.0). `ProviderSpanEncoder` runs its `encoder_batch`-span chunks on
`MOOTX01_ENCODE_THREADS` scoped threads at once, each chunk one seam call,
the vectors reassembled in input order, so the thread count changes the
clock and never a vector. The key is written by every launcher of a Rust
resident: the systemd unit and the Windows task bake the install-time core
count, the harness's `BENCH_PACE_ENV` writes the build machine's; a missing
or malformed value falls back to the machine's parallelism with one stderr
line naming the fallback. The Apple span encoder runs on the Neural Engine,
so the Swift port reads the key, names it in the activation log line and
applies nothing. Why: sampled on the membench aggregate (2026-09-20), the
candle BERT forward pays its activation, softmax and residual passes on the
calling thread and only the matmuls reach the gemm pool, so one thread used
1.4 of 18 cores and the span lane paid 64 drawers of 32 spans in 45 s.

**D7. The span-encode duty's work items come from the store's own query**
(GENIUSLOCUSKIT_SPEC 4.14.0). Both ports' production context returns
`spanIndexDebtBatch` / `span_index_debt_batch` (active, non-empty, bit 27
clear, id order, filtered in storage). Before, the context walked every
active drawer 200 at a time and tested the bit itself, re-reading every
drawer already encoded on every batch: 16% of the span lane's thread on the
sampled aggregate and growing with progress, the same shape as D1.

**D8. The span write's delete has its own index** (SYNAPSEKIT_SPEC 2.6.0,
schema v7). `writeSpanVectors` deletes an item's previous span rows by
(item_id, model_id, kind, generation) before writing the new set; the
planner served that predicate from the model-plus-generation index, whose
range is every span row of the model, so each drawer's write walked the
whole span set and the lane slowed as the store grew (Swift 2,892 to 542
drawers a minute over 30 minutes, Rust 811 to 333). The index carrying all
four terms is declared and migrated onto existing estates by v6→v7. Both
ports.

**D9. The drained batch's Merkle rollup folds each level once**
(LOCUSKIT_SPEC 3.17.0). The rollup ran the whole chain per container, so a
64-drawer batch on a wing-per-item estate rehashed the estate root over all
20,137 wing nodes 64 times; sampled at the whole of the Swift drain thread on
the membench wing estate (2026-09-20), Swift's encode lane at 670 drawers a
minute against Rust's 1,000 on the same batch. Rooms, then wings, then the
estate root, once each per batch, the roots equal to the full recompute by
test. Both ports.

**D10. A posting-list removal is in place** (SYNAPSEKIT_SPEC 2.7.0). The
Swift multi-index hashing table copied a whole posting list to remove one
key from it, once per table per record, and searched the sorted list
linearly; a re-embed pass replaces every record's vector, so the Swift encode
drain sat entirely in that copy on the membench wing estate (2026-09-20).
Binary search and in-place removal, as the Rust twin already did.

## Measured after

Encode lane on the fixed binaries: Swift 7,590 queue jobs a minute over a
five-minute window (from about 2,000), Rust about 5,000 sustained. Spool
step 17 minutes to under 2. The span-encode rate on the fixed census is
recorded here when the aggregates reach it. The memory census of the Swift
resident at 152k records: 4.4 GB live, of which the resident BM25 and LSA
per-document structures are the bulk; the freed-page pool the allocator
retains is not a leak and is recorded so the next reader does not chase it.

## Consequences

- A resident estate's steady cost is per record written or read, on both
  ports; the array-sized costs are gone from the encode lane, the span
  lane and the census. The remaining per-record costs are the durable
  SQLite write and the queue's own row decode, which are real work.
- The first-ever REM-THETA basis retrain on a fresh large estate still runs
  on the governor loop and pauses the span lane for its duration (about
  half an hour at 152k records on Rust). Once per estate, then daily at
  most and only on 10% vocabulary growth; left as is, recorded here.
- 30 KB per resident drawer is the price of the ram-resident mode; whether
  that is right for a decade of filing is a separate ruling, and the
  disk-backed mode exists for the case where it is not.

## Changelog

- 2026-09-20 v0.1: proposed; D1, D2, D3, D5 landed the same day; D4 open.
- 2026-09-20 v0.2: D6 (Rust encode threads, a set value) and D7 (the duty's
  work items from the store query) added and landed; D4 still open.
- 2026-09-20 v0.3: D8 (the span write's delete index, schema v7) added and
  landed.
- 2026-09-20 v0.4: D4 landed on the Apple launchers and the harness; the
  Rust port's missing environment read recorded as a parity gap.
- 2026-09-20 v0.5: D9 (the batch rollup folds each level once) added and
  landed.
- 2026-09-20 v0.6: D10 (posting-list removal in place, Swift) added and
  landed.
