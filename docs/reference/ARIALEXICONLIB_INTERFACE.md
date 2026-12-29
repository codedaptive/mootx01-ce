---
status: active
authors: MOOTx01 maintainers
date: 2026-11-11
version: 1.2.0
description: Public API surface for AriaLexiconLib in both the Swift and Rust ports.
spec_type: kit
package: AriaLexiconLib
languages: [swift, rust]
relates_to:
  - ARIALEXICONLIB_SPEC.md  (the contract this interface implements)
purpose: |
  Public API surface of AriaLexiconLib: the noun, verb, adjective,
  trust value (TrustValue) and flow enumerations, the verb-noun
  acceptance matrix, and the grammar constant: in both the Swift and
  Rust ports. The companion SPEC document carries the behavioral
  contracts (invariants I-1…I-6, conformance C-1…C-7) these signatures
  satisfy.
---

# AriaLexiconLib Interface

## § 1: Package layout

**Swift:** `packages/libs/AriaLexiconLib/`

- `Sources/AriaLexiconLib/`: public API (Noun, Verb, Adjective,
  TrustValue, Flow, NounRole, Acceptance, the `AriaLexiconLib` grammar
  namespace)
- `Tests/AriaLexiconLibTests/`: conformance tests
- `Package.swift`: manifest (module + product name `AriaLexiconLib`)

**Rust:** `packages/libs/AriaLexiconLib/rust/`

- `src/lib.rs`: public API (crate `aria_lexicon_lib`)
- `src/lib.rs` `#[cfg(test)] mod tests`: conformance tests
- `Cargo.toml`: manifest (crate `aria-lexicon-lib`)

Naming differs by port convention: Swift `Verb.capture`, Rust
`Verb::Capture`; Swift `CaseIterable.allCases`, Rust `Verb::ALL`. The
case *set* and order are identical (SPEC § 7, C-5). On the wire both
ports emit the same camelCase strings: Swift through `Codable` on the
`String` raw values, Rust through serde (`rename_all = "camelCase"`)
and the `as_str()` accessors (SPEC § 7, C-6).

## § 2: Public types

### `Noun`

The eight storage shapes the substrate persists. `Drawer` is the one
noun of the language; the rest carry a `role` relative to it
(SPEC § 5, B-2).

**Swift:**

```swift
public enum Noun: String, CaseIterable, Sendable, Codable {
    case drawer, tunnel, kgFact, vector, diaryEntry, proposal, association, learnedReference

    /// The one noun of the language.
    public static let primary: Noun  // == .drawer

    /// How this shape relates to the drawer.
    public var role: NounRole { get }
}
```

**Rust:**

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Noun { Drawer, Tunnel, KgFact, Vector, DiaryEntry, Proposal, Association, LearnedReference }

impl Noun {
    pub const ALL: [Noun; 8];        // declaration order
    pub const PRIMARY: Noun;         // == Noun::Drawer
    pub fn as_str(self) -> &'static str;  // wire string == Swift rawValue
    pub fn role(self) -> NounRole;
}
```

### `NounRole`

A storage shape's relationship to the drawer.

**Swift:**

```swift
public enum NounRole: String, CaseIterable, Sendable, Codable {
    case primary   // the drawer itself
    case rung      // a representation of the drawer's content
    case structure // an edge or event about drawers
    case product   // what a verb leaves behind
}
```

**Rust:**

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum NounRole { Primary, Rung, Structure, Product }
```

### `Verb`

The nine actions, fixed at nine (SPEC § 4, I-1).

**Swift:**

```swift
public enum Verb: String, CaseIterable, Sendable, Codable {
    case capture, reanchor, mutate, withdraw, expunge, recall, propose, associate, learn

    /// Who initiates the verb.
    public var flow: Flow { get }
}
```

**Rust:**

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Verb { Capture, Reanchor, Mutate, Withdraw, Expunge, Recall, Propose, Associate, Learn }

impl Verb {
    pub const ALL: [Verb; 9];     // declaration order
    pub fn as_str(self) -> &'static str;  // wire string == Swift rawValue
    pub fn flow(self) -> Flow;
}
```

### `Flow`

Who initiates a verb (SPEC § 5, B-3).

**Swift:**

```swift
public enum Flow: String, CaseIterable, Sendable, Codable {
    case callerDriven    // invoked synchronously by the application
    case substrateDriven // emitted by the Brain layer's standing signals
    case groundingDriven // brings authoritative external reference in
}
```

**Rust:**

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Flow { CallerDriven, SubstrateDriven, GroundingDriven }
```

### `Adjective`

The four cross-noun adjective categories, fixed at four (SPEC § 4,
I-2). This type names the categories. The trust category's values are
`TrustValue`; the values of the other three are a LocusKit
bitmap-layout concern (SPEC § 2).

**Swift:**

```swift
public enum Adjective: String, CaseIterable, Sendable, Codable {
    case state          // epistemic timeline position
    case trust          // how the content was established
    case sensitivity    // how exposed the content may be
    case exportability  // whether content may leave the perimeter
}
```

**Rust:**

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Adjective { State, Trust, Sensitivity, Exportability }

impl Adjective {
    pub const ALL: [Adjective; 4];
    pub fn as_str(self) -> &'static str;  // wire string == Swift rawValue
}
```

### `TrustValue`

The seven named values of the trust category, in declaration order, each
with its LocusKit raw tier (SPEC § 4, I-6): verbatim 0, observed 1,
imported 2, canonical 3, derived 4, proposed 5, ambient 6. Names only:
neither port decodes a raw tier or orders the values. An undeclared raw
tier names no value here; LocusKit's `Trust` decode owns that mapping.
Swift `rawValue` is the wire string, not the tier (unlike LocusKit's
Int-backed `Trust`); the tier is `bitmapRaw`.

**Swift:**

```swift
public enum TrustValue: String, CaseIterable, Sendable, Codable {
    case verbatim, observed, imported, canonical, derived, proposed, ambient

    /// The LocusKit raw tier (0 to 6).
    public var bitmapRaw: Int { get }
}
```

**Rust:**

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TrustValue { Verbatim, Observed, Imported, Canonical, Derived, Proposed, Ambient }

impl TrustValue {
    pub const ALL: [TrustValue; 7];       // declaration order
    pub fn as_str(self) -> &'static str;  // wire string == Swift rawValue
    pub fn bitmap_raw(self) -> i64;       // the LocusKit raw tier (0 to 6)
}
```

### `AriaLexiconLib` (Swift) / `GRAMMAR` (Rust)

The grammar contract string (SPEC § 1).

**Swift:**

```swift
public enum AriaLexiconLib {
    /// "Every call is one verb applied to a noun, optionally constrained by adjectives."
    public static let grammar: String
}
```

**Rust:**

```rust
pub const GRAMMAR: &str;
```

## § 3: Public functions

### `Acceptance` (Swift) / `accepted_verbs` + `accepts` (Rust)

The verb-noun acceptance matrix (SPEC § 5 B-1, § 7 C-3). Total over
`Noun`; `Vector` accepts the empty set.

**Swift:**

```swift
public enum Acceptance {
    /// The verbs a shape accepts.
    public static func verbs(for noun: Noun) -> Set<Verb>

    /// Whether a shape accepts a verb.
    public static func accepts(_ noun: Noun, _ verb: Verb) -> Bool
}
```

**Rust:**

```rust
/// The verbs a shape accepts, in matrix row order; membership, not order, is the contract.
pub fn accepted_verbs(noun: Noun) -> Vec<Verb>;

/// Whether a shape accepts a verb.
pub fn accepts(noun: Noun, verb: Verb) -> bool;
```

Note the return-type difference: Swift returns an unordered `Set<Verb>`;
Rust returns a `Vec<Verb>` in matrix row order, with producing verbs first.
The *membership* is identical across ports (C-3) and is the contract;
Rust's matrix test also pins its row order.

## § 4: Errors

Not applicable. AriaLexiconLib exposes no failable domain operations:
there is no error enum in either port. The only failure is decoding a
string that names no case (Swift `init?(rawValue:)` and `Codable`, Rust
serde), which belongs to the codec and the consumer. See SPEC § 6.

## § 5: Conformance test entry points

Both ports run through `make` from the repository root.

**Swift:**

```
make test-one DIR=packages/libs/AriaLexiconLib
```

(Swift Testing, 32 tests in six suites: `Noun`, `Verb`, `Adjective`,
`TrustValue`, `Acceptance matrix`, and the cross-cutting
`AriaLexiconLibTests`. They
cover counts and declaration order, the primary noun, the role and flow
partitions, the full acceptance matrix, `accepts` as exact membership
over every pair, verb applicability, and raw-value identity and round-trip
for `Noun`, `Verb` and `Adjective`. The `TrustValue` suite pins the count
of seven, the declaration order, the raw tiers against LocusKit, the JSON
wire strings and their round trip, and that an undeclared name does not
decode. The cross-cutting suite holds the exact grammar string. JSON
`Codable` wire strings are pinned and round-tripped for all six enums.)

**Rust:**

```
make test-one DIR=packages/libs/AriaLexiconLib/rust
```

(26 tests in `src/lib.rs` under `#[cfg(test)] mod tests`: verb count,
adjective count, primary noun, role partition, flow partition,
acceptance matrix, `accepts` as exact membership over every pair,
applicability, the exact grammar string, `as_str()` wire conformance
for every noun/verb/adjective variant, serde wire strings pinned
and round-tripped for all five other enums, and five `TrustValue` tests:
the count of seven, the declaration order, the raw tiers against LocusKit,
the wire strings (`as_str()` and serde) and their round trip, and that an
undeclared name does not decode.)

## § 6: Examples

```swift
import AriaLexiconLib

// Project the legal (noun, verb) surface — the same enumeration
// AriaMcpKit uses to build its tool list.
for noun in Noun.allCases {
    for verb in Verb.allCases where Acceptance.accepts(noun, verb) {
        print("\(noun.rawValue) accepts \(verb.rawValue)")
    }
}

// Filter to caller-driven verbs.
let caller = Verb.allCases.filter { $0.flow == .callerDriven }
```

## § 7: Concordance: Acceptance matrix membership

The verb-noun acceptance matrix is pure vocabulary with zero platform
binding. The membership must be identical between the Swift and Rust
ports (SPEC § 7, C-3). Neither port leads (SPEC § 4, I-4): Swift
`Acceptance.verbs(for:)` and Rust `accepted_verbs` must return the same
verb membership for every noun.

Canonical matrix (verified 2026-10-14 against both ports):

| Noun | Accepted verbs |
|---|---|
| `Drawer` | capture, reanchor, mutate, withdraw, expunge, recall |
| `Tunnel` | capture, mutate, withdraw, expunge, recall |
| `KgFact` | mutate, withdraw, expunge, recall |
| `Vector` | *(empty: substrate-managed, not directly verb-addressable)* |
| `DiaryEntry` | recall |
| `Proposal` | **propose**, mutate, withdraw, expunge, recall |
| `Association` | **associate**, mutate, expunge, recall |
| `LearnedReference` | learn, mutate, withdraw, expunge, recall |

The `Proposal` row accepts `propose` because the substrate-driven `propose`
verb is what creates a Proposal: the shape must accept the verb that
produces it. The `Association` row accepts `associate` for the same reason:
the substrate-driven `associate` verb accumulates connective weight into an
Association.

Conformance gate note: the Rust `acceptance_matrix` test pins the full
verb set for every noun-row including `Propose` and `Associate`. Any
regression in these rows will cause the test to fail immediately.

## § 8: Swift/Rust Concordance

One row per public concept. AriaLexiconLib is pure vocabulary with zero
platform binding, so the content is identical across ports: same case sets,
same role/flow partitions, same acceptance matrix.

Two concepts differ in *shape* by language idiom, not in content:

- Swift uses a caseless `enum` as a namespace for static members
  (`Acceptance`, `AriaLexiconLib`); Rust has no caseless-enum-namespace idiom,
  so the same surface is reified as free functions (`accepted_verbs`/`accepts`)
  and a module-level `const` (`GRAMMAR`). The contract (the matrix membership
  and the grammar sentence) is byte-for-byte identical and conformance-gated.
- Swift enum case spelling is camelCase raw-value-backed (`kgFact`,
  `learnedReference`, `callerDriven`); Rust uses PascalCase variants
  (`KgFact`, `LearnedReference`, `CallerDriven`). Idiomatic per-language
  casing of the same case set.

| Concept | Swift symbol | Rust symbol | Shape rule | Conformance binding |
|---|---|---|---|---|
| Storage shape (the 8 nouns) | `Noun` enum | `Noun` enum | identical case set; Swift camelCase raw values / Rust PascalCase variants (idiom) | eight storage shapes, drawer first; non-drawer shapes have roles |
| Noun-to-drawer relationship | `NounRole` enum | `NounRole` enum | identical case set (primary/rung/structure/product) | four roles partition the eight shapes 1/2/3/2 |
| Primary noun marker + role map | `Noun.primary` / `Noun.role` | `Noun::PRIMARY` / `Noun::role` | Swift static `let` + computed property / Rust associated `const` + method (idiom) | drawer is the one noun |
| Action vocabulary (the 9 verbs) | `Verb` enum | `Verb` enum | identical case set; Swift camelCase / Rust PascalCase (idiom) | nine verbs in canonical declaration order |
| Verb initiator class | `Flow` enum | `Flow` enum | identical case set (callerDriven/substrateDriven/groundingDriven) | three flows partition the nine verbs 6/2/1 |
| Flow map per verb | `Verb.flow` | `Verb::flow` | Swift computed property / Rust method (idiom) | verb flows partition |
| Adjective categories (the 4) | `Adjective` enum | `Adjective` enum | identical case set (state/trust/sensitivity/exportability) | category count fixed at four (I-2); four categories are state/trust/sensitivity/exportability |
| Trust category values (the 7) | `TrustValue` enum, `bitmapRaw` | `TrustValue` enum, `TrustValue::ALL`, `bitmap_raw()` | identical case set and order (verbatim/observed/imported/canonical/derived/proposed/ambient); Swift `rawValue` is the wire string, not the tier (unlike LocusKit's Int-backed `Trust`), and the tier is `bitmapRaw` / Rust `bitmap_raw()` | seven values, raw tiers 0 to 6 equal to LocusKit's `Trust` (I-6, C-7); names only, no decode from a raw tier |
| The grammar sentence | `AriaLexiconLib.grammar` | `GRAMMAR` const | Swift caseless-enum namespace static `let` / Rust module-level `const`: content identical | exact grammar sentence pinned in both ports |
| Verb-noun acceptance matrix | `Acceptance` enum: `verbs(for:)` / `accepts(_:_:)` | free fns `accepted_verbs` / `accepts` | Swift caseless-enum namespace with statics / Rust free functions; Swift returns `Set<Verb>` (unordered) / Rust returns ordered `Vec<Verb>`: membership is the contract, not order | acceptance matrix matches spec; accepts agrees with membership everywhere (conformance gate, C-3) |
| Wire strings | `rawValue` + `Codable` synthesis | `as_str()` on `Noun`/`Verb`/`Adjective`/`TrustValue` + serde `rename_all = "camelCase"` on all six enums | Swift raw values ARE the case names; Rust maps PascalCase variants to the same camelCase strings (idiom) | every variant's wire string byte-identical across ports (C-6; both ports pin every variant's wire string: Swift JSON encoding; Rust `as_str()` and serde output) |

Every concept is present in both ports and behavior-bound by a conformance
test; there are no platform-specific bindings in this lib.

---

*End of AriaLexiconLib Interface.*
