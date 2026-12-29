# ARIALEXICONLIB changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from ARIALEXICONLIB_INTERFACE.md on 2026-11-11

### 1.1.6 -- 2026-11-09
Patch: acceptance row order stated (membership is the contract) and test commands in the zone form. No contract change.

### 1.1.5 -- 2026-11-08
Patch: test descriptions corrected. No signature changed.

### 1.1.4 -- 2026-10-24
Version set to the kit's one number, shared with ARIALEXICONLIB_SPEC.md 1.1.4 (settled S-18). § 4 reads "no failable domain operations" and names the one failure, decoding a string that names no case. No signature changed.

### 1.1.3 -- 2026-10-14
Version set to the kit's one number, shared with ARIALEXICONLIB_SPEC.md (ruling R-2, 2026-10-14): the higher of SPEC 1.1.3 and INTERFACE 1.0.3. No content change.

### 1.0.3 -- 2026-10-14
Brought in line with the code (lane ruling 2026-10-14). Front-matter purpose cites C-1…C-6. § 5 gives the two `make test-one` commands in place of the bare toolchain commands and the toolchain note, and describes the Swift suites (30 tests in five) and the Rust tests (19). § 6 names AriaMcpKit. § 7 states that neither port leads (SPEC I-4) and the matrix is re-verified against both ports. § 2 `Adjective` cross-reference corrected from SPEC § 8 (which does not exist) to SPEC § 2. No signature changed: § 2, § 3 and § 8 were checked against both ports and match.

### 1.0.2 -- 2026-07-16
§ 5 Rust test description corrected: the claim "serde round-trip checks for all five enums" overstated coverage. Full round-trip tests exist for `Noun` and `Verb` only; `Flow` and `NounRole` have one-value spot checks; `Adjective` has wire-string match tests but no deserialization round-trip.

### 1.0.1 -- 2026-06-15
Renamed `§ 8 — Swift/Rust symbol map` to `§ 8 — Swift/Rust Concordance` so the concordance audit detects the section. No content changed.

### 1.0.0 -- 2026-06-14
Established under VERSIONING.md: version number removed from the filename; front matter normalized; baselined at 1.0.0.

## Earlier entries, moved from ARIALEXICONLIB_SPEC.md on 2026-11-11

### 1.1.6 -- 2026-11-09
Patch: test commands in the zone form. No contract change.

### 1.1.5 -- 2026-11-08
Corrected the wire-string test coverage description. No contract change.

### 1.1.4 -- 2026-10-24
Wording only (settled S-18). Purpose: "no behavior" reads "no behavior of its own beyond pure lookups over them" (I-5 already says every member is a value type or pure function). § 6: "no failable operations" reads "no failable domain operations" and names the one failure, decoding a string that names no case. No contract change.

### 1.1.3 -- 2026-10-14

Brought in line with the code (lane ruling 2026-10-14). § 1 and § 3 name the real consumers from the manifests (GeniusLocusKit, AriaMcpKit, `apps/mootx01`, `apps/moot-mgr`); LocusKit is no longer listed as a package dependency, and its ownership of the adjective values (§ 2) is kept. § 3 records that the GeniusLocusKit Rust port keeps its own copy of the vocabulary. § 3 "Depends on" states the Rust `serde` dependency. C-5 adds what gates it today. Front-matter cross-references are relative names. § 1 separates the consumers that import these types (GeniusLocusKit's Swift port, `moot-mgr`) from those that only declare the dependency (AriaMcpKit, `mootx01`), and the § 3 diagram edge reads "depended on by". No contract change.

### 1.1.2 -- 2026-08-26

Hedging-vocabulary sweep (Bob ruling 2026-08-25): normative prose now states facts as facts. No contract change.

### 1.1.1 -- 2026-07-16
B-2 role-partition: corrected `KGFact` typo to `kgFact` (wire-string/Swift-case spelling; Rust variant is `KgFact`). Neither port spells the variant `KGFact`. Aligns B-2 with C-3 which already used `kgFact`.

### 1.1.0 -- 2026-07-16
C-3 acceptance matrix corrected to match both shipped legs: proposal accepts `propose` and association accepts `associate` (each shape accepts the substrate-driven verb that produces it). Added C-6 wire-string identity (Swift Codable raw values ≡ Rust serde camelCase / `as_str()`).

### 1.0.0 -- 2026-06-14
Established under VERSIONING.md: version number removed from the filename; front matter normalized; baselined at 1.0.0.

## 1.2.0 -- 2026-11-11

- 2026-11-11 — agent-ad3c129ce87675119 (R-351 lexicon-trust-ambient, I-6, C-7): AriaLexiconLib names the seven trust values in both ports (TrustValue, raw tiers 0 to 6 as LocusKit's Trust), with SPEC, INTERFACE and lane guide updated; names only, no raw decode.
