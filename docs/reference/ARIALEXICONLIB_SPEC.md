---
title: AriaLexiconLib Specification
version: 1.2.0
status: active
date: 2026-11-11
description: "Behavioral specification for AriaLexiconLib: invariants, conformance requirements, and the contract it guarantees."
spec_type: kit
authors: MOOTx01 maintainers
relates_to:
  - ARIALEXICONLIB_INTERFACE.md  (the API surface this spec contracts)
  - GENIUSLOCUS_ARCHITECTURE_SPEC.md  (§4.1 storage taxonomy, §5.5 adjective layout, §7.2 acceptance matrix, invariants I-7 / I-8)
  - ../concepts/ARIA_LEXICON.md  (the canonical prose statement of the grammar)
purpose: |
  AriaLexiconLib reifies the ARIA grammar as data: one noun (the
  Drawer), nine verbs, four adjective categories, the seven named
  values of the trust category, and the verb-noun acceptance matrix. It carries the words and their relationships and
  nothing else: no behavior of its own beyond pure lookups over them,
  no storage, no state. Every MOOTx01 kit
  and every ARIA surface conforms to this vocabulary, so the Swift and
  Rust ports are conformance-gated to agree on the words themselves.
  The companion INTERFACE document carries the type signatures.
---

# AriaLexiconLib Specification

## § 1: What this package is

AriaLexiconLib is the single authoritative source for the vocabulary every
consumer uses to talk to a MOOTx01 estate. It states the ARIA grammar
in one sentence (*every call is one verb applied to a noun, optionally
constrained by adjectives*) and reifies the pieces of that sentence as
enumerations: the `Noun` shapes the substrate persists, the nine
`Verb`s, the four `Adjective` categories, the seven `TrustValue`s of
the trust category, and the `Acceptance` matrix
that says which verbs each shape accepts. Consumers (§ 3): GeniusLocusKit's Swift port and the `moot-mgr` app import these types
so their surfaces speak one agreed vocabulary instead of forking their
own; AriaMcpKit and the `mootx01` app declare the dependency.

This package is a **Lib**: pure vocabulary with no managed state, no
actors, and no lifecycle. Every member is a value type or a pure static
function; the package gives values back and manages nothing.

## § 2: Scope

This specification defines:

- The noun vocabulary: the eight storage shapes, the one primary noun
  (`Drawer`), and each shape's role relative to it.
- The verb vocabulary: the nine verbs, fixed at nine, and their
  partition into three initiation flows.
- The adjective vocabulary: the four cross-noun categories, fixed at
  four.
- The trust value set: the seven named values of the trust category,
  `verbatim, observed, imported, canonical, derived, proposed, ambient`,
  in that declaration order, each with its LocusKit raw tier (0 to 6).
  These are names only: neither port decodes a raw tier or orders the
  values. An undeclared raw tier names no value here, because this lib
  has no failable domain operations (§ 6) and LocusKit's `Trust` decode
  owns that mapping.
- The verb-noun acceptance matrix: which verbs each noun accepts.
- The grammar contract string.
- The cross-port conformance obligation (Swift and Rust agree on every
  value).

This specification does NOT define:

- API signatures: those live in `ARIALEXICONLIB_INTERFACE.md`.
- The values of the state, sensitivity and exportability categories:
  those are a bitmap-layout concern owned by
  `GENIUSLOCUS_ARCHITECTURE_SPEC.md` §5.5 and reified as value
  enums in LocusKit, so the two do not fork.
- Verb *semantics* (what `capture` does to storage): those live in the
  consuming kits' specs (LocusKit, GeniusLocusKit).

## § 3: Position in the kit family

```
AriaLexiconLib  ← (no MOOTx01 package dependencies)
      ▲
      │  depended on by
      ├── GeniusLocusKit    (unified nine-verb surface; Swift port)
      ├── AriaMcpKit        (projects the matrix onto MCP tools)
      ├── mootx01 app       (Swift product dependency)
      └── moot-mgr app      (lexicon payload; Swift and Rust ports)
```

**Depends on:** no MOOTx01 package; it sits beneath everything that
speaks ARIA. The Swift port has no dependencies. The Rust port depends
on `serde` (derive) for the wire encoding (C-6); `serde_json` is a test
dependency only.

**Consumed by:** package dependencies on this lib, as declared in the
manifests:

- GeniusLocusKit (Swift): checks verb calls against `Acceptance`.
- AriaMcpKit (Swift): declares the product dependency.
- `apps/mootx01` (Swift): declares the product dependency.
- `apps/moot-mgr` (Swift and Rust): builds the lexicon payload from the
  case lists and the acceptance matrix.

GeniusLocusKit's Rust port does not depend on the `aria-lexicon-lib`
crate. It keeps its own copy of the verbs, nouns, flows and matrix
(`packages/kits/GeniusLocusKit/rust/src/verbs/lexicon.rs`) and checks
that copy against the Swift values in its own parity test.

LocusKit does not depend on this package. It reifies the values of the
state, sensitivity and exportability categories as its own enums (§ 2),
is the source of truth the trust value names mirror (its `Trust`), and
cites the matrix in documentation.

Any future ARIA surface consumes the lib the same way. Consumers conform
to the vocabulary; the lexicon never reaches back up to them.

## § 4: Invariants

**I-1 (verb count, = architecture spec I-7):** the verb set has exactly
nine members: `capture, reanchor, mutate, withdraw, expunge, recall,
propose, associate, learn`. New domain operations compose these; they do
not extend the vocabulary.

**I-2 (adjective category count, = architecture spec I-8):** the
adjective set has exactly four categories: `state, trust, sensitivity,
exportability`. Every persisted row carries a value in each, whatever
its storage shape.

**I-3 (one primary noun):** exactly one noun is `primary`, the
`Drawer`. Every other shape has a non-primary role (`rung`, `structure`,
or `product`).

**I-4 (cross-port value identity):** the Swift and Rust ports declare
the same cases, in the same names, in the same order, and the same
`Acceptance` matrix. Neither port leads; both must agree (conformance
gate, § 7).

**I-5 (data, not behavior):** every member is a value type or pure
function. The package holds no mutable state and performs no I/O.

**I-6 (trust value set):** the trust category has exactly seven named
values, `verbatim, observed, imported, canonical, derived, proposed,
ambient`, in that order, with raw tiers 0 to 6 in that order, equal to
LocusKit's `Trust`.

## § 5: Behavioral contracts

**B-1 (total acceptance matrix):** `Acceptance.verbs(for:)` is total over
`Noun`, it returns a defined verb set for every noun, including the
empty set for `Vector` (the substrate-managed rung is not directly
verb-addressable).

**B-2 (role partition):** `Noun.role` partitions the eight shapes,
`Drawer` → `primary`; `kgFact`, `Vector` → `rung`; `Tunnel`,
`DiaryEntry`, `Association` → `structure`; `Proposal`,
`LearnedReference` → `product`.

**B-3 (flow partition):** `Verb.flow` partitions the nine verbs, the
six caller-driven verbs (`capture, reanchor, mutate, withdraw, expunge,
recall`), the two substrate-driven verbs (`propose, associate`), and the
one grounding-driven verb (`learn`).

**B-4 (determinism):** every accessor is a pure function of its input,
same input, same output, no ordering or environmental dependence.

## § 6: Error model (conceptual)

Not applicable. AriaLexiconLib has no failable domain operations: every
member is a value or a total pure function, so there is no error enum and
no recovery posture. The only failure is decoding a string that names no
case (Swift `init?(rawValue:)` and `Codable`, Rust serde); that belongs
to the codec and the consumer, not to this library. (A consumer that *rejects* an illegal (verb, noun)
pair raises its own error: e.g. GeniusLocusKit's
`VerbError.rejectedByLexicon`: citing this matrix; that error lives in
the consumer, not here.)

## § 7: Conformance requirements

**C-1:** `Verb.allCases.count == 9` and `Adjective.allCases.count == 4`
(I-1, I-2). The Rust version's `Verb::ALL` and `Adjective::ALL` have the
same lengths.

**C-2:** `Noun.primary == .drawer`, and exactly one noun reports
`role == .primary` (I-3).

**C-3:** the `Acceptance` matrix matches architecture spec § 7.2 for
every noun: drawer accepts {capture, reanchor, mutate, withdraw,
expunge, recall}; tunnel {capture, mutate, withdraw, expunge, recall};
kgFact {mutate, withdraw, expunge, recall}; vector {}; diaryEntry
{recall}; proposal {propose, mutate, withdraw, expunge, recall};
association {associate, mutate, expunge, recall}; learnedReference
{learn, mutate, withdraw, expunge, recall}. A shape accepts the
substrate-driven verb that produces it: `propose` creates a Proposal
and `associate` accumulates connective weight into an Association, so
each row includes its creating verb.

**C-4:** the flow partition (B-3) and role partition (B-2) hold for
every verb and noun.

**C-5 (cross-port, I-4):** the Swift version and the Rust version produce
identical case names, ordering, flow/role assignments, and acceptance
sets. The shared conformance harness asserts this; a divergence fails
the gate before either port ships. Today each port pins the same literal
values (cases, order, roles, flows, matrix, trust values and raw tiers,
wire strings) in its own unit
tests, run by `make test-one DIR=packages/libs/AriaLexiconLib` and
`make test-one DIR=packages/libs/AriaLexiconLib/rust`.

**C-6 (wire-string identity):** both ports serialize every case to the
same camelCase wire string, Swift via `Codable` on the `String` raw
values (case names ARE the raw values), Rust via serde
(`rename_all = "camelCase"`) on all six enums and the `as_str()`
accessors on `Noun`, `Verb`, `Adjective` and `TrustValue`. Both ports pin every variant's wire string:
Swift tests JSON encoding of every case, and Rust tests `as_str()` and
serde output, so a JSON lexicon payload is byte-identical across ports.

**C-7 (trust value set, I-6):** `TrustValue.allCases.count == 7` and
Rust `TrustValue::ALL` has seven members. Both ports pin the names, the
declaration order, each value's raw tier (`bitmapRaw`, Rust
`bitmap_raw()`: verbatim 0, observed 1, imported 2, canonical 3,
derived 4, proposed 5, ambient 6) and each wire string, and both refuse
to decode a name that is not declared.
