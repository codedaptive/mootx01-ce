# CONTEXTDISTILLLIB changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from CONTEXTDISTILLLIB_INTERFACE.md on 2026-11-11

### 3.2.2 — 2026-10-25

PATCH: a correction to meet the existing contract, with no signature change and no consumer
action (VERSIONING.md § 1.3 and § 3.3). § 9 already states the oracle's leftmost trailer start and the SPEC's C-1 requires the frozen
oracle output, so this adds no requirement, unlike 3.2.0, and follows 3.2.1 (G-11). Rust
`find_trailer` now takes the leftmost valid `(*[` start, as the frozen oracle TRAILER_RE under
`re.search` and Swift `trailerRESearch` do, so Rust `scan_trailer_re` and `split_enrichment`
output changes on text with two trailer candidates. Known gap G-20 is closed and its § 17 row
and the SPEC § 10 row are removed; the § 9 sentence and the § 11 comment that named it now
state the leftmost start (Ruling S-104). The gate is the six oracle-generated cases
`trailer_leftmost_*` in `g16-oracle-parity.json`, section `scanner_unicode_digits` (417 cases)
and section `split_enrichment` (39 cases), read by Swift `G16OracleParityTests` and Rust
`rust/tests/g16_oracle_parity.rs`. Open gap IDs are G-1 to G-4, G-7 to G-10 and G-12 to G-15.

### 3.2.1 — 2026-10-25

PATCH: no signature change and no consumer action (VERSIONING.md § 1.3 and § 3.3). Rust
`scan_trailer_re` returns the raw oracle trailer group, keeping its leading whitespace as
Swift `trailerRESearch` does; `groups[0]` remains the full match (Ruling S-102, K-653).
Known gap G-11 is closed and its § 17 row is removed; the § 9 sentence that named it is
removed. The gate is the shared case `trailer_raw_group_mixed_space_fs` in
`g16-oracle-parity.json`, section `scanner_unicode_digits` (411 cases). The frozen passage
word and decimal tables are Unicode 16.0.0 (K-652), as the SPEC § 5.3 note states; the
table data is unchanged. Known gap G-20 is added to § 17 and SPEC § 10 (Ruling S-104): Rust
`find_trailer` takes the rightmost valid `(*[` candidate where the oracle and Swift take the
leftmost start. The trim above is closed; the candidate choice is not, and § 9 and § 11 name
it. Open gap IDs are G-1 to G-4, G-7 to G-10, G-12 to G-15 and G-20.

### 3.2.0 — 2026-10-24

MINOR: new requirements, with no signature change and no consumer action (VERSIONING.md §
1.2 and § 3.3). § 16 now states three rules for the generic-scorer path. Speaker-label
propagation (Ruling S-78): Swift `compress` keeps a turn's label words with each kept word,
as Rust already did, so Swift output changes to Rust's on dialogue input. Score ties (K-610,
Ruling S-80): Rust ranks `-0.0` equal to `0.0` with source-order ties, as Swift does, so
Rust output changes for tied scores of `-0.0` and `0.0`. Fallback reason (K-610, Ruling
R-282): both ports give `learned provider failed: <detail>` when the scorer's score or
LLMLingua scoring fails or a native projection fails, so Rust output changes for its reason
strings. `budget tokenizer unavailable: <detail>` and the coverage and identity fallbacks
keep their own text. Known gaps G-18 and G-19 are removed from § 17 and SPEC § 10. The
shared vector file `Tests/ContextDistillLibTests/Vectors/learned-compression-labels.json` is
added. No signature change; 3.1.0 history lines corrected for the rulings (K-624).

### 3.1.0 — 2026-10-24

MINOR: a new requirement, with no signature change and no consumer action (VERSIONING.md §
1.2 and § 3.3). § 16 states the generic-scorer join of kept words for both ports: adjacent
kept words keep the source text between them; non-adjacent kept words are separated by `" …
"`, or by `"\n…\n"` when the source gap between them contains a newline; the text before the
first and after the last kept word is dropped. Swift `compress` now produces the Rust join
(Ruling S-77), so Swift output changes for adjacent kept words whose source gap is not one
space and for non-adjacent gaps that contain a newline. Known gap G-17 is removed from § 17.
New Known gaps G-18 and G-19 are added to § 17 and SPEC § 10; both were ruled afterwards:
G-18 by S-78 (the SPEC speaker-prefix priority is the contract; Swift follows Rust), and
G-19 by S-80 (ties follow Swift) and R-282 (fixed reason prefix `learned provider failed:
<detail>`). Both are closed in 3.2.0.

### 3.0.0 — 2026-10-24

MAJOR: signatures change in both ports, so every consumer must change its calls.
§ 2: Swift `ContextDistiller.init()` becomes `init(referenceExpansionLimits:)`; Rust
`ContextDistiller::new()` becomes `new(limits)` with no default. § 13: new
`ReferenceExpansionLimits` (Swift `init(maxBytes:maxRatio:)` and `init(settings:)`;
Rust `new` and `from_settings`); `CompleteContentReducer.distill` takes `limits` and
no longer reads the product settings from disk. § 16: Swift `compress` takes `now: Date`,
Rust `compress` takes `now_millis: i64`; every score deadline is `now` plus the
30-second `scorerDeadlineAllowance` / `SCORER_DEADLINE_ALLOWANCE_MILLIS`. Known gaps G-5
and G-6 are closed; § 1 states that `MootProductIdentity` is used only by the settings
initializers. § 15 examples use the new constructor. SPEC 3.0.0 is paired. The class is MAJOR (VERSIONING §1: every consumer has to change its calls; §3: a documented requirement is redefined).

### 2.0.0 — 2026-10-24

MAJOR. Rust only: `ascii_word_char` and `ascii_word_boundary_at` are removed. They were listed in § 10 and the G-9 list before 1.5.4. Neither had a caller in either port. The class is MAJOR because a documented public function was removed (VERSIONING § 1.1 and § 3.3). Having no caller does not change the class (settled S-64).

The rest of the 1.5.4 content ships as part of this release, unchanged: G-16 is closed in both ports, the `\w` and `\d` classes are frozen at Unicode 17.0, and the intent scanners match Unicode Nd digits. New Known gap G-17 (§ 17, SPEC § 10): learned-evidence compression joins kept words differently in the two ports; both joins are stated in the SPEC § 10 row. Ruling S-77 later made the Rust join the contract.

### 1.5.4 — 2026-10-24

Rust only: `ascii_word_char` and `ascii_word_boundary_at` are removed from § 10 and from the G-9 list; neither had a caller in either port. It is classed MAJOR in 2.0.0 above, because a documented public function was removed. G-16 is closed in both ports at the sites SPEC 1.5.4 lists, and its § 17 row is removed. G-8 no longer lists `py_digit` as ASCII-only (Unicode Nd, as Swift `pyIsDigit`). The word class `\w` is the Python word class (L*, Nd, Nl, No, `_`) and `\d` is Nd, both frozen at Unicode 17.0 in both ports. Gate: shared vectors `g16-oracle-parity.json`, with exhaustive positive and negative class membership and date, number and email suffix probes.

Also in 1.5.4: `splitlines()` now applies in shape classification and peer-attributed prose rendering (both ports, both sites); physical lines, speaker turns and line spans stay `\n`-only. Every caller of `isPythonWordChar` / `py_word_char` and `pyIsDigit` / `py_digit` uses the frozen classes above, so the intent scanners' `NUMBER_RE`, `DATE_RE`, `INLINE_NUMBERED_RE`, the `EMBEDDED_USER_FACT_RE` timestamp and the numeric part of `QUANTITY_VALUE_RE` match Unicode Nd digits as the oracle's `\d` does; explicit `[0-9]` classes stay ASCII. The scanner change is gated by the 410-case shared section `scanner_unicode_digits` in `g16-oracle-parity.json`. Re-dumped at the final code, the 502-original / 15,186-line bed shows no changed shape classification, label set, atom count or line classification in either port, and the ports agree; the full-row, scanner and selection oracle-conformance suites pass in both ports. The removal in the first paragraph of this entry is classed MAJOR in 2.0.0 above.

### 1.5.3 — 2026-10-24

No signature change. Selection-loop performance fix in both ports (running maximum overlap per candidate); output and tie order unchanged.

### 1.5.2 — 2026-10-19

No signature change. New § 17 Known gap G-16 (same ID as SPEC § 10) for the
whitespace, line-splitting and case-folding sites that still differ from the oracle.

### 1.5.1 — 2026-10-18

§ 5 lists the public `CodingKeys` enum that `DistilledRepresentation`'s `Encodable`
conformance uses (doc drift only). SPEC and INTERFACE share the kit version.

### 1.5.0 — 2026-10-14

One contract for both ports. § 4 gives Swift the converter `rulesetVersion`;
§ 8 describes the span record once; § 9 states unknown-name and trailer-search
behaviour once; § 10 and § 16 state one behaviour; the differences move to the
new § 17 Known gaps (G-2, G-3, G-7 to G-12, G-15; IDs shared with SPEC § 10);
§ 1, § 8 and § 9 point at them. SPEC and INTERFACE share the kit version.

### 1.4.0 — 2026-10-14

Synced with the code: § 1 file lists, platforms and dependencies; Rust
`IntentAtomsResult`, atom, term and selection functions; corrected Swift atom and
selection signatures; Rust scanner names (`ScannerMatch`, `scan_*_re`,
`scan_by_name`); Rust § 10 text utilities; the `estimateTokens` formula;
make-based test commands; the Rust-only recall-query option and Rust LLMLingua
helpers in § 16. Changelog ordered newest first.

### 1.3.4 — 2026-10-13

Changelog wording: process references removed. No contract change.

### 1.3.3 — 2026-09-28

Removed links to private lab records and lab/test commentary; the contract text is unchanged.

### 1.3.2 — 2026-09-25

Add native LLMLingua word-score and exact budget-counter contracts, optional
retention rate, protected-token selection and tokenizer-specific decoding.

### 1.3.1 — 2026-09-25

Restore whole-document v23.2 recall with unchanged selection. Replace byte and
work ceilings with a measured 1,500-atom structural admission gate; remove
recursive chunking and the obsolete max_source_bytes setting. Above the gate,
return exact original content with count/limit and unsafe-to-distill metadata.

### 1.3.0 — 2026-09-23

Add the optional learned evidence compression contract.

### 1.2.0 (2026-09-15)

Add the structured reference-expansion limit result shared by Swift and Rust;
document exact-input fallback and settings-governed UTF-8 byte limits.

### 1.1.0 (2026-09-15)

Add `boundedSelection` / `distill_with_selection_budget` and the `bounded`
argument of `intentSpan`: the recall read path declines compression above the
source-byte, atom and selector-work ceilings and returns the complete source.
Record the existing `peerDialogue` argument. Paired with SPEC 1.1.0.

### 1.0.0 (2026-09-08)

Add native complete reducer and separate prototype orderReducer/Skim signatures,
errors, examples and tests; remove v22 selection. Correct explicit converter
argument and source offset units. Paired with SPEC 1.0.0.

### 0.2.1 -- 2026-09-06

Documented inline hydration as the product consumer.

### v0.2 -- 2026-09-02

Add IntentSpanV23Attributed to the Swift and Rust converter enums, document ContextDistillConverter for both ports, and document the selection_details.rendering key.

### v0.1 -- 2026-09-02

Initial interface document. Authored from the conformance implementation.

## Earlier entries, moved from CONTEXTDISTILLLIB_SPEC.md on 2026-11-11

### 3.2.2 — 2026-10-25

PATCH: a correction to meet the existing contract, with no signature change and no consumer
action (VERSIONING.md § 1.3 and § 3.3). INTERFACE § 9 already states the oracle's leftmost trailer start and C-1 requires the frozen
oracle output, so this adds no requirement, unlike 3.2.0, and follows 3.2.1 (G-11).
Rust `find_trailer` now takes the leftmost valid `(*[` start, as the frozen oracle TRAILER_RE
under `re.search` and Swift `trailerRESearch` do, so Rust `scan_trailer_re` and
`split_enrichment` output changes on text with two trailer candidates. Known gap G-20 is closed
and removed from § 10 and INTERFACE § 17 (Ruling S-104). The gate is the six oracle-generated
cases `trailer_leftmost_*` in `g16-oracle-parity.json`, section `scanner_unicode_digits`
(417 cases) and section `split_enrichment` (39 cases), read by Swift `G16OracleParityTests` and
Rust `rust/tests/g16_oracle_parity.rs`.

### 3.2.1 — 2026-10-25

PATCH: no signature change and no consumer action (VERSIONING.md § 1.3 and § 3.3).
Rust `scan_trailer_re` now returns the raw oracle trailer group, keeping its leading
whitespace as the Python oracle and Swift `trailerRESearch` do; `groups[0]` remains the
full match (Ruling S-102, K-653). Known gap G-11 is closed and removed from § 10 and
INTERFACE § 17. The gate is the shared case `trailer_raw_group_mixed_space_fs` in
`g16-oracle-parity.json`, section `scanner_unicode_digits` (411 cases). § 5.3 now names
Unicode 16.0.0 for the frozen passage word and decimal tables, distinct from the Unicode
17.0 regex classes (K-652); the table data is unchanged. Known gap G-20 is added to § 10
(Ruling S-104): Rust `find_trailer` takes the rightmost valid `(*[` candidate where the
oracle and Swift `trailerRESearch` take the leftmost start. The trim above is closed; the
candidate choice is not. The fix is queued as feature cdl-trailer-leftmost.

### 3.2.0 — 2026-10-24

MINOR: new requirements, with no signature change and no consumer action (VERSIONING.md §
1.2 and § 3.3). "Optional learned recall compression" now states three rules for the
generic-scorer path. Speaker-label propagation (Ruling S-78): Swift `compress` keeps a
turn's label words with each kept word, as Rust already did, so Swift output changes to
Rust's on dialogue input. Score ties (K-610, Ruling S-80): Rust ranks `-0.0` equal to `0.0`
with source-order ties, as Swift does, so Rust output changes for tied scores of `-0.0` and
`0.0`. Fallback reason (K-610, Ruling R-282): both ports give `learned provider failed:
<detail>` when the scorer's score or LLMLingua scoring fails or a native projection fails,
so Rust output changes for its reason strings. `budget tokenizer unavailable: <detail>` and
the coverage and identity fallbacks keep their own text. Known gaps G-18 and G-19 are
removed from § 10 and INTERFACE § 17. The shared vector file
`Tests/ContextDistillLibTests/Vectors/learned-compression-labels.json` is added. No
signature change; 3.1.0 history lines corrected for the rulings (K-624).

### 3.1.0 — 2026-10-24

MINOR: a new requirement, with no signature change and no consumer action (VERSIONING.md §
1.2 and § 3.3, "adds new requirements that do not invalidate existing ones"). The join of
learned-compression output is stated for both ports in "Optional learned recall
compression": adjacent kept words keep the source text between them; non-adjacent kept words
are separated by `" … "`, or by `"\n…\n"` when the source gap between them contains a
newline (U+000A); the text before the first and after the last kept word is dropped. Ruling
S-77 made the Rust join the contract, and Swift `compress` now produces it. Swift output
changes on the generic-scorer path for adjacent kept words whose source gap is not one
space, and for non-adjacent gaps that contain a newline. Native LLMLingua output is
unchanged. Known gap G-17 is removed from § 10. New Known gaps G-18 (speaker-label
propagation, Rust only) and G-19 (tie order of -0.0 and 0.0, and fallback reason strings)
are added to § 10 and INTERFACE § 17; both are stated in full in § 10 and were ruled
afterwards: G-18 by S-78 (the SPEC speaker-prefix priority is the contract; Swift follows
Rust), and G-19 by S-80 (ties follow Swift) and R-282 (fixed reason prefix `learned provider
failed: <detail>`). Both are closed in 3.2.0.

### 3.0.0 — 2026-10-24

MAJOR: every consumer of the complete reducer, the distiller constructor and learned compression must change its calls. The complete reducer takes the reference-expansion limits from its caller (`ReferenceExpansionLimits`, Swift and Rust) and no longer reads the product settings from disk. `ContextDistiller` is constructed with those limits. `LearnedEvidenceCompressor.compress` (Swift) takes the caller's `now` and sets every score deadline to `now` plus a 30-second allowance; Rust `compress` takes `now_millis` (Unix epoch milliseconds) and does the same. Known gaps G-5 and G-6 are closed and removed from § 10. §§ 3, 4 (I-1), 5.1 and the optional learned compression section state the caller-supplied inputs. For equal limits and time, output is unchanged. The class is MAJOR (VERSIONING §1: every consumer has to change its calls; §3: a documented requirement is redefined). INTERFACE 3.0.0 is paired.

### 2.0.0 — 2026-10-24

MAJOR. Two public Rust functions, `ascii_word_char` and `ascii_word_boundary_at`, are removed. They were listed in § 10 (G-9) before 1.5.4. Neither had a caller in either port. The class is MAJOR because a documented public function was removed (VERSIONING § 1.1 and § 3.3). Having no caller does not change the class (settled S-64).

The rest of the 1.5.4 content ships as part of this release, unchanged: G-16 is closed in both ports, the `\w` and `\d` classes are frozen at Unicode 17.0, and the intent scanners match Unicode Nd digits.

New Known gap G-17 (§ 10, INTERFACE § 17): learned-evidence compression joins kept words differently in the two ports. Both joins are stated in the § 10 row. Ruling S-77 later made the Rust join the contract.

### 1.5.4 — 2026-10-24

G-16 is closed. Both ports follow the Python oracle's whitespace, line-splitting and case-folding operation at each site: `str.strip()` for trims, `casefold()` and `re.IGNORECASE` matching where the oracle uses them, `splitlines()` in shape classification and peer-attributed prose rendering (physical lines, speaker turns and line spans stay `\n`-only as in the oracle), and Unicode `\b` and `\d` in the shape classifier and list markers. The word class `\w` is the Python word class (L*, Nd, Nl, No, `_`) and `\d` is Nd, both frozen at Unicode 17.0 in both ports. The shared vectors `g16-oracle-parity.json` gate every code point's word and digit membership, including negatives, and word-boundary suffixes after dates, numbers and emails. Every caller of `isPythonWordChar` / `py_word_char` and `pyIsDigit` / `py_digit` uses these frozen classes, so the intent scanners' `NUMBER_RE`, `DATE_RE`, `INLINE_NUMBERED_RE`, the `EMBEDDED_USER_FACT_RE` timestamp and the numeric part of `QUANTITY_VALUE_RE` now match Unicode Nd digits as the oracle's `\d` does; explicit `[0-9]` classes stay ASCII. The scanner change is gated by the 410-case shared section `scanner_unicode_digits` in `g16-oracle-parity.json`. G-9 no longer lists `ascii_word_char` and `ascii_word_boundary_at`, which are removed from the Rust port (no callers). G-8 no longer lists `py_digit` as ASCII-only: it is the Unicode Nd set, as Swift `pyIsDigit` is. Re-dumped at the final code, the 502-original / 15,186-line bed shows no changed shape classification, label set, atom count or line classification in either port, and the ports agree; the full-row, scanner and selection oracle-conformance suites pass in both ports. This entry removed public Rust surface (`ascii_word_char`, `ascii_word_boundary_at`), which is classed MAJOR in 2.0.0 above.

### 1.5.3 — 2026-10-24

The selection loop in both ports keeps a running maximum overlap per candidate and counts the overlap union without allocating a set; action stems are built once. Performance fix only: no contract change, output and tie order unchanged.

### 1.5.2 — 2026-10-19

The Python whitespace set (U+001C to U+001F included), the Swift blank-line checks,
the Swift scanner word boundaries and the table-separator, inline-numbered and
turn-filler scanners now match the oracle in both ports. New Known gap G-16 lists
the whitespace, line-splitting and case-folding sites that still differ.

### 1.5.1 — 2026-10-18

No contract change; the version follows INTERFACE 1.5.1.

### 1.5.0 — 2026-10-14

One contract for both ports. Where Swift and Rust differ, the contract states the
single behaviour and the difference moves to the new § 10 Known gaps (G-1 to
G-15) as a code defect: atomization counts (I-6, now also in C-1), converter
ruleset accessor, recall query, clause protection, settings file I/O, wall clock,
unknown scanner name, character classes, public surfaces, match-group indexing,
trailer group trimming, v23.2 selection split, word-heuristic rules, native-path
query protection and error types. § 5.1 states the matching technique is not
contract; § 6 states the invalid budget once and requires structured errors. SPEC and INTERFACE share
the kit version.

### 1.4.0 — 2026-10-14

Synced with the code. § 3 names the product-identity settings dependency and the
consumers found by import. Optional learned compression describes the Rust-only
recall-query protection as the code applies it. Changelog entries ordered newest first.

### 1.3.3 — 2026-09-28

Removed links to private lab records and lab/test commentary; the contract text is unchanged.

### 1.3.2 — 2026-09-25

Specify native LLMLingua protected word selection, exact budget accounting and
fast-tokenizer rendering separately from the legacy generic scorer.

### 1.3.1 — 2026-09-25

Restore whole-document v23.2 recall with unchanged selection. Replace byte and
work ceilings with a measured 1,500-atom structural admission gate; remove
recursive chunking and the obsolete max_source_bytes setting. Above the gate,
return exact original content with count/limit and unsafe-to-distill metadata.

### 1.3.0 — 2026-09-23

Optional learned recall compression contract.

### 1.2.0 (2026-09-15)

Bound repeated-text expansion by shared byte and ratio settings. Limit failures
preserve the encoded input and carry a structured cross-port error.

### 1.1.0 (2026-09-15)

Add I-6: live reads distill under source-byte, atom and selector-work ceilings
and fall back to the complete source. Paired with INTERFACE 1.1.0.

### 1.0.0 (2026-09-08)

Replace pre-release intent-only contract with native complete-form-v6 and separate
ordering/Skim. Document v22/core-first retirement, actual offsets, fallback,
parser bounds and caller seams.

### 0.2.1 (2026-09-06)

Corrected the library consumer from ingestion to inline hydration.

### v0.2 (2026-09-02)

Added v23.2 attributed converter and rendering metadata.

### v0.1 (2026-09-02)

Initial intent-span specification.

## 3.2.3 -- 2026-11-11

- 2026-11-11 — agent-a7bc0b38189c7e60f (R-349, rule 11, S-456): ContextDistillLib moves its seven Swift whole-bed conformance tests and their helpers to the validation target (ContextDistillLibValidationTests, sharing the unit Vectors by symlink) and retires the 37 slow: comments; test code unchanged.

## 3.2.4 -- 2026-11-11

- 2026-11-11 — agent-ac5b91b40c6da03e8 (no K or R id): the seven Rust whole-bed conformance twins move to the validation program (tests/validation, test = false in the unit run); the Rust slow: tags are retired; validation doc lines in both ports; AGENTS.md and the INTERFACE name the validation program.

## 3.2.5 -- 2026-11-13

- 2026-11-12 — agent-a31f801ec15acdb4d (S-508): the ContextDistillLib digest, token-estimate and trailer-split oracle tests move to the validation group in both ports, with bodies unchanged; trailer_search_linear splits into clock-free unit outcomes and per-port 2 s validation timing; Swift gains literal unit twins of digest.rs; the INTERFACE and AGENTS name the validation group; test-only, no product code.

## 3.2.6 -- 2026-12-09

- uoxsvsuysvrwuvwvnwpqtkoyuntoxqqp: land uoxsvsuysvrwuvwvnwpqtkoyuntoxqqp (zone/ContextDistillLib)
