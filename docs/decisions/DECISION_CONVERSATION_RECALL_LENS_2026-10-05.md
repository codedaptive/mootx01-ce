---
title: "Conversation recall: a lens that returns whole conversations"
version: v0.3.1
status: draft
date: 2026-10-14
description: Specification of a conversation-recall capability for the SDK, surfaced through ARIA, that finds the conversation a query belongs to and returns it whole, its facts, or a distillate.
---

# Conversation recall

## What it is for

A chat system that keeps its conversations in moot needs to get a whole
conversation back, not scattered turns. Given a question, it should find the
conversation the answer lives in, then hand an AI that conversation in the
order it happened, or just its facts, or a short distillate. This capability
does that.

It is a product feature of the SDK with its own switch, exposed through ARIA. The
first benchmark that measures it is the conversation-recall benchmark built on
MemBench's data
([`DECISION_MEMBENCH_CONVERSATION_RECALL_2026-10-05.md`](DECISION_MEMBENCH_CONVERSATION_RECALL_2026-10-05.md));
the storage it expects is specified in the MemBench data model
(`MEMBENCH_DATA_MODEL.md`, kept with the benchmark program outside this repository). A
1.2 transcript parser (meeting transcripts such as Teams VTT files) would produce
the same storage.

## What it expects in the estate

- A conversation is a chain of turns joined by `respondsTo` tunnels, each turn
  pointing at the turn before it.
- The head is the oldest turn: the one with no outgoing `respondsTo` tunnel.
- Facts, where present, are anchored to the turns they came from.

## Why the existing tools do not cover it

From `docs/reference/ARIA_MCP_INTERFACE.md`:

- `moot_recall_connected` walks tunnels and associations out from its anchors,
  but ranks what it reaches by how often the walk lands on it, not by order, and
  returns candidate rows, not an ordered thread.
- `moot_memory_recall_transcript` selects transcript memories and reranks them;
  it returns matches, not a conversation.
- `moot_lens_successors` and `moot_lens_precedence` are statistical and
  audit-derived readings.

None returns a conversation from its head in arrival order.

## Behavior (lab)

**Lab.** This section is a starting design, not a settled one. Experiments are
called for to solve tunnel context search: how anchors are found, how a
conversation is resolved and ranked, and how its members are re-ranked against
the question. The steps below are what the first experiments test.

1. **Find anchors.** An ordinary scored search for the query, under the caller's
   filter and wing, returns anchor turns.
2. **Resolve each anchor's conversation.** Follow `respondsTo` tunnels from the
   anchor back to the head. Turns that reach the same head belong to one
   conversation.
3. **Rank conversations** by their best anchor's rank. Keep the top `limit`.
4. **Build each returned conversation** by walking from the head forward in
   arrival order, and collect the facts anchored to its turns.
5. **Re-rank the conversation's members.** Each turn is short enough to be in
   effect one span, so every turn in the chain is a candidate: re-rank them
   against the question (the cross-encoder, or another method) to mark the turns
   that hold the answer. The member ranks come from this step.
6. **Render** in the requested mode. A short excerpt mode returns the top
   re-ranked turns with their neighbours instead of the whole conversation.

A direct fetch by conversation (a head id) skips steps 1 to 3.

The result is deterministic for a given estate and input, and the Swift and
Rust ports return the same thing.

## Input

| Field | Meaning |
|---|---|
| `query` | the question; required unless `head_id` is given |
| `head_id` | fetch one conversation directly by its head |
| `limit` | how many conversations to return |
| `filter`, `wing` | the same scoping every recall takes |
| `mode` | `thread_with_facts` (the conversation, then a footer of its facts), `facts`, `thread`, `excerpt` (the top re-ranked turns with their neighbours), or `distilled` |
| `max_tokens` | optional cap on each conversation's rendered size |

## Output

Ranked conversations. Each carries:

- `head_id` and its rank;
- the conversation's turns re-ranked against the question, with their ranks (so
  a caller can tell whether the head itself or another member matched);
- the rendered conversation in the requested mode;
- the turn and fact counts and the token size of what was rendered.

## Measures it supports

From the benchmark: head recall@k comes from the conversations' ranks; member
recall@k from the anchors' ranks; the multiple-choice measures take the
rendered conversation, facts or distillate as the reader's only input.

## Open questions

- The tool's name and family (a recall verb such as `moot_recall_conversation`,
  or a lens).
- How long chains are bounded: MemBench's longest conversation has 194 turns.
- Where `distilled` content comes from for a conversation, and when it is made.
- Whether conversations in other storage shapes (no `respondsTo` chain) are
  reachable, or the capability requires the chain.
- Who builds it (product work, both ports), and the SPEC and INTERFACE updates
  that come with a new interface.

## Changelog

### v0.3.1 -- 2026-10-14

The MemBench data model left this repository with the benchmark program; it is named without a path. No change to the decision.

### v0.3 -- 2026-10-05

Behavior marked lab: experiments are called for to solve tunnel context search.

### v0.2 -- 2026-10-05

Step 5: re-rank the conversation's tunnel members against the question; excerpt mode.

### v0.1 -- 2026-10-05

Drafted from the discussion with Bob on 2026-10-05.
