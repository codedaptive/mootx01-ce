---
status: decided
question: When a source drawer's sensitivity or trust changes after its facts were extracted, should the change reach the facts derived from it, and by which path?
authors: MOOTx01 maintainers
date: 2026-10-26
version: v0.19.2
relates_to:
  - docs/reference/LOCUSKIT_SPEC.md (§ FACT_SOURCE_REGRADE)
  - docs/decisions/DECISION_SENSITIVITY_ON_CREATE_2026-09-11.md
  - docs/decisions/DECISION_STALE_TUNNEL_SENSITIVITY_2026-08-03.md
supersedes: none
---

# A source re-grade and the facts derived from it

## Context

Since LOCUSKIT_SPEC 3.35.0 (2026-10-05), re-extraction refreshes an identical fact in place. A refresh writes operational bits 0-12,
extractor and schema metadata, evidence offsets, the search projection, the template mask, the canonical value and
the marker and binding. It never writes access bits, the state field, provenance or `filedAt`.

Before LOCUSKIT_SPEC 3.35.0 (2026-10-05), a recipe switch retired the old fact and filed a new row, which took the source's sensitivity and
trust as they stood then. Since 3.35.0, a fact keeps the access bits it was filed with. A sensitivity or trust change
on the source after the first extraction therefore never reaches its refreshed facts.

The ruling of 2026-10-05 (A): keep that behaviour in 3.35.0, and file the cascade as
its own record so it is not lost. An earlier identity change stopped at the same question.

## Options

- **A. A re-grade cascade.** A source sensitivity or trust change is its own audited event that re-derives the access
  bits of every fact whose evidence is that source, in both ports, and syncs as a new audited version (the
  CONVERGENCEKIT_SPEC I-14 refresh rule). Refresh stays out of access bits.
- **B. A refresh writes access bits.** Each refresh copies the source's current access bits. The change reaches a fact
  only when it is next re-extracted, and "a refresh never writes access bits" no longer holds.
- **C. No cascade.** A fact keeps the access bits it was filed with. Document that, and how an operator re-files.

## Recommendation

A. The policy change is the event, so it should be the thing that moves the facts, whether or not a re-extraction
ever happens. It keeps the 3.35.0 refresh rule intact. It needs its own change, with a security review, because
it writes access bits.

## Ruling

Ruled A on 2026-10-06. Built in LOCUSKIT_SPEC 3.47.0, both ports; see
LOCUSKIT_SPEC § FACT_SOURCE_REGRADE and CONVERGENCEKIT_SPEC I-14.

- **Trigger.** A sensitivity or trust change on the source, as first built. Widened by the later rulings below.
- **Scope.** The source's active, pending and contested facts, as first built. Withdrawn and other retired rows, and
  other sources' facts, are untouched. Accepted facts were untouched as first built; R2 B below changes that.
- **Write.** The fact's access fields (adjective bits 6-23) are copied from the source. Review state, the state
  field and provenance are never written.
- **Audit.** One `regradeFromSource` event per fact written.
- **No-op.** A correction to the value an active drawer already holds writes nothing.
- **Receiver.** It re-derives its own copies from the synced drawer at LocusKit's inbound seam. A fact's first
  arrival, and a drawer landing after its facts, take the stricter of each side, ranks decoded. The derivation
  receiver accepts the held source's access fields or a row at least as strict as the artifact.

### Later rulings

Built in LOCUSKIT_SPEC 3.53.0, both ports.

- **R1 A.** A change to any access field of the source (adjective bits 6-23, exportability included) re-grades its
  facts, locally and at the inbound seam. An identical exportability correction on an active drawer is a no-op.
- **R4 A.** A sensitivity raw between the four tiers cannot exist: the inbound seam refuses a drawer or fact that
  carries one, naming the field, never the value.
- **R3 A** stands as built (the held trust on arrival).
- **R2 B**, built in LOCUSKIT_SPEC 3.55.0, both ports. A source write that tightens access
  (sensitivity rank up, exportability leaves public, or trust raw up) contests each accepted fact it would tighten.
  - The transition is the cookbook §9.3 edge accepted to contested. It writes its own `contestFromSourceRegrade`
    event, and then the fact takes the stricter of its own access and the source's on each field (round 1), with
    the re-grade's event.
  - A relaxation never touches accepted facts.
  - The inbound seam does the same for a peer's tightening, for a drawer arriving after its facts, and for an
    accepted fact arriving under a stricter held source.
  - The derivation receiver accepts a contested copy of an accepted artifact fact.
  - A `mootx01 upgrade` step applies the rule once to SQLite estates; PostgreSQL is forward-only.
  - The stricter-of rule replaced a wholesale copy in review round 1 (security review), so a relaxation withheld from an
    accepted fact never arrives through a later tightening. Trust takes the higher raw, the order the recall filters
    read (round 2).
  - The inbound seam refuses a governed column (`id`, `sourceDrawerID`, `adjectiveBitmap`, `operationalBitmap`,
    `content`) sent under another letter case, which SQLite would store under the real column past every rule
    (round 2, security review).

### Later rulings R-A B, O4 A and O5 A

Built in LOCUSKIT_SPEC 3.57.0, both ports (§ FACT_SOURCE_REGRADE, Floor and Upgrade).

- **R-A B. A re-grade never lowers a fact below the access it was filed with.**
  - Each fact keeps a floor: the access it was filed with on this device. A re-grade sets each access field to the
    stricter of the source's and the floor's. A tightening still reaches every fact; a relaxation, an
    exportability-only one included and one sent by a peer included, lowers a fact only to its floor.
  - The floor lives in KGFact operational bits 17-35 (bit 17 recorded, bits 18-35 the three fields). Nothing that
    existed recorded all three filed fields per fact: provenance is the source drawer's (its capture-time
    sensitivity is the drawer's, and it has no exportability or trust), and arrival writes no audit event.
  - As first built, the floor covered every field, an unrecorded floor read as the fact's own access fields, and an
    arriving fact's floor was the access it was filed with on the receiver. That removed two specified behaviours (a
    source made public makes its locally filed facts public; a source's trust raised raises its facts'), so R-1 A and
    R-2 C below replace those three readings.
- **O4 A.** The `mootx01 upgrade` repair raises each active, pending and contested fact of a SQLite estate to the
  stricter of its own access, its floor and its source's, never to anything looser, with one event each; a second run
  writes nothing. PostgreSQL is forward-only. The floor of a fact filed before this change is its access when first
  written, which is its filed access in a 1.1.x field estate (no cascade existed there).
- **O5 A.** A demoted fact's floor is the access it held while accepted, recorded by the demotion (an accepted
  arrival filed contested takes the access it was sent with). A demoted fact written before this change and never
  re-graded since holds the stricter of its accepted access and its source's, which its floor reads as, so it too
  never ends looser than its accepted access.

### Later rulings R-1 A, R-2 C and R-4 A

Built in both ports (LOCUSKIT_SPEC 3.59.0 § FACT_SOURCE_REGRADE, Floor, Count and
Upgrade; CONVERGENCEKIT_SPEC 1.18.0 I-14). R-1 B (keep the all-field floor) was not taken: removing a specified feature
to clear a problem is forbidden.

- **R-1 A. The floor is per field.**
  - A field is floored only where this device filed the fact stricter than its source: arrivals, demotions, and the
    stricter fields of facts in 1.1.x estates. Every other field follows its source both ways, so a source made public
    makes its locally filed facts public and a source's trust raised raises theirs.
  - Same bits (KGFact operational 17-35): a field with no floor holds its laxest value (sensitivity normal,
    exportability public, trust raw 0), which the merge passes through. A floored secret floors exportability
    private, as I-22 requires.
  - An unrecorded floor reads as the fields the fact holds stricter than its source before the write. The first
    re-grade to read one holding a field records it, in a write of its own when the access is left equal; otherwise a
    tightening to the fact's own level followed by a relaxation would lose it.
  - A demoted fact's floor stays the access it held while accepted, on every field (O5 A).
- **R-2 C. A receiver's floor converges.** A derived row's first arrival takes, per field, the stricter of the
  sender's floor (read only through this rule, without its trust, refused when it is not a tier or is secret and
  public) and the fields it is filed stricter than its held source; with no held source, the sender's floor, or none until the drawer lands.
  A held row keeps its floor, and an upsert of it is raised to its floor and its held source's access. Receivers
  converge after a relaxation, trust included, in either arrival order. The one case left stricter, fail-safe, is a
  fact that arrives after a tightening while the receiver still holds its source as it was before. Tables sync on
  their own, so it is not rare.
- **R-4 A.** A re-grade counts the facts whose floor stopped a relaxation (`heldUp` / `held_up`) and logs the count
  with the demotion count.
- **Existing floors (R-3 A).** Floors recorded whole reached only dev and lab estates.
  - KGFact operational bit 36 marks every floor recorded per field, so the `mootx01 upgrade` repair re-derives a whole
    floor (bit 17 set, bit 36 clear) once, per field against the source as it stood at the fact's filing (R-5 A
    below), and never touches a per-field floor on a later upgrade.
  - It keeps a demoted fact's floor whole; a fact demoted by a build that recorded no floor takes its whole access.
  - It writes nothing on a second run. SQLite only; PostgreSQL is forward-only.
  - Two residues remain only where a floor falls back to the source today (R-5 A below), because the row cannot tell
    why a fact is stricter:
    - a fact held above a since-relaxed source stays held;
    - a field the source has since tightened to meet is cleared, so a later relaxation reaches it.
- **R-5 A: the floor of a fact filed before this build is read against its source at
  filing time.**
  - 1.1.x had no cascade, so sources moved after their facts were filed. Read against the source today, a fact filed
    at its source's access under a source the user relaxed afterwards would be floored at its filed access.
  - The upgrade repair reads the source drawer's audit trail: the access after the last event at or before the
    fact's `filedAt` (a same-millisecond event counts as before), or, when none is that early, the first event's access
    if it is a capture (architecture review C1 and K1; a first event with a before-bitmap is not read, since nothing checks where a
    trail starts), mapped as the access-field repair maps a row.
  - The trail must replay to the drawer's row (security review finding 1), which refuses a stray planted event. A consistent
    forged chain is not detected: the reading trusts the estate's audit log as its history (ruling R-5T C below).
    When the trail does not give the access at filing, the repair reads the source today, counts the fact (the
    `filed-access floors` transcript line) and notes it on the event reason (architecture review C2), so those floors stay findable
    though they carry bit 36.
- **R-5T (security review r2 BLOCK): may the upgrade trust the estate's audit log to clear a floor field?** Ruled C. A
  consistent forged pair of drawer events straddling a fact's filing clears its floor; no event carries proof of
  origin. Audit events reach an estate only from its own writers and from replication or hydration of the same
  estate (which also copies `kg_facts` rows as stored); no peer sync path delivers them.
  - Whoever can put audit events into an estate (its own writers, or replication or hydration of the same estate) can
    already write its `kg_facts` and `drawers` rows directly, so trusting the trail gives that party nothing new.
  - **Not reversible once run.** Floors the step writes carry bit 36 and are never re-derived, so a later B cannot be
    applied by re-deriving them. Under A alone the facts whose floor field the trail cleared would not be marked (the
    fallback note marks the opposite set); C marks those whose floor the today reading would have kept.
  - **Tripwire.** No sync manifest names an audit table today. Adding one (ConvergenceKit's INTERFACE_DOCTRINE uses
    `audit_events` as its worked example) would let a peer deliver audit events through the inbound path and reopens
    R-5T.
  - A: trust the log (as built); R-5 A takes effect wherever the trail replays.
  - B: never let the trail clear a field: the floor is every field the fact holds stricter than either reading, the
    filing-time one or today's (the laxer source per field). That withdraws R-5 A's relaxation case, the one the
    change exists for.
  - C: A, plus a note on the event reason whenever the trail reading clears a field the today reading would floor,
    so B stays applicable later by finding those events.
  - **Ruled C and built.** The step trusts the log
    as built. When the floor read at filing leaves unfloored a field that the floor read against the source today
    would have floored, the written fact's event reason ends with `; floor fields cleared by the source's audit trail
    at filing: ` and the cleared fields (`sensitivity`, `exportability`, `trust`, in that order, joined by `, `;
    Swift `trailClearedNotePrefix`, Rust `TRAIL_CLEARED_NOTE_PREFIX`), and the step prints a `trail-cleared floors`
    count of fields and facts beside the `filed-access floors` line. A floor that fell back carries no such note.
    **B can still be applied later from these notes:** a later repair finds every such fact, and the fields to
    floor, from the event reasons alone, without re-reading the trail. The values to floor them at are on the same event:
    the fact's before-adjective for an unrecorded floor, or the whole floor it replaced (the before-operational floor
    bits) for a recorded one. A later repair matches a note by actor `mootx01-upgrade`, verb `regradeFromSource` and
    the reason's suffix, never by a substring. The tripwire above still reopens R-5T.
  - **What C does not mark (security review, open R-5T2).** A forged pair under a source that has since tightened to at
    least the fact's access (filed secret under a normal source; a pair claiming the source was secret around the
    filing; a real tightening to secret after) clears a floor that neither reading keeps. No note is written, and B
    as defined (stricter than either reading) would not restore it either.
  - The repair never loosens (O4 A): a fact whose source was relaxed after filing gets no floor field and keeps its
    access until the source's next change, which it then follows both ways.
  - It applies to unrecorded floors and to floors recorded whole. An unrecorded floor that differs from the today
    reading is recorded by the step, so no live re-grade reads it against a later source.
  - Floors carrying bit 36 are not re-derived. Bit 36 also marks floors this build records live, including arrival
    floors that join a sender's floor (R-2 C), which a trail reading would clear. The 3.59 repair may have raised such
    a fact's access to its source, so a field it cleared cannot be restored from the row. These floors exist only on
    dev and lab estates.
  - The live re-grade reads an unrecorded floor against the source before its write, which is the source at filing
    for every fact this build files and for every SQLite fact the repair leaves unrecorded. PostgreSQL estates get no
    repair, under Bob's ruling of 2026-10-06 (forward fixes only; no historical repair unless a bug is reported), so
    their 1.1.x facts are read against the source before their first re-grade.
- **Open R-6 (architecture review K3, security review): arrival trust.** The arrival merge files the held source's trust (`arrived`), and
  a sender's floor is taken without its trust field. A fact can therefore be filed more trusted than the sender
  floored it, and so visible in default recall (`Trustworthy`); it never changes access. Whether arrival takes the
  lower trust of the two sides (and then a sender's floor trust) is this ruling.
  - A: keep the held trust, and drop the sender's floor trust for good.
  - B: take the less trusted side, and the sender's floor trust with it.

### Open rulings from the accepted-transition review (LOCUSKIT_SPEC 3.55.0)

- **O1. Devices can disagree on a fact's state for good.**
  - Demotion is one-way, and drawer sync is last-writer-wins on the whole row.
  - Example: device A tightens a source and then relaxes it before syncing. Device B sees only the final row, which
    is not a tightening.
  - Result: A holds the fact contested and B holds it accepted.
  - Bob rules whether that is acceptable for a fact under review.
- **O2. The lifecycle tables disagree.**
  - The enum lifecycle table that `AuditGate` reads says "accepted is terminal".
  - `RowStateAutomaton.verbTable` and cookbook §9.3 carry edges out of accepted.
  - Three direct writers (`setSubject`, the re-grade, the demotion) bypass the gate.
  - A ruling should reconcile the table and its comment.
- **O3. A contested fact cannot be re-accepted.** No fact state verb exists to do it. When one ships, the receiver
  rule that a contested copy agrees with an accepted artifact (GENIUSLOCUSKIT_SPEC "Received fact rows") must change,
  or it will accept results over facts a user disputed.
- **O4. Stale active, pending and contested facts in 1.1.x field estates.** Field builds had no cascade, so such facts
  can be laxer than their sources. Ruled A and built (above).
- **O5. The LOCUSKIT_SPEC 3.57.0 floor must cover facts that are already contested.**
  - Ruled A and built (above): the floor is the access it held while accepted.

## Status

Decided (A; R1 A, R4 A, R2 B, R-A B, O4 A, O5 A, R-1 A, R-2 C, R-4 A, R-5 A and R-5T C built; O1-O3, R-5T2 and R-6 open here).

## Changelog

- v0.19.2 (2026-10-26): Team-process words reworded for publication (K-722).
- v0.19.1 (2026-10-13): Changelog wording: process references removed. No contract change.
- v0.19 (2026-10-07): review round 1 (security review): what C does not mark (open R-5T2); notes match by actor, verb and
  suffix.
- v0.18 (2026-10-07): R-5T ruled C and built: the trail-cleared note and count; B stays applicable from the
  notes.
- v0.17 (2026-10-07): R-5T: option B corrected to the laxer reading per field; A is not reversible once run;
  option C; the argument for A; the sync-manifest tripwire.
- v0.16 (2026-10-07): review round 2: the first event after a filing is read only when it is a capture; open ruling
  R-5T (trusting the audit log to clear a floor) recorded.
- v0.15 (2026-10-07): review round 1 of the filing-time floor source (LOCUSKIT_SPEC 3.62.0): the trail replays to the row, the first event
  is read when none precedes the filing, a fallback is noted on the event; PostgreSQL cites the 2026-10-06 ruling.
- v0.14 (2026-10-07): ruling R-5 A recorded: the upgrade reads a floor
  against the source at the fact's filing, from the drawer's audit trail; the residues apply only to the fallback;
  bit-36 floors are not re-derived.
- v0.13 (2026-10-07): review round 2. Open ruling R-6 (arrival trust) recorded.
- v0.12 (2026-10-07): review round 1. Bit 36 makes the repair re-derive a whole floor once; a demoted fact with no
  floor takes its whole access; the sender's floor trust is not taken; held-row upserts stay at the held source; the
  divergent case is not rare; both repair residues; open ruling R-5.
- v0.11 (2026-10-07): later rulings R-1 A (per-field floor), R-2 C (receiver floor converges) and R-4 A (held-up
  count), as built; the R-A B bullets they replace are marked.
- v0.10 (2026-10-07): later rulings R-A B (the filed-access floor), O4 A (upgrade repair) and O5 A (a demoted
  fact's floor), as built.
- v0.9 (2026-10-07): R2 B review round 2: trust order, case-variant columns refused, stale access wording fixed.
- v0.8 (2026-10-06): R2 B review round 1: stricter-of demotion; open rulings O1-O5; date moved to the last edit.
- v0.7 (2026-10-06): later ruling R2 B (accepted facts contested by a tightening), as built.
- v0.6 (2026-10-06): later rulings R1 A (any access field triggers) and R4 A (intermediate sensitivity refused
  inbound), as built.
- v0.5 (2026-10-06): review round 3: decoded ranks; drawer-after-facts merge; receiver strictness rule.
- v0.4 (2026-10-06): review round 2: arrival only tightens; receiver field-by-field check.
- v0.3 (2026-10-06): review round 1: scope, copied bits, no-op and arrival as built.
- v0.2 (2026-10-06): status decided; the ruling and what was built.
- v0.1 (2026-10-05): proposed.
