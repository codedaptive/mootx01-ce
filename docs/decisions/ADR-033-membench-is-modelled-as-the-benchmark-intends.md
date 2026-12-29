---
title: "ADR-033: MemBench is modelled as the benchmark intends"
version: 0.2.2
status: superseded
date: 2026-11-13
superseded_by: "MEMBENCH_DATA_MODEL.md, kept with the benchmark program outside this repository"
description: "MemBench above unit scale is one memory: one wing, rooms by what a card is about, persona speaker labels on the chats, and the ThirdAgent statements stored as dated facts with their relations as tunnels. The per-item and per-user estates are retired, the complete estate is rebuilt, and the unit estates stay as the developer smoke set."
---

# ADR-033: MemBench is modelled as the benchmark intends

## Status

Superseded, 2026-10-07, by the MemBench analysis and data model
(`MEMBENCH_ANALYSIS.md` and `MEMBENCH_DATA_MODEL.md`, kept with the
benchmark program outside this repository), from Bob's rulings of 2026-10-06: every turn is
stored in arrival order in its conversation's room, chained by `respondsTo`
tunnels, one wing per person (form 2); form 3 files the turns in topical rooms
with the same chain; provided facts form one flavour and extracted facts the
other. The one-wing, six-room shape below is not built.

Accepted, 2026-09-25. Harness and artifact work only; no product surface
changes. Benchmark runs on the corrected artifacts follow once the artifacts
are verified.

## Context

We met on 2026-09-25 to review MemBench's effect on the 1.1 figures. The
wing-scoped MemBench rows sat at roughly half the unit-estate rows, and the
question was whether that was the product or the estate shape.

Walking the data settled it. MemBench ships two halves of one memory:

- **FirstAgent** items are live chats between a persona and their
  assistant, three or four dated turns per topic.
- **ThirdAgent** items are bare dated statements about a persona's people
  and events, each shipped with a relation / attribute / value triple. That
  is the output of a distillation pass, shaped by the dataset's authors so
  every system stores the same facts.

The dataset reuses 500 persona names (its `tid`) across the 20,137 items,
and the persona is on every item. The benchmark asks how a store holds both
halves and finds the right card later. It does not ask whether eight cards
answer their own question.

Our estates modelled it otherwise, following how the benchmark has commonly
been interpreted rather than what it ships:

- **Unit estates**: one estate per item, about eight cards and one
  question. They show that a card is findable when it is alone.
- **Per-item wing estate**: the unit form in one file (seed only, never
  built).
- **Per-user wing estate**: one wing per persona name, which stitched
  about 42 unrelated items into one shallow wing of near-identical cards.
  Every chat turn was labelled `user:` / `assistant:`, so nothing in the
  content tied a card to its person. The ThirdAgent statements were flat
  prose; the triples were minted as facts but no tunnel carried a relation.
- **Complete estate**: every benchmark in one estate, with MemBench in the
  per-item projection above.

The halving was within-persona crosstalk inside a wing that no real memory
would produce, measured on a shape the benchmark does not call for.

## Decision

MemBench above unit scale is encoded as one memory, the way the dataset is
built, and the harness models what a careful owner would do with the data it
was handed:

| Level | Rule |
|---|---|
| Wing | one wing, `MemBench`, all 20,137 items, both families |
| Rooms | six, by what the card is about: `family`, `work`, `events`, `belongings`, `places`, `notes`; each from the source's own relation and section tags |
| Chests | not seeded; the system bins by content fingerprint (ADR-026). The persona label on every line makes each persona's cards sort together, so chests form per persona without configuration |
| Drawer, FirstAgent | one thread; turns labelled `<Persona>:` and `<Persona>'s Assistant:`, the persona being the dataset's `tid` name; timestamp and place kept; subject `<Persona>'s brother` and the like |
| Drawer, ThirdAgent | one drawer per (item, relation); the dated statements as content; the shipped triples stored as facts on it; a tunnel from the persona's own drawer to each person or event drawer, labelled with the relation |

Both families run against the whole wing. The wing-scoped search and the
unscoped search are the same search on this estate, so the wing-scoped and
hard-mode tables carry the same MemBench figure; the complete estate adds
the other benchmarks as distractors.

The persona name and the triples are in the source. Encoding them is the
minimum a real capture does; it is not fitting the store to the test.

### What is retired

- The per-user estate on both ports is withdrawn from every table and its
  results deleted. The built files are stashed on the artifact volume with
  a note that they are the wrong shape, kept only as a test article for
  the container-centroid work (ADR-032).
- The per-item wing estate is not built.
- The complete estate on both ports is deleted with every figure measured
  on it, because its distractor set carried MemBench in the wrong shape.
  It is rebuilt from the corrected seeds.

### What stays

- The unit estates and their rows stay exactly as filed. They are the
  developer smoke set for feature labs and the comparison point for
  per-item figures published elsewhere. They remain generatable from the
  Makefile. They are not the benchmark, and validation sampling runs against
  the complete estate, never the unit estates.
- The product's feature surface. The benchmark is measured on the product
  as it is; no search option is added for it.

## Consequences

- Seeder: one projection for MemBench above unit scale; the per-user output
  and the per-item persona are removed; questions carry wing and room.
- Makefile: the per-user forms and targets are removed (done).
  Target names for the MemBench wing estate and the complete estate are
  unchanged.
- Artifacts: the MemBench wing estate and the complete estate are rebuilt
  on both ports; their smoke stamps are cleared so the gates re-probe.
- Record: the per-user rows and the complete-estate rows
  are withdrawn. New rows are filed only from the corrected
  artifacts.
- Documents naming the retired forms are corrected: the artifact builder
  spec, the run book, the public results spec, the estates page and the
  method page.

## Order of work

1. Seeder and its test, one commit.
2. Smoke stamps for the MemBench wing estate cleared.
3. Documents, one commit.
4. Seeds regenerated and checked (one wing, six rooms, no generic labels,
   fact and tunnel counts).
5. MemBench wing estate built and verified, both ports.
6. Complete estate built and verified, both ports.
7. Benchmark runs, separately authorised.
