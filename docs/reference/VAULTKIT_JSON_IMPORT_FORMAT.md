---
title: VaultKit JSON Seed-File Format
version: 1.4.0
status: active
date: 2026-10-07
description: "Canonical definition of seed-file schema v1.2: the rigid, versioned JSON format consumed by the moot_json_import lane, both ports."
---

# VaultKit JSON Seed-File Format (schema v1.2)

This document is the authority definition of the seed-file format the
`moot_json_import` lane consumes. The format belongs to VaultKit, where the
importer lives (`Sources/VaultKit/JsonImportBridge.swift`,
`rust/src/json_import_bridge.rs`). Any other document describing this format
is a pointer to this one, not a second definition.

The lane is the fourth import lane beside the Obsidian/Markdown, MemPalace,
and GKF lanes. It is built for machine-generated interchange (benchmark
seeds, estate reconstruction, third-party reproduction), which drives its
three defining properties:

1. **Total pre-write validation.** The whole file is validated before any
   estate work. Any violation means ZERO writes and one error naming the
   first offending element. There is no count-and-skip; a partial estate is
   never produced.
2. **File order is ingestion order.** The `records` array order is
   semantic (supersession chains, timelines). The importer never sorts.
3. **Resumable, never overwriting.** A record the estate already holds
   exactly as the file says (same content, kind, event time, wing, room and
   subject) is skipped, so re-sending a seed whose import stopped part way
   writes only what is missing. A record whose lineage the estate holds with
   anything different is a hard error before any write. The importer never
   overwrites, resurrects or shadows an existing row.

## Top-level object

```json
{
  "format_version": 1,
  "name": "supersession-20260725",
  "records": [ ... ],
  "facts": [ ... ],
  "tunnels": [ ... ]
}
```

| Key | Required | Rule |
|---|---|---|
| `format_version` | yes | MUST equal `1`. Any other value is a hard error naming the version found. |
| `name` | yes | Non-empty seed name; carried into the audit receipt. |
| `records` | yes | Array (may be empty). Order IS ingestion order. |
| `facts` | no | Array; defaults to empty. |
| `tunnels` | no | Array; defaults to empty. |

The schema is rigid: an unknown key (at top level or inside any element)
is a hard error. A misspelled optional key silently changing an estate is
exactly the failure class this lane eliminates.

## `records[]`

```json
{
  "id": "r0001",
  "content": "…",
  "event_time": "2026-01-03T09:00:00Z",
  "wing": "Benchmark",
  "room": "supersession/chains",
  "kind": "prose",
  "sensitivity": "normal",
  "exportability": "private",
  "subject": "First sentence of the content.",
  "capture_date": "2026-01-03T09:00:00Z"
}
```

| Key | Required | Rule |
|---|---|---|
| `id` | yes | Non-empty; unique within the file. The lineage anchor: the drawer's lineage is `DrawerMapping.lineageID(forStableSourceKey: id)`, the exact FNV-1a-128 derivation the shipping importers use, for cross-port parity. |
| `content` | yes | Non-empty (substrate invariant I-5). |
| `event_time` | yes | UTC ISO8601 with a REQUIRED trailing `Z`. Exactly two shapes: `YYYY-MM-DDTHH:MM:SSZ` and `YYYY-MM-DDTHH:MM:SS.fffZ` (milliseconds, exactly 3 fraction digits). Offset forms (`+02:00`) are rejected. Components are calendar-validated (no Feb 30). |
| `wing` | no | Non-empty when present. Absent → the import's default wing. An empty string is an error, not a default. |
| `room` | yes | Non-empty room path. |
| `kind` | no | One of `prose` (default), `code`, `transcript`, `list`, `structuredJSON`, `imageCaption`. The system-managed kinds (`fingerprintOnly`, `dataset`) are not seedable. |
| `sensitivity` | no | One of `normal` (default), `elevated`, `restricted`, `secret`. |
| `exportability` | no | One of `private` (default), `public`. `public` is NOT allowed together with `sensitivity: secret` (substrate invariant I-22): the combination is rejected in total validation, never clamped. |
| `subject` | no | **Schema v1.1.** Optional caller-supplied subject line. Non-empty, ≤120 characters. An empty string is a hard error (omit the key to mark as subject-debt instead). When present, written via `setSubjectRepresentation`/`set_subject_representation` with pipeline version `import-v1` (bottom trust tier: regenerable by the backfill daemon). When absent, the record is subject-debt: the backfill daemon will regenerate a subject. The import receipt carries `subjectsProvided` and `subjectsDebt` counters for the file. |
| `capture_date` | no | **Schema v1.2.** Optional per-record capture timestamp. UTC ISO8601 with a REQUIRED trailing `Z` (same two accepted shapes as `event_time`; offset forms rejected for cross-port parity). When present, that record's drawer receives this instant as its `filedAt` clock (the ingest clock used for CRDT ordering, audit HLC physical time, and the capture-spread benchmark seam). Absent → the batch wall-clock is used: byte-identical legacy behavior. |

## `facts[]`

```json
{ "subject": "s", "predicate": "p", "object": "o", "record_id": "r0001" }
```

All four keys are required and non-empty. `record_id` MUST resolve to a
record `id` in the same file; the imported KG fact is anchored to that
record's drawer (inheriting its sensitivity/provenance bitmaps through the
standard `captureKGFact` seam).

## `tunnels[]`

```json
{ "from": "r0001", "to": "r0002", "kind": "references", "label": "…" }
```

| Key | Required | Rule |
|---|---|---|
| `from`, `to` | yes | MUST resolve to record `id`s in the same file. |
| `kind` | yes | One of the closed `TunnelKind` vocabulary, spelled as the Swift case names: `supersedes`, `references`, `blocks`, `validates`, `contradicts`, `derivesFrom`, `covers`, `elaborates`, `respondsTo`, `parent`. |
| `label` | no | Non-empty when present. Absent → the generated default `"<sourceWing>/<sourceRoom> -> <targetWing>/<targetRoom>"` (the same fill-in the palace lane applies, invariant I-5). |

## Ceilings

One budget covers the whole import (the `MemPalaceImportLimits` pattern):

- **Byte ceiling**: default 512 MiB, charged from the on-disk size before
  the file is read.
- **Row ceiling**: default 2,000,000 total elements
  (records + facts + tunnels).

## Failure contract

Any violation: the import performs ZERO writes and returns ONE error naming
the first offending element (`record[3] (id "r0004"): …`, `fact[0]: …`,
`tunnel[1]: …`). Validator error messages are pinned byte-identical across
the Swift and Rust ports; the determinism verification script compares
failure output as well as estate inventories.

## Import pipeline (context, not part of the format)

After validation the lane runs: one indexed lookup of the file's own
lineages → resume check (a record held exactly as the file says is skipped; a
lineage held by anything else is a hard error naming the record id and the
differing field) → pure frame build in file order for the records still to
write → windowed bulk write (`captureBatch`, 2,000-row transaction windows) →
subject attribution phase (records carrying `subject` have it written via
`setSubjectRepresentation` with pipeline `import-v1`; records without a
subject accrue debt for the backfill daemon) → intra-file relationship pass
(facts and tunnels not already present) → one deferred encode enqueue → audit receipt carrying
`seedSha256`, `subjectsProvided`, and `subjectsDebt`, so any estate is
traceable to the exact seed file that built it. The importer returns after
the encode enqueue; the drain barrier and dream are caller protocol steps.

## Addressing what you imported (`return_id_map`)

A record's lineage is deterministic (FNV-1a-128 of the record id), but the
drawer id is minted fresh at insert and no recall surface addresses a drawer
by lineage. A caller therefore cannot compute, client-side, which drawer a
record became.

`moot_json_import` accepts `return_id_map` (boolean, default `false`). When
true the reply carries a SECOND text block (a JSON object) alongside the
prose receipt:

```json
{"id_map": {"<record id>": "<drawer id>"}}
```

One entry per seeded record, keys sorted so the bytes are identical across
runs of the same seed. `JsonImportReport.drawerIDByRecordID` (Swift) /
`JsonImportReport.drawer_id_by_record_id` (Rust) carries the same map to
in-process callers, always: the argument gates only what the MCP reply
renders, because the ordinary caller wants the one-line receipt rather than
N id pairs.

Ask for the map whenever you must address what you imported: building
cross-references, reporting per-record outcomes, or scoring retrieval
against known records. The alternative (re-discovering each drawer by
searching for its own content) cannot be made exact, because ranking
decides what comes back and a room of near-identical records can bury the
row you are looking for at any search limit.

## Changelog

- **1.4.0 (2026-10-07)**: The import is resumable. A record the estate
  already holds exactly as the file says is skipped instead of refusing the
  whole file; a record whose lineage is held with different content is still
  a hard error before any write. Facts and tunnels already present are not
  filed again. The schema is unchanged.
- **1.3.0 (2026-08-20)**: Schema v1.2: added optional `capture_date` field on
  records (mission P2a). UTC ISO8601 instant; same accepted shapes as
  `event_time`; offset forms rejected. When present, the record's drawer
  `filedAt` equals this value (enabling spread-capture benchmark estates where
  records simulate being filed at distinct historical instants). The capture
  HLC physical time also derives from this value. Absent = batch wall-clock
  (byte-identical legacy behavior). Both ports, both parser and pipeline.
  Cross-port golden pin: `capture_date "2026-01-15T10:00:00Z"` → `filedAt`
  = 1768471200000 ms.
- **1.2.0 (2026-08-12)**: Added the `return_id_map` argument to
  `moot_json_import` and `drawerIDByRecordID` / `drawer_id_by_record_id` to
  `JsonImportReport`, both ports. The import pipeline already built the
  record-id → drawer map to resolve fact and tunnel endpoints and then
  discarded it; it is now carried out to the caller. Off by default, so the
  ordinary receipt is unchanged (one text block); when requested the reply
  carries a second block holding the map as JSON with sorted keys.
- **1.1.0 (2026-08-09)**: Schema v1.1: added optional `subject` field on
  records (mission MXE-JI-4). Non-empty, ≤120 chars when present; empty
  string is a hard error; absent = subject debt. Written via
  `setSubjectRepresentation` with pipeline `import-v1` (bottom trust tier).
  Import receipt now carries `subjectsProvided` and `subjectsDebt` counters.
  Pipeline description updated to include the subject attribution phase
  (Phase 5.5). Error message updated from "schema v1" to "schema v1.1".
- **1.0.1 (2026-08-08)**: Documented the I-22 validation rule:
  `sensitivity: secret` + `exportability: public` is rejected in total
  validation (the storage gate refuses the combination on every write;
  rejecting pre-write preserves the zero-partial-write contract).
- **1.0.0 (2026-08-08)**: Initial canonical definition of seed-file
  schema v1, authored with the `moot_json_import` lane (mission MXE-JI-1).
