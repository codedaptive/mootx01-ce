---
title: "ADR-031: the fact extractor's host is a compile-time choice"
version: 0.2.0
status: superseded
date: 2026-10-20
superseded_by: "../reference/FACTEXTRACTIONKIT_SPEC.md § The mootai child"
description: "The NuExtract engine can run in the resident or in a worker child; a build ships one host, chosen by a define, so the two can be measured side by side before a default changes."
---

# ADR-031: the fact extractor's host is a compile-time choice

## Status

Superseded on 2026-10-20 by mootai-wire-in. Every fact-extraction and
classifier model a process runs is carried by the process's one `mootai serve`
child (FACTEXTRACTIONKIT_SPEC § The mootai child, MODELRUNTIMEKIT_SPEC § The
model worker program), so no build chooses between a worker and an inline
host and the measurement below is not run. The in-process engines this record
names stay: the mootai child hosts `CoreAINuExtractInlineFactExtractor` (Swift)
and `CandleNuExtract` (Rust). An iOS build, which cannot spawn a child, would
host the same engine in its process; that host is designed when an iOS target
is built. The text below is the record as proposed.

## Context

Both ports run the NuExtract fact extractor in a worker child: the parent
owns pipes and lifecycle, the child owns the model and KV cache, requests
are serialised over framed JSON, and the child is recycled on a request
budget and reaped on idle. The shape was introduced on 2026-09-02 for the
adornment miner against the Core AI beta runtime, whose RSS after requests
read as if memory were held (the containment gate's own measurement
correction found the footprint at 1.4 GB against an RSS near 4 GB of mapped
regions). The fact extractor took the shape verbatim on 2026-09-15; the Rust
port copied it for parity, not because Candle needed it.

On the stashed wing estates the fact lane reached 2,004 of 19,195 sources
on Rust and 501 on Swift before the builds ended, at about 240 and 120
sources an hour, with worker deadline timeouts on 2 and 6 sources. Whether
the child costs throughput, and whether Core AI still holds memory inline
on today's runtime, are unmeasured. iOS cannot spawn a child at all, so an
in-process host has to exist and be trusted there regardless.

## Decision

The host is selected when the binary is built, never at run time:

- Swift: `-DMOOTX01_FACT_EXTRACTOR_INLINE` builds
  `CoreAINuExtractInlineFactExtractor`, the same engine hosted in the
  resident and loaded on the first request; without the define the macOS
  build keeps `CoreAINuExtractFactExtractor`, the worker client.
- Rust: the product feature `fact-extractor-inline` (surfacing the provider
  crate's `inline`) builds `NuExtractInline` over `CandleNuExtract`; without
  it the resident keeps `NuExtractWorkerClient`.
- The provider id in every extracted fact names the host
  (`apple-coreai-nuextract-inline`, `nuextract-candle-inline`), so an
  artifact records which host produced its facts.
- The worker remains the default on both ports until the measurement below
  is in.

Two binaries from one tree, one per host, are the instrument: the same 200
drawers through each on each port, with physical footprint sampled across
the run, timeout and recovery behaviour recorded, and throughput per source.
The lane is not picked before that number exists.

## Consequences

- No runtime setting and nothing for an operator to document; a build that
  flips the default does so at one visible line per port.
- No A/B inside one running resident; changing host means rebuilding.
- Inline execution gives up the ability to kill a stuck inference and
  reclaim the whole model allocation; the measurement must show what
  happens on a timeout before inline can be the default anywhere but iOS.

## Changelog

- 2026-09-20 v0.1.0: proposed; both hosts landed behind the define and the
  feature, worker default unchanged.
- 2026-10-20 v0.2.0: superseded by mootai-wire-in, which runs every model in
  the process's mootai child; status, front matter and the Status section say
  so. The decision text is unchanged.
