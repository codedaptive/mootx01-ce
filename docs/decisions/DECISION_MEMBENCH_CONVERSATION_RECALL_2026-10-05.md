---
title: "MemBench as a chat archive: conversation recall"
version: v0.3.1
status: draft
date: 2026-10-14
description: A benchmark of our own, built on MemBench's data, that measures whether the SDK can serve as the conversation archive behind a chat system, through a purpose-built conversation-recall lens.
---

# MemBench as a chat archive: conversation recall

## Why

MemBench (Renmin University and Huawei Noah's Ark Lab, arXiv 2506.21605) tests the
memory layer behind a chat agent: statements arrive turn by turn, the memory is
emptied between items, and at the end the agent answers a multiple-choice
question from what its memory recalls. Its four measures are accuracy, recall,
capacity and efficiency (paper, section 3.4).

That is not what moot is built for unless it is made to work that way. This
benchmark makes it work that way on purpose: it asks whether the SDK can be the
archive behind a chat system, keeping every conversation in order and handing an
AI back the right one when asked. mootx01 is the engine the SDK is tested
through.

It is one of our own benchmarks, beside Supersession and Journey, built on
MemBench's data. Its storage format is MemBench's one estate shape: Bob ruled on
2026-10-06 that the conversation archive is MemBench's form 2 (one wing per
person, one room per conversation, the `respondsTo` chain), specified in
`MEMBENCH_DATA_MODEL.md`, kept with the benchmark program outside this repository.

## Storage format

- Each conversation (one MemBench item) is filed in its own room.
- Every turn is one drawer, filed in the order it arrived and chained to the next
  by a tunnel. The head of the chain is the oldest turn.
- Facts are extracted from the turns later (the fact extraction that ships with
  1.1.6) and attach to the turns they came from.
- The import builds the rooms, drawers and tunnels. Nothing is fitted to the
  questions.

## The conversation-recall lens

A purpose-built lens. It finds the evidence that matches the query, locates the
conversation the evidence belongs to, walks the tunnel chain from the head in
arrival order, and returns one of:

1. the whole conversation, with a footer of the facts attached to its turns;
2. the facts only;
3. the chat only;
4. the conversation's distilled content.

It is a product capability with its own switch, not harness code.

## Measures

None of these needs a judge. Recall is computed with the RECALL@k formula; the
answers are multiple-choice letter matches.

| Measure | What is scored |
|---|---|
| Head recall@k | whether the correct conversation's head is returned within the top k |
| Member recall@k | separately, whether a member of the correct conversation other than the head ranks within the top k, including at position 1 |
| Fused answer | an AI answers the multiple-choice question from the fused return payload |
| Chosen conversation, 1 to 3 turns | the AI picks which conversation it wants, receives it as a fused recall, and answers within 1, 2 or 3 turns |
| Facts only | an AI answers from only the facts we extracted |
| Distilled only | an AI answers from only our distilled content |

## Where this leads

If the SDK recalls conversations well in this shape, a later release can take a
conversation transcript apart and store it the same way: a storage parser for
meeting transcripts, such as the VTT files Microsoft Teams produces, planned for
1.2. MemBench is how we prepare the product for that: it proves the storage
format and the lens, and shows the lens can hand an AI a short, low-token excerpt
of a long conversation.

## Who answers the questions

Jev can answer the multiple-choice questions from the reconstructed thread. The
Jev payload pass already asks a single choice question, so this is the same kind
of call. It needs no judge: Jev's choice is matched against the correct letter.

## Open questions

- Which existing tools the lens builds on. The SDK already exposes lenses and
  walks with related names (successors, precedence, recall walk, recall
  connected); what each returns has not been checked.
- Who builds the lens and the import, and in what order.
- The facts-only measure waits for the 1.1.6 fact extraction.
- Where distilled content comes from for a conversation, and when it is made.
- Whether Jev, or another reader as well, answers the multiple-choice questions,
  and how a reader's turns are counted in the chosen-conversation measure.

## Changelog

### v0.3.1 -- 2026-10-14

The MemBench data model left this repository with the benchmark program; it is named without a path. No change to the decision.

### v0.3 -- 2026-10-07

The conversation archive is MemBench's form 2 (Bob, 2026-10-06), not a separate shape beside it.

### v0.2 -- 2026-10-05

Where this leads (a 1.2 transcript parser, such as Teams VTT files) and Jev as the multiple-choice reader.

### v0.1 -- 2026-10-05

Drafted from the discussion with Bob on 2026-10-05.
