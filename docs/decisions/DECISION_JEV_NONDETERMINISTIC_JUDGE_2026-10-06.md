---
title: "Decision: the Jev judge is a recorded exception to deterministic extraction"
version: 1.0.1
status: decided
date: 2026-10-13
description: "The optional cloud fact judge can make one execution identity give different facts; bit 16 records it, and derivation sync keeps its existing rule."
---

# Decision: the Jev judge is a recorded exception to deterministic extraction

## Context

Every computation in the substrate is deterministic: the same inputs and the
same recipe give the same output, and a replay of the same recipe stays a
replay (LOCUSKIT_SPEC § Identity refresh). The optional cloud fact judge
(FACTEXTRACTIONKIT_SPEC § Jev judge) breaks that for
the facts it touches:

- Jev's answer is the service's, not the device's, and can change between
  calls.
- Any failure (offline, timeout, rate limit, a pause, a refused key) sends a
  candidate to the local judge, so the same source under the same recipe can
  get a Jev verdict on one run and a local one on the next.
- Jev is not in the extractor's execution identity, by design: turning it on or
  off must not re-extract an estate (Bob R2, 2026-10-06).

So one execution identity and one work key can produce different stored facts
depending on network state and on the service.

## Decision

1. **The exception is named and bounded.** Only the judge stage, and only for
   a candidate from a source the gate lets leave the device (public, normal or
   elevated in both sensitivity fields, not vault-class: not captured by vault
   import, ruling J2 A), may vary. The selector, the extractor, the parser, the
   cuts and the local judge stay deterministic.
2. **Bit 16 is the record.** KGFact operational bit 16 (`isJudgedByJev`)
   records, per stored fact, that Jev decided it; its confidence is Jev's
   p(true). A reader can tell a varying verdict from a deterministic one.
3. **Derivation sync keeps its existing rule.** Two artifacts for one work key
   that differ (one device judged with Jev, another without) are resolved by
   the existing derivation acceptance rule: the quality rank, then the result
   ID order (GENIUSLOCUSKIT_SPEC § Derivations). No new rule is added; the
   accepted artifact carries its own bit 16.
4. **Turning Jev on does not re-extract.** Facts stored before stay as they
   are until their source is extracted again for another reason.

## Consequences

- A replay of a recipe on a Jev-enabled estate is not guaranteed to give the
  same facts. Tests and conformance vectors never call the service; they use a
  stub transport.
- Two peers with different Jev states can each accept a different artifact
  for the same work key; the acceptance rule picks one, deterministically.

## Rulings

Rulings of 2026-10-06:

- **J5 A:** points 3 and 4 are confirmed as written: derivation sync keeps its
  existing acceptance rule for differing Jev and local artifacts, and turning
  Jev on does not re-extract.
- **J9 A:** Jev stays out of the extractor's execution identity, so enabling it
  never re-extracts an estate.

## Changelog

### 1.0.1 -- 2026-10-13

Changelog wording: process references removed. No contract change.

### 1.0.0 -- 2026-10-06
Decided: J5 A confirms points 3 and 4, J9 A keeps Jev out of the execution identity.
Point 1 names the gate's vault-class leg as ruled (J2 A: captured by vault import).

### 0.1.0 -- 2026-10-06
Proposed.
