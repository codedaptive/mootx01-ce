---
title: ContextDistillLib Specification
version: 3.2.6
status: active
date: 2026-12-09
description: Complete-content distillation and separately invoked prototype ordering and skim contracts.
spec_type: kit
authors: MOOTx01 maintainers
relates_to:
  - docs/reference/CONTEXTDISTILLLIB_INTERFACE.md
  - docs/reference/SUBSTRATEML_SPEC.md
  - docs/reference/GENIUSLOCUSKIT_SPEC.md
---

# ContextDistillLib Specification

## § 1: What this package is

ContextDistillLib is a **Lib**: pure text functions and value types, without
managed state or a model lifecycle. Its normal product use is post-retrieval
complete-content distillation. Separate orderReducer and Skim APIs take already
distilled text. Ordering remains a prototype.

Complete distillation compacts representation, not a selected passage subset.
The explicit older v23.2 recipe remains; selectable v22 is retired.

## § 2: Scope

This contract covers complete compaction, converter identity, provenance,
dependency-group ordering, byte-budgeted skim, fallback and cross-port parity.
The companion INTERFACE owns signatures. Storage, retrieval ranking, lens
selection, wire authorization and generative rewriting are outside scope.
Optional learned token selection is defined separately below.

## § 3: Position in the kit family

**Depends on:** Foundation/CryptoKit and the MootProductIdentity library in
Swift; serde, serde_json, substrate-kernel (SHA-256) and moot-product-identity
in Rust. The product-identity library is used only by the convenience
initializers that copy reference-expansion limit settings into
`ReferenceExpansionLimits` (`init(settings:)` in Swift, `from_settings` in Rust;
§ 5.1). The engines read no file, make no network call, take no clock reading
and make no kit calls.

**Consumers:** GeniusLocusKit shared hydration and SubstrateML's text-rendering
compatibility path. AriaMcpKit recall distillation, Skim, the recall lens and
the recall token-scorer registry; CognitionKit distilled recall; the
ModelRuntimeKit LLMLingua providers (learned compression); the AriaMcpKit tool
dispatch and Rust recall compression builder; and the mootx01 application's
recall compression builder.
NeuronKit retains its structural confidence/success contract.
Consolidation renders complete combined source through the shared renderer;
fingerprint-only paths disable rendering. The old core-first/tail assembly is
removed, not maintained as a competing renderer.

## § 4: Invariants

**I-1: Pure:** identical source, recipe, deterministic counter, reference-expansion
limits and supplied `now` yield identical output. The caller supplies the limits
and `now`; the engines read neither the disk nor the wall clock. No randomness,
model or estate mutation.

**I-2: Source authority:** original text stays immutable. Digests are lowercase
SHA-256 over UTF-8. Smaller representation is not proof of AI comprehension.

**I-3: Separation:** Distiller never implicitly orders or skims. The view APIs
never redistill. ARIA explicitly composes complete distillation with source-order
Skim through `moot_memory_get(depth: "skim")`; ordinary distillation stays complete.

**I-4: Coordinates:** spans are half-open Unicode scalar/code-point offsets,
not grapheme or UTF-16 offsets. Distillation carries parallel UTF-8 offsets.
Skim budgets and returned sizes count UTF-8 bytes, not tokens.

**I-5: Accounting:** complete compaction gates use the supplied deterministic,
nonnegative counter, including legends. Standard dispatch uses an advisory
estimator, not a model tokenizer. No fixed savings percentage is guaranteed.

**I-6: Structural admission on the read path:** live recall (`distilled`
or `full`) processes the complete document with the original v23.2 recipe.
After atomization, before expensive selection, inputs with more than 1,500
atoms skip distillation and return the exact original, including whitespace.
The result records `compression_skipped`, `unsafe_to_distill`, `atom_count`
and `atom_limit`. Inputs at or below the limit use unchanged selection.
There is no byte-size gate, recursive chunking, or selector-work cutoff.
The retired `recall_distillation.max_source_bytes` key is ignored.
Both ports atomize every input exactly as the Python oracle does (C-1). The six real
long test documents contain at most 626 atoms in either port, so the shared
1,500-atom threshold leaves more than twice the measured maximum. The ports
currently atomize these documents differently (known gap G-1, § 10).
Offline/default distillation retains the frozen recipe without admission.

## § 5: Behavioral contracts

### § 5.1: Complete Distiller

Identity: `complete-form@complete-form-visible-v6`; pure reducer version:
`complete-form-visible-v6`. The bounded chain applies eligible clock compaction,
ordered JSON tables, repeated-line references, JSON blocks, duplicate declarations,
timestamp-prefix factoring and visible-reference rendering. Each transformation
has an eligibility/savings gate. Ineligible material passes through. No passage
selection, source-passage reordering or invented paraphrase is performed.

Reserved visible-reference input is validated. JSON object encounter order and
supported integer values are preserved. Unsupported/ambiguous forms (floating-point
forms, duplicate keys, signed zero) stay unchanged. JSON nesting is bounded at
128 and decimal integers at 4,300 digits. Surrounding line separators survive,
including CRLF and Unicode separators. Swift uses Foundation regular
expressions in the complete grammar and Rust uses hand-written scanners. The
matching technique is not part of this contract; both ports produce the
identical output that C-1 requires.

Repeated-text reconstruction is bounded before every append by the
reference-expansion limits the caller supplies: `maxBytes` and `maxRatio` (Rust
`max_bytes` and `max_ratio`). Both limits measure UTF-8 bytes. A caller that
uses product settings takes them from `context_distill.reference_expansion_max_bytes`
(default 8,388,608) and `context_distill.reference_expansion_max_ratio` (default
64); the engines never read those settings themselves. Crossing either limit
preserves the exact input and returns
a structured `reference_expansion_limit_exceeded` error in the result instead
of materializing the requested expansion.

Pure results carry text, version, source/representation digests, visible-reference
status and counts. Model-assistance and quality-qualified flags are false:
mechanical reconstruction is not semantic qualification.

### § 5.2: Dispatch, envelope and v23.2

Standard input contains original text and an optional explicit enrichment trailer.
Complete dispatch preserves that trailer intact. Core is the complete reducer's
output or unchanged source on representation error. Every complete dispatch
passes the reference-expansion limits the distiller was constructed with to the
complete reducer. Both `aiText` and
`miningBody` are core combined with trailer. Combination inserts one space
when both operands are nonempty, otherwise returns the nonempty operand.

Schema remains `1`, converterVersion remains `distill-plus-v1`.
RulesetVersion distinguishes `complete-form-visible-v6` from
`intent-span-v23.2-attributed-prose`. The retained explicit converter identity is
`intent-span-v23-attributed@intent-span-v23.2-attributed-prose`.
V23.2 retains shape/atom selection, trailer projection and attributed-peer
rendering. Its helper classifier does not select between converter recipes.

All envelope fields remain present. Shape classifies original content.
Span unit strings are `unicode-code-point` and `byte`.
Complete dispatch emits no span for empty input, otherwise one `complete-source`
span with `start`, `end`, `start_utf8_byte`, `end_utf8_byte` covering all
original content. V23.2 uses per-atom spans.

Complete metrics: `original_bytes`, `original_tokens_est`, `core_bytes`,
`trailer_bytes`, `applied_trailer_bytes`, `distilled_bytes`,
`distilled_tokens_est`, `compression_ratio_ppm`.
The ratio is returned bytes/original bytes × 1,000,000 (zero for empty source),
including the trailer. Selection details: `mode: complete-form`,
`complete: true`, `rendering: complete-form-visible-v6`,
`count_unit: tokens_estimate`, `model_assistance: false`,
and `fallback_unchanged`.

Output-changing rule revisions require new recipe identities in both ports;
envelope structure changes require a schema revision. Historical v22 fixtures
may test shared primitives but cannot select v22.

### § 5.3: Prototype orderReducer

Version `dependency-groups-utf8-v1`. Partition into conservative dependency
groups, preserving heading/material, list/fence/label and dependent-opening
relationships. Positional-reference or ambiguous structure may keep the whole
body together. Rank by distinct case-folded lexical query overlap, descending,
with stable source-order ties. Empty queries preserve order. The frozen Unicode
16.0.0 passage word and decimal tables stabilize lexical scoring across ports;
they are distinct from the Unicode 17.0 regex word and digit classes. This is
not semantic ranking.

All groups are retained; whitespace separators retain their output slots.
The complete ordered text is not a skim.

### § 5.4: Skim

Return a leading whole-group prefix of the plain or ordered view under a positive
UTF-8 byte budget. Never skip a group to fit a later group. Return an oversized
first group intact with `budgetHonored: false`. Empty input is a complete empty
view. `text + continuation == fullText`; `complete` means no remainder, not
semantic sufficiency. Returned bytes measure only preview text. Spans and group
order describe the rendered view's groups.

Continuation is a literal local remainder, not an authenticated cursor. A future
wire consumer must choose preview fields rather than transmit fullText alongside
the preview and negate savings. Normal consolidation/lens output is never Skim.

## § 6: Error model (conceptual)

| Category | Trigger | Recovery |
|---|---|---|
| Invalid representation | Reserved references fail validation/reconstruction | Pure reducer errors; standard dispatch preserves source and marks fallback |
| Unsupported compaction | Form outside supported bounded grammar | Leave unchanged; not a record failure |
| Invalid budget | Zero or negative | Error; caller supplies positive budget |
| Oversized first group | Dependency group exceeds budget | Intact output, explicit budget-not-honored flag |

Errors are structured types in both ports (Rust: known gap G-15, § 10).

## § 7: Conformance requirements

**C-1:** Match frozen complete-form output, digests and counts under the same
counter in both ports. Preserve explicit v23.2 golden results. Atomize as the
Python oracle does (I-6).

**C-2:** Match passage text/remainder/full text, spans/order and budget metadata.
Cover empty input, Unicode, fences, invalid budgets, oversized groups,
reconstruction and stable ties.

**C-3:** Test malformed reserved references, bounded JSON and exact integers,
all supported line separators, full-source fallback and intact trailers.

**C-4:** Consumer regressions preserve fingerprint, confidence, SNR and success
math when rendering changes or is disabled. Consolidation preserves full
combined-source boundaries.

Native parity is not blinded semantic qualification. Real comprehension and
useful skim selection are measured separately in the TokenSaver lab.

## § 8: Out of scope

- Retrieval ranking and ARIA response selection: GeniusLocusKit/ARIA.
- Stored secondary text, reindexing and estate migrations.
- Model use, escalation and user preference gating: future caller policy.
- Authenticated continuation protocol: future access-surface contract.

## § 9: Open questions

Ordering usefulness and how much Skim can omit without harming record-selection
judgment remain experimental. Conservative grouping may return the entire body.
Neither edge prevents independent use of the complete Distiller.

## Optional learned recall compression

The deterministic recall distiller remains the default. An explicitly selected
learned strategy consumes already retrieved, attributed source blocks. It does
not replace complete-content distillation or write a second memory representation.
CognitionKit/ARIA provide the current `moot_recall_distilled` consumer; the owning
runtime adapter provides scores. This Lib owns reconstruction and retention and
imports no stateful Kit or model framework.

`LearnedEvidenceCompressor.compress` in Swift and
`learned_evidence_compression::compress` in Rust receive an injected scorer and
a deterministic fallback. The baseline deterministic invariants still apply to
the existing entry points. Learned output depends on supplied model scores;
provider calls have bounded work and a deadline. The caller supplies `now`, and
every score request deadline is `now` plus a 30-second allowance.

Every block retains source ID/revision and attribution. Kept words carry original
half-open Unicode-scalar and UTF-8 spans. On the generic-scorer path, kept words are joined as follows, in both ports:
adjacent kept words keep the source text between them; non-adjacent kept words are
separated by `" … "`, or by `"\n…\n"` when the source gap between them contains a
newline (U+000A); the text before the first and after the last kept word is dropped.
Native LLMLingua uses the evaluated tokenizer decoder without invented separators. Invalid, truncated or incomplete score alignment triggers the
selected fallback. Explicit protected spans, speaker-prefix/negation-clause
protection and conservative name/number/date retention take priority over budget
(clause protection: known gap G-4, § 10).
On the generic-scorer path, speaker labels stay with their turn. A word inside a
speaker turn carries that turn's label words: the words before the turn body on its
opening line, as classified by `speakerTurns` (Swift) and `atoms::speaker_turns`
(Rust). Seeding is unbudgeted: every word that protection keeps also keeps its turn's
label words, so protected words and their labels can leave status `budget_unmet`
(Swift `budgetUnmet`). Each budget candidate is admitted together with its turn's
label words; if the total cost then exceeds `targetTokens`, the candidate and its
label words are rolled back together. Candidates rank by keep score, highest first;
`-0.0` and `0.0` are equal, and equal scores rank by block index, then word index
(source order). Non-finite scores never reach ranking, because coverage validation
rejects them. When the scorer's score call, the native LLMLingua scoring call or the
native LLMLingua projection fails, the fallback `reason` is the fixed prefix
`learned provider failed: ` followed by a detail; the detail is the platform's error
text and is not contractual.
A request may also carry the recall query, in both ports (Swift: known gap G-3,
§ 10). On the generic-scorer path a query adds recall protection to each block: the
whole block when it exceeds 131,072 UTF-8 bytes; otherwise source protection plus
whole user/human/customer/interviewer turns, the following assistant/agent/
interviewee turn when the question turn is relevant and asks a question, and,
for text without speaker turns, every sentence that contains a content-bearing
query term or overlaps existing protection. Without a query, the generic-scorer
path applies the conservative name/number/date/negation word retention (G-4,
G-13); with a query set, query protection replaces it. The native LLMLingua path
receives only the block's explicit protected spans (known gap G-14, § 10).
These heuristics are not universal multilingual entity or entailment detection.

The native LLMLingua path uses exact cl100k counts for target rates and receipts,
mean subword scores, per-chunk weighted percentile selection, protected force
forms/digits and the evaluated fast tokenizer decoder. Legacy generic scorers
retain their whitespace-unit budget. Unavailable exact fallback counts are
explicitly labeled `whitespace-estimate`.
A request has a positive target/work limit and at most 32 blocks. Protected
content may exceed the target and produces `budget_unmet` with the actual count.
The caller can reduce the selected evidence set rather than discard protection.

`learned_preferred` follows the requested bounded deterministic or exact
complete-source fallback. Complete-source fallback preserves original whitespace
and reports `compression_skipped`. `learned_required` reports `unavailable` on
provider failure, even when a complete-source fallback policy was supplied.
Absent optional configuration selects restored whole-document v23 MootDD in
RecallDistilled. Other deterministic converter entry points remain unchanged.

The Lib neither stores nor syncs compression results. Pre-encoding compression
and SecurityLingua remain separate functions. Native compression now uses the
selected BERT/XLM-R profiles through Core AI or ONNX Runtime; the older FP32
prototype is not the selected production configuration. Paired output agreement is an
implementation check, not a new claim of downstream answer accuracy.

## § 10: Known gaps

These are places where the code does not yet meet this specification. The
contract above holds for both ports; each row is a code defect and stays listed
until the code is fixed. Interface-level gaps carry the same IDs in the
companion INTERFACE § 17.

| Gap | Rule | Where |
|---|---|---|
| G-1: The ports atomize the six real long test documents differently: 110–371 atoms in Swift, 110–626 in Rust. Which port matches the Python oracle on these documents is not established. | I-6, C-1 | atom layer, both ports |
| G-2: Swift `ContextDistillConverter` has no ruleset-version accessor; Rust has `ruleset_version()`. Swift callers read the ruleset only from the distilled result. | INTERFACE § 4 | Swift `ContextDistillConverter` |
| G-3: Swift `CompressionRequest` has no recall query, so Swift never adds recall protection. | Optional learned compression | Swift `CompressionRequest`, `LearnedEvidenceCompressor.compress` |
| G-4: On the generic-scorer path, without a query and without explicit protected spans, `compress` keeps only single words chosen by a word heuristic (negations, digits, capitalised words, a first word ending in `:`). Speaker-prefix and negation-clause protection applies only when the caller passes `sourceProtectionSpans` output in as explicit spans. | Optional learned compression | `compress`, both ports |
| G-7: An unknown scanner name traps in Swift (`preconditionFailure`); Rust returns `None`. The contract is Rust's: an unknown name is reported, not fatal. | INTERFACE § 9 | Swift `finditer(pattern:in:)` |
| G-8: The character-class helpers are not counterparts. Rust `py_ascii_alnum`, `py_ascii_alpha` and `py_ascii_upper` are ASCII-only; Swift `pyIsAlnum`, `pyIsAlpha` and `pyIsUpper` are Unicode. Neither port has the other's class. The regex classes are shared and frozen at Unicode 17.0 in both ports: Rust `py_word_char` and Swift `isPythonWordChar` use the Python word class (L*, Nd, Nl, No, `_`); Rust `py_digit` and Swift `pyIsDigit` use Nd. | INTERFACE § 10, C-1 | text utilities, both ports |
| G-9: The public surfaces differ in visibility, not in function. Public in Rust only: the atom-builder helpers (`physical_lines`, `known_speaker`, `heading_level`, `is_list_line`, `indent_width`, `sentence_spans`, `pipe_spans`), `overlap_permille` and `render_peer_attributed_prose` (all internal in Swift), the `terms` helpers `query_terms`, `is_stopword`, `is_scoring_stopword`, `is_query_stopword` and `SCORING_STOPWORDS` (`normalized_terms` is public in both ports), `find_trailer_pub`, and the text helpers `word_start_boundary`, `word_end_boundary` and `py_lower_char`. Public in Swift only: `sourceOccurrences`, the `String` convenience overloads, and `ShapeDecision.has`, `asDict` and `canonicalJSON`. Which public set is the contract awaits a ruling. | INTERFACE § 6, § 7, § 8, § 10, § 11 | both ports |
| G-10: Scanner match groups are indexed differently. Swift `MatchResult.groups` holds the capturing groups only, like Python `m.groups()`; Rust `ScannerMatch.groups[0]` is the full match and the captures follow. The same index means a different group in each port. Which convention is the contract awaits a ruling. | INTERFACE § 9 | scanner match records, both ports |
| G-12: v23.2 selection divides the work differently. Swift `intentSpan` takes the trailer text, projects it and returns `projectedTrailer`; Rust `intent_span_selection*` takes the applied trailer byte count and returns no projected trailer (the Rust distiller projects it). Which division is the contract awaits a ruling. | § 5.2, INTERFACE § 8 | selection layer, both ports |
| G-13: The word heuristic of G-4 is not the same in both ports. Swift counts decimal digits only and trims Unicode punctuation; Rust counts every numeric character (for example `½`) and trims ASCII punctuation only, so a negation in curly quotes is protected in Swift and not in Rust. The capitalised-word test also differs: Swift's uppercase set includes titlecase letters, Rust's does not. Swift lowercases before trimming, Rust trims first. The list is not exhaustive. Rust also skips the heuristic when a query is set (G-3). Which character rules are the contract awaits a ruling. | Optional learned compression | `protects`, both ports |
| G-14: The native LLMLingua path receives only the block's explicit protected spans; a recall query adds no protection there. Whether query protection belongs on the native path awaits a ruling. | Optional learned compression | `compress`, native LLMLingua path |
| G-15: Rust reports complete-content, passage-view and LLMLingua errors as strings; Swift throws the typed errors `CompleteContentError`, `PassageViewError` and `LLMLinguaSelection.Error`. Zero budgets and invalid representations fail in both ports. The contract is the typed error, per the repository rule for structured error enums. Scorer errors are untyped in both ports and never leave `compress`, which falls back; whether the scorer contract needs a typed error awaits a ruling. | § 6 | Rust error returns; `TokenScorer`, both ports |
