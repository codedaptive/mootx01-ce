---
title: Recall Distiller Structural Gate
version: 1.0.0
status: active
date: 2026-09-28
description: Atom-count gate governing whole-document pass-through in the deterministic recall distiller, including threshold, fallback behavior, and retention policy.
relates_to:
  - docs/reference/CONTEXTDISTILLLIB_SPEC.md
  - docs/engineering/NativeLLMLingua.md
---

# Recall Distiller Structural Gate

The deterministic recall distiller atomizes source text and applies a
selection algorithm. Above a fixed atom-count threshold, selection is
skipped and the exact original document is returned.

## Gate behavior

The distiller atomizes the source once using the established recipe.
Atom counts are computed by each port's existing atomizer.

- At or below 1,500 atoms: the original selection algorithm runs.
  Retention policy, rankings, dependency closure, short-source
  protection, attribution, and source-order rendering all apply without
  change.
- Above 1,500 atoms: selection is skipped. The distiller returns the
  exact original text including whitespace, with metadata indicating
  `compression_skipped`, `unsafe_to_distill`, atom `count`, and the
  `limit` value.

The 1,500-atom threshold leaves more than twice the measured maximum
for real production documents. It is not a byte-length proxy.

## Retained behavior

The 35%/55% retention policy, rankings, dependency closure,
short-source protection, attribution, and source-order rendering are
unchanged for documents at or below the threshold. No model, schema,
migration, or daemon deployment changes accompany this gate.

The offline and default invocation remain the frozen ungated recipe.
Callers that receive the `compression_skipped` result can detect the
outcome through the metadata and decide whether to apply additional
handling.

## Changelog

### 1.0.0 (2026-09-28)

First public version.
