---
title: LLMLingua-2 Compression Evaluation and Implementation Direction
version: 1.0.0
status: active
date: 2026-09-28
description: Evaluation basis for selecting LLMLingua-2 as the optional model-backed recall compression alternative, covering methodology, model selection rationale, known tradeoffs, and implementation direction.
relates_to:
  - docs/engineering/NativeLLMLingua.md
  - docs/engineering/EmbeddedLLMsInventory.md
---

# LLMLingua-2 Compression Evaluation and Implementation Direction

This note records the evaluation that supports choosing LLMLingua-2
as the optional model-backed alternative to the deterministic recall
distiller. It covers the comparison scope, the models evaluated, the
known tradeoff, and the resulting implementation direction.

## Evaluated candidates

Four candidates were compared against 500 source memories drawn from
four benchmark collections: LongMemEval, LoCoMo, ConvoMem, and
MemBench.

| Candidate | Checkpoint | Recommendation |
| --- | --- | --- |
| MOOT RecallDistill | Deterministic; no model weights | Retained as base and fallback |
| LLMLingua | Microsoft Phi-2 | Not integrated — slower and lower scoring |
| LongLLMLingua | Microsoft Phi-2 | Not integrated — slower and lower scoring |
| LLMLingua-2 | Official XLM-R-large checkpoint | Recommended as optional learned alternative |

LLMLingua and LongLLMLingua were each substantially slower than
LLMLingua-2 per compression call — approximately 118 and 181 times
slower respectively in the measured run. Both scored lower than the
deterministic RecallDistill baseline on whole-meaning preservation.
Neither justifies integration for this role.

## Evaluation methodology

Each memory was read in its original and its deterministic-distilled
form through the MOOT API. Each Microsoft pipeline received the
complete original with a token budget equal to the MOOT output length
in that pipeline's tokenizer. Grading used a blind whole-meaning
rubric: one grader per source, grading preservation of the full
original meaning including attribution, relationships, qualifications,
negation, dates, numbers, and omissions. Graders received the
anonymized candidate set; method mappings remained outside grader
inputs.

## LLMLingua-2 advantage and failure mode

LLMLingua-2 produced a larger share of wins over the deterministic
baseline than the reverse. The advantage was positive across all four
benchmark families.

The observed tradeoff is coverage versus local wording damage.
RecallDistill loses whole passages while preserving retained wording
exactly. LLMLingua-2 tends to retain broader coverage but can remove
a critical negation, qualification, or mathematical operand. Reviewed
failure examples include lost negations in time constraints and
transit-access limitations, a reversed environmental claim, and
damaged uncertainty markers in biographical conversation.

An error fallback cannot detect silent semantic damage such as a
missing negation. This result does not establish that every
LLMLingua-2 output is safer than the deterministic output.

## Implementation direction

The evaluation supports implementing the official LLMLingua-2 pipeline
as the optional model-backed RecallDistill alternative, with the
following constraints:

- The deterministic path remains the base and the error fallback.
- Native integration must reproduce the tested upstream
  token-selection behavior. Any added protection or repair recipe
  is a changed technique and must be separately evaluated.
- Original-source access must be preserved.
- No native implementation or Swift parity is established by this
  evaluation alone.

The deployment configuration, runtime model selection, and memory
requirements are described in
[NativeLLMLingua.md](NativeLLMLingua.md).

## Changelog

### 1.0.0 (2026-09-28)

First public version.
