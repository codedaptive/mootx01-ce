# MOOTx01 Benchmark Suite

While preparing the local AI models for version 1.2, we paused benchmarking and redirected that computing power to model training. Comprehensive benchmarking takes weeks of compute time, not days. Now that 1.2 is shipping, we’ll resume benchmarking on 1.2.

This is how we test MOOTx01 1.x, and everything you need to check our numbers yourself. It holds the Swift and Rust benchmark programs, the public test protocols, the scripts that download each dataset, the tool that builds the test estates, and the result pages. Everything runs through the Makefile in this directory. Once we publish the numbers, anyone with a clone of the repository can reproduce them.

## Why we built it this way

A memory system is easy to describe and hard to prove. Our rule is that every claim we make about MOOTx01 has a test behind it that someone else can run. That takes two kinds of tests.

The first kind is the public benchmarks other researchers built: LoCoMo, LongMemEval, ConvoMem, and MemBench. They let you compare MOOTx01 with anything else measured the same way. We run them by their published rules and say so wherever we had to adapt something.

The second kind is tests we wrote ourselves, for questions the public benchmarks do not ask. For example, the public benchmarks give every question a fresh database, so they never see what happens when a fact has changed three times. Our supersession test does. Each of our tests explains the gap it fills.

We report what failed as carefully as what passed. The misses are where the next improvements come from.

## What a result measures: two paths through a toolbox

MOOTx01 is a memory system built as a set of tools, not one search box. An AI reaches it through those tools, and which tool it picks, and what it hands that tool, decides what it gets back. So every result here says which of two paths it measures.

**The uninformed path.** An AI that knows nothing about MOOTx01 beyond the general search, and does no work of its own first. It passes each benchmark's question or message verbatim, as the benchmark writes it, to the plain door for that situation. This is the floor: what any caller gets from MOOTx01 with no skill at all.

**The product path.** The tool an AI would learn to pick for that situation, given what the situation tells it: who is asking, when, and what kind of question it is. This is what a caller that has learned the toolbox gets. Each benchmark's documents name the tool and the arguments it uses on this path, and both paths are reported side by side, never merged.

Most situations are served well by a few high-use tools. Our optimizations go after the corner cases where a general tool falls short, and add a specialized tool for that problem rather than bending the general ones toward it. The result is a toolbox: a few tools used constantly, beside specialized tools that are used rarely but are the right tool when their problem comes up.

What neither path measures is an AI that rewrites the question, splits it, or reasons over several calls before answering. Those gains belong to the AI, not to MOOTx01, and are kept out of these figures.

## How data is filed is part of the toolbox

The AI also learns how to file each kind of data. MOOTx01 does not impose one shape: wings, rooms, drawers and the tunnels between them can model the same material in different ways, and the right way depends on the questions it has to serve. Sometimes the AI works out a shape on its own. Sometimes the user and the AI work it out together, describing the problem and agreeing how things should be stored.

The benchmark estates show this directly. The same benchmark data is filed in more than one form: form 2 keeps each person's or each conversation's material together, and form 3 files everyone's material by topic and links each memory to its owner and to the memory before it. Each form serves different questions, and each benchmark's data model says which tools suit it. A result is always reported with the form it was measured on.

## Where to start

- **To see the results:** [`results/RESULTS.md`](results/RESULTS.md) lists every accepted result page, with a plain-English summary of each.
- **To run the suite:** start with [`docs/BENCHMARK_RUN_BOOK.md`](docs/BENCHMARK_RUN_BOOK.md), the step-by-step operator procedure.
- **To find a document:** [`DOC_INDEX.md`](DOC_INDEX.md) lists all of them.
- **If you are an AI agent:** start with [`AGENTS.md`](AGENTS.md).

## Where the work goes

Nothing is written into the repository. Builds, downloaded datasets, seed files, estates, caches, reports, and receipts all go into a work folder. By default it sits beside the repository at `<repository-parent>/benchmark-work/<repository-name>`. It is never hidden and never a system cache, so you can always see how much disk it uses, and the operating system will not clean it out from under you. To put it somewhere else, set `BENCH_WORK_ROOT` to an absolute path outside the repository. The Makefile refuses a path inside the repository.

`make setup` creates the work folder and `make teardown` removes it. Nothing in it is made by hand, so running `make teardown setup` and getting the same results is the proof that the suite reproduces.

Where finished test estates are stored is set in one configuration file beside the work folder, `benchmark-config/storage.json`, written by `make config`. It names two folders: the main one (`internal_primary`), on internal storage, where every estate is built, settled, migrated and served, and one external store (`external_storage_1`) that holds finished estates, which are moved to and back from it. The run book defines the whole artifact life cycle. This file survives teardown.

Run every command through `make`. Do not call SwiftPM, Cargo, the fetch scripts, or the benchmark programs directly. The Makefile supplies the paths and settings that make one run comparable with another.

## Reproduce the suite

```bash
make setup           # fetch the datasets, build both product binaries and both benchmark programs, write the seeds
make config          # write the storage configuration; edit it to name your external store
make status          # the artifact board: everything reports MISSING and nothing errors
make smoke-bench-all # one short pass through every benchmark
```

Build the reusable test estates before measuring:

```bash
make artifacts PORT=swift
make artifacts PORT=rust
```

Then run the measurement targets the run book names. A run writes its results to `$BENCH_WORK_ROOT/results`. The accepted figures for the release, with the evidence behind each, are the pages under [`results/`](results/).

`make release-qualification PORT=…` is the final check before a version ships. It verifies the setup, runs the short smoke passes, builds and settles one real estate, and calls every tool in the memory interface once against it, checking each result.

## What is measured

**Public benchmarks:**

- LoCoMo: finding and answering questions about very long conversations.
- LongMemEval-s: finding and answering questions about long chat histories, graded by a judge.
- ConvoMem: finding the right conversation among 30, 150 or 300, and answering with a judge grading.
- MemBench: finding the right memory, following the published protocol.

**Our own tests:**

- supersession, journey, gauntlet, storage matrix, payload economics, synthesis, artifact recall, and latency and throughput.

**Across the two builds:** whether the Swift and Rust ports give the same answers, and whether they drift apart over time.

[`docs/BENCHMARKS_USED.md`](docs/BENCHMARKS_USED.md) lists every benchmark, who created it, and where it comes from. The run book is the final word on the protocol, what must be covered, the smoke checks, the order of measurement, the receipts, and what to do when something fails.

`apps/moot-math-speedtest/` measures the raw speed of the math underneath on its own. It is not a memory benchmark, and its figures are never mixed with the retrieval or answer-quality results here.

## Requirements

- Swift measurements: macOS on Apple silicon.
- Rust conformance: Linux, Windows, or macOS on a supported architecture.
- Retrieval-only tests: no AI model service and no API key.
- Judged tests: the judge configuration chosen and recorded for the run.
- Public datasets: network access for the pinned download step.

Each dataset's license stays with its publisher. Read the benchmark identity and method documents before you redistribute any source data or reports.
