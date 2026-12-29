---
title: FactExtractionKit Interface
version: 21.0.0
status: active
date: 2026-12-28
description: "Implemented Swift/Rust extraction, qualification, grounding and canonical-value API. 1.35.0: FactSourceAccess.vaultClass / vault_class (renamed from lockedZone), filled from LocusKit operational bit 30. 1.35.1: the host also sets it when the drawer matches LocusKit's vault-import rule. 1.36.0: FactLevelMap, FactLevelRule, FactLevelResolution, FactQualityLevel; FactRouterGroup level rules; FactFinderPackage quality levels. 1.37.0: a FactLevelRule with an empty tB is A alone (bA == tA); FactRouterConfig refuses a template in two groups. 1.38.0: FactReceiptBypass (fact_extraction.receipt_bypass): a finder member with no receipt is admitted at its installed file bytes when on. 1.39.0: the compute ladder: FactComputeUnit, FactModelPlacement, FactModelPlacements, FactComputeLadder (both ports), Rust candle_ladder; RuntimeFailure.engineRefused retired; worker responses carry placements; fact_extraction.extractor_unit. 1.43.0: the Tiny adapter IDs per port; the public types not listed elsewhere (canonical value enums, contract kinds, chunker, grounding rejections, qualification enums, provider factories and helpers, the FactExtractionError wire code); Tiny shape groups differ by port; NuExtract 2 stated as refused by the code. 1.46.0: one behaviour for both ports; port differences listed in § Known gaps as code defects; version shared with the specification. 1.47.0: the mootai child (Swift MootAIChild, Rust mootai_child), one supervised child for every fact-extraction and classifier model, wired in beside the worker clients; the wire decode maps waiting and modelOff to unavailable. 1.47.1: version shared with the spec; no API change. 1.47.2: version shared with the spec; no API change. 1.47.3: version shared with the spec; no API change. 2.0.0: version shared with the spec; the mootai child admits a judge from its own package; load_engine and tiny_answer move to mootai_wire; Swift MootAIChildLimits fields are let; Rust MootAIChildLimits fields are private, read through accessors. 2.1.0: version shared with the spec; `FactJudgeBackendRegistry` exposes each judge's template digest per descriptor (`judgeTemplateSHA256(for:)`, `judge_template_sha256`); no other API change. 2.1.1: the Rust worker surface text states what the product does now (it routes the Tiny through the mootai child; `validate_installed_package` takes no worker); no API change. 3.0.0: removes unused serving and Rust alternate-host APIs and the Swift worker-prefix defaults; the mootai child is the product host, the Swift child engine stays, and the empty Rust inline feature selects no code. 5.0.0: removes the parent-side classifier worker host (`CoreAIClassifierWorker`, `CoreAIClassifierWorkerBackend`), the worker-process Tiny initializer (`CoreAINuExtractFactExtractor.init(workerExecutableURL:...)`), the orphan `CoreAIRunningImage` and `cancelCurrentRequest`, the Rust `executable_path` argument of `NuExtractWorkerConfig::tiny_v1_5` (now four arguments) and the empty Rust `inline` feature; the mootai child is the only product host. 5.0.1: corrects the integration wording with the specification; no API or behaviour change. 5.0.2: the finder factories type their own tokenizer, manifest, template-library, vocabulary and file-coverage failures as assetMismatch (R-169); the shared CoreAIModelLoad loader's missing-file unavailableBackend and the manager's untyped-load catch-all are unchanged; no signature change. 6.0.0: GLiClass member manifests carry a required class_token_pooling, `first` or `average` (schema_version 2, R-174). Swift adds GliclassClassTokenPooling, GliclassMemberManifest.classTokenPooling and GliclassRuntimeShape.classTokenPooling, and a four-argument GliclassRuntimeShape initializer with no default that replaces the three-argument one; pinnedClassifier keeps average and retains Swift's averaged pinned scores. Rust adds ClassTokenPooling, class_token_pooling on GliclassRuntimeShape and GliclassMemberManifest, and label_pool; PINNED_CLASSIFIER takes Average. Both ports explicitly pin average; Swift reads no pooling field from config.json, and Rust keeps the pin when config.json omits class_token_pooling or sets it null and refuses a pinned config.json stating any other mode. The multilingual encoders retain their average requirement. MAJOR. 7.0.0: the public Rust `gliclass_runtime::label_window` loses its `extract_text_features` parameter; both ports end a ModernBERT last label's span at the window's end and take the text features from position 0 (R-223 item 2); a ModernBERT `config.json` that sets `extract_text_features` true is refused as an unsupported package (R-223; R-225 limits the refusal to the ModernBERT family, and the multilingual encoders still require the flag true); MAJOR, because a public parameter is removed and a package that loaded before is refused. 8.0.0: version shared with the specification (ruling S-196); the mootai child's kill phase has a 5 s reap deadline (Swift: from the SIGKILL, sent as the kill phase begins, after up to 1 s for a pipe-ended death; Rust: from the end of the kill phase's first look, since Rust signals only after a reap poll reads the child still running and sends none after a poll error other than ECHILD) that bounds a start's wait, not the reap (an unreaped child stays pending and is reaped in the background), and a start that finds the child in its kill phase still unreaped past it fails with a new typed error, launching no child and leaving the stop pending (Swift adds `MootAIFailure`, with `previousChildNotExited(processID:waitedSeconds:)`; Rust `MootAIFailure` gains the variant `PreviousChildNotExited { process_id, waited_seconds }`); the public Rust `MootAIFailure` is exhaustive and loses its `Eq` derive (its `f64` field has none), so an exhaustive `match` on it and any code that requires `Eq` on it stop compiling; MAJOR, because existing Rust consumer code must change. 8.0.3: Swift MootAIChild uses a serial executor for stop waits; Rust uses a stop thread or nonblocking fallback polls; documents the executor in the code; no signature or caller change; deadlines, stop order and errors unchanged."
implementation_status: implemented_unqualified
authors: MOOTx01 maintainers
languages: [swift, rust]
spec_type: kit
---

# FactExtractionKit interface

This is the implemented API paired with the [specification](FACTEXTRACTIONKIT_SPEC.md).
Swift field names below correspond to Rust snake_case fields. Wire keys are defined
by each type's coding contract; callers must not infer them from spelling rules.

## Values

The existing `FactExtractionRequest`, `FactExtractionResponse`, `FactCandidate`,
`GroundedFactCandidate`, `FactSourceSpan`, `FactGroundingReport` and
`FactExtractorModelSpec` remain available. Shaped extraction is additive.

| Implemented value | Content |
|---|---|
| `FactShape` / `FactShapeCatalog` | Shape ID, criterion, predicates, question operations and benchmark families; catalog ID/version/digest and lookups |
| `FactSourceRevision` | estateID, sourceID, contentDigest, contextRevision |
| `FactWorkBudget` | maximumInputTokens, maximumChunks, maximumFacts, optional deadlineUnixMilliseconds |
| `ShapedFactRequest` | request, sourceRevision, catalogID, shapeIDs, languageHint, attribution, sourceContext, workBudget; `sourceAccess` (1.32.0, not encoded, default `localOnly`) |
| `FactShapeCapability` | shapeIDs, languages, textOnly, maximumInputTokens, supportedAssertionKinds, templateAdapterID |
| `FactShapeCoverage` | requestedShapeIDs, coveredSpansByShape, unsupportedShapeIDs, unattemptedShapeIDs, complete |
| `ShapedFactCandidate` | Original candidate plus required canonicalValue; `judgeSource` (1.32.0, `local` / `jev`, encoded only when `jev`, an absent key reads `local`) |
| `ShapedFactResult` | response, canonicalCandidates, coverage, rejectedReasons, outcome, optional stopReason |
| `FactQualificationRequest` | source, packageID, providerRecipeID, taskRecipeID, catalogVersion, catalogDigest; derived labels and inputIdentity |
| `FactQualificationResult` | inputIdentity, packageID, providerRecipeID, catalogID/version/digest, scores, coveredSpans, truncated |
| `FactQualificationPolicy` | mode, profileID, qualifiedForFiltering, languages, positiveThreshold, negativeThreshold |
| `FactQualificationPlan` | disposition, optional extractionRequest, coverageComplete, optional qualificationResult, policyProfileID, optional reason |

`FactQualificationScore` pairs shape ID and score. The classifier result does not
contain policy thresholds, policy profile or final routing decisions: these belong
to the policy and plan. Identity binds context as well as content and recipes.

## Operations and adapters

| Swift | Rust | Contract |
|---|---|---|
| `FactExtractor.extract(_:)` | `FactExtractor::extract` | Existing source extraction |
| Conformance to `ShapedFactExtractor` | `FactExtractor::as_shaped` | Discover additive shaped support; Rust defaults to `None` |
| `ShapedFactExtractor.shapeCapabilities()` | `shape_capabilities` | Metadata, without inference |
| `ShapedFactExtractor.extractShaped(_:)` | `extract_shaped` | Bounded shaped result |
| `ShapedFactExtractor.prefetch(_:)` / `endPrefetch()` | `prefetch(requests, cancellation)` / `end_prefetch` | A batch's requests, stage by stage, before they are extracted; defaults do nothing (1.17.0). A cancelled batch stops before the next request's stage: Swift reads `Task.isCancelled`, Rust the batch's `FactBatchCancellation` (1.20.0) |
| `FactQualifier.qualify(_:)` | `qualify` | Identity-bound classifier scores and coverage |
| `FactQualificationRouter.plan(request:result:policy:)` | `FactQualificationRouter::plan` | Validate qualification and select extraction/fallback |
| `FactGroundingValidator.validate` | `FactGroundingValidator::validate` | Ground response against request and original source |
| `CanonicalFactNormalizer.normalize(_:)` | `CanonicalFactNormalizer::normalize` | Validate and normalize canonical input |

There is no public `validateShaped` / `validate_shaped` operation. Shaped provider
adapters compose grounding and normalization and return explicit rejection/coverage.
Native template syntax is confined to providers: `TinyFactTemplateAdapter` and
`NuExtract2FactTemplateAdapter`; both expose pure rendering and shaped extraction.
`RuntimeFactExtractor.defaultDeadlineSeconds(outputLimit:) -> TimeInterval` /
`RuntimeFactExtractor::default_deadline_millis(output_limit: usize) -> i64` (1.19.2): a request's deadline when its
work budget states none, 60 s plus 100 ms per output token. `generatePrompt` / `generate_prompt` pass the deadline to the
engine in the rendered budget; the mootai client's exchange watchdog is the time left to it plus 10 s (1.20.0).
`RuntimeFactExtractor.generatePrompt` / `generate_prompt` routes rendered prompts
through `ModelRuntimeManager`. Legacy and shaped wrappers share that runtime.
These provider seams do not introduce separate public fact-search verbs.

## Canonical payload and dispositions

`CanonicalFactInput` contains candidate, polarity, modality and attribution.
`CanonicalFactValue` contains shapeID, predicateID, valueType, normalizedValue,
optional temporalPrecision, assertionKind, polarity, modality, attribution and
payloadVersion. Swift normalization returns `CanonicalFactNormalizationResult`;
Rust returns a result with `CanonicalFactRejection`. Accepted values are not a
substitute for source grounding or semantic qualification.

Assertion kinds are asserted, inferred and hypothesized. Polarity is positive,
negative or unknown; modality is factual, quoted, hypothetical or uncertain.
Date precision is day, monthDay, month or year. These are independent dimensions;
uncertainty alone does not imply inference. Storage/publication belongs to GLK and
LocusKit and preserves the original candidate beside its typed value.

`ShapedFactOutcome` contains completeWithResults, completeEmpty, partial, rejected
and unsupported. `FactExtractionOutcome` separately contains pending, partial,
completed, completedEmpty, notApplicable, needsSubdivision, rejected,
retryScheduled, blockedProvider and filteredNegative. Qualification disposition
contains shadow, positive, negative, abstained, partial and unsupported.
Runtime failure, policy-negative and successful-empty results are not interchangeable.

The active adapter IDs are Tiny's one adapter ID, the same in both ports
(`FactShapeCapability.templateAdapterID`), and `nuextract2-fact-values-v5`. The ports
advertise different Tiny IDs and both refuse a NuExtract 2 package; both are code
defects listed in § Known gaps.
The composed chain advertises `arctic-selected-tiny-v2` in both ports.
Each rendered relation requests two literal values, such as `person`/`date` or
`person`/`employer`. Tiny leaves are empty strings; NuExtract2 leaves are
`verbatim-string`. Provider-specific relation names are mapped to shared catalog
predicates. The model is not asked to emit canonical semantics or an evidence quote.

The provider's internal English clause validator accepts only recognized direct
constructions. It derives polarity from an explicit matched phrase, retains exact
source-line evidence, and preserves attribution as quoted modality. Conflicting
attribution, unsupported context/wording, unresolved scope and missing literal
values remain rejected or incomplete. This internal helper is not a new public
validation operation. Capabilities advertise asserted clauses only; the canonical
types continue to represent other assertion kinds for other providers.

NuExtract2 invalid JSON throws `FactExtractionError.malformedResponse` in Swift
and `FactExtractionError::MalformedResponse` in Rust. Generation subdivision errors
propagate as such, except in `SelectedTinyFactExtractor`, which refuses that entry
as `<template>:incomplete_output` (see Per-entry extractor). There a malformed
response, a worker protocol or transport fault, still fails the source.
`RuntimeFactExtractor.generatePrompt` reports a raw-output envelope that does not
decode as `malformedResponse` in both ports. `RuntimeFactExtractor.generatePrompt` / `generate_prompt` and `extract` throw `unavailable("model runtime: <wire name>")` for an unavailable backend, an asset mismatch, an unsupported package or a failed inference, `unavailable("runtime capacity denied")` for a refusal (an engine refusal, or a request the process budget does not admit now), and `inferenceFailed("runtime request cancelled")` for a cancellation, in both ports. The Core AI engine reports a stop
token before the JSON closes as `needsSubdivision`, as the Rust ONNX Tiny does. Zero valid candidates with rejections is not an empty success. When processing
coverage is complete, `completeWithResults` may contain nonempty
`rejectedReasons`: GLK saves the validated candidates and retains rejection
counts separately. Coverage measures processed scope, not candidate accuracy.
The earlier semantic-field readers remain compatibility paths; the renderer no
longer uses those fields. See the [specification](FACTEXTRACTIONKIT_SPEC.md) for
the narrow semantic rules and evidence limits.

## NuExtract 2 grouped native requests

The v3 adapter generates one prompt per requested catalog shape in canonical
catalog order, at most fourteen prompts. Each contains one to three related
relations; employment, occupation and skills remain together. Every prompt gets
the same complete source and context. Shape groups are not source chunks and do
not increase the request's `maximumChunks` allowance.

Groups share the request's total fact limit and deadline. All requested groups
must return before a combined result exists. Missing relations and rejected
candidates remain in that result; malformed output or exhausted work throws an
error. The adapter does not publish an earlier successful group after a later
failure. Standard JSON colon punctuation is identical across native hosts.
Both native adapters name the constraint field `personal_constraints` with a
`constraint` value. Tiny's template is identified by its adapter ID (§ Canonical payload and dispositions).
The shared narrow English validator also recognizes explicitly named event/task
subjects, explicit qualification clauses, and direct copular `other_fact` clauses.
Question, hypothetical, quotation, unresolved attribution and polarity checks
remain enforced. These rules are not general semantic entailment.

## Template library bits (1.1.0)

**Swift:**

```swift
public struct FactTemplateDefinition: Codable, Equatable, Sendable {
    public let bit: Int                      // wire key "bit"; required
    // schemaVersion, template, parent, fields, ... unchanged
}
public enum FactTemplateLibraryError: Error, Sendable, Equatable {
    case invalidLibrary(String)
    case invalidBit(template: String, bit: Int)
    case duplicateBit(bit: Int, templates: [String])
    case reassignedBit(template: String, recordedBit: Int, libraryBit: Int)
    case bitHeldByAnotherTemplate(bit: Int, recordedTemplate: String, libraryTemplate: String)
}
extension FactTemplateLibraryError: CustomStringConvertible { public var description: String }   // for the same fields, each case's text equals Rust's Display byte for byte, except a duplicateBit name whose non-ASCII scalars Swift's and Rust's Unicode tables classify differently (vector Tests/Conformance/template_library_error_text_v1.json)
public struct FactTemplateLibrary: Sendable {
    public init(directory: URL, digest: String) throws          // throws FactTemplateLibraryError
    public init(definitions: [FactTemplateDefinition], digest: String) throws
    public var templateBits: [String: Int] { get }
    public func validate(recordedBits: [String: Int]) throws    // throws FactTemplateLibraryError
}
public struct FactTemplatePayload: Codable, Equatable, Sendable {
    public let bit: Int?                     // wire key "bit"; omitted when nil
    public let confidence: Double?           // 1.9.0: wire key "confidence"; omitted when nil
    public let finderConfidence: Double?     // 1.9.0: wire key "finder_confidence"; omitted when nil
    public init(template:variant:parent:fields:conversationDate:speaker:sourceRowID:libraryDigest:bit: Int? = nil,
                confidence: Double? = nil, finderConfidence: Double? = nil)
    public func scored(confidence: Double, finderConfidence: Double) -> FactTemplatePayload
}
public protocol FactExtractor: Sendable {
    var templateLibrary: FactTemplateLibrary? { get } // default nil
}
```

**Rust:**

```rust
pub struct FactTemplateDefinition { pub bit: i64, /* unchanged fields */ }
pub enum FactTemplateLibraryError {
    InvalidLibrary(String),
    InvalidBit { template: String, bit: i64 },
    DuplicateBit { bit: i64, templates: Vec<String> },
    ReassignedBit { template: String, recorded_bit: i64, library_bit: i64 },
    BitHeldByAnotherTemplate { bit: i64, recorded_template: String, library_template: String },
}
impl FactTemplateLibrary {
    pub fn load(directory: &Path, digest: String) -> Result<Self, FactTemplateLibraryError>;
    pub fn new(definitions: Vec<FactTemplateDefinition>, digest: String) -> Result<Self, FactTemplateLibraryError>;
    pub fn template_bits(&self) -> BTreeMap<String, i64>;
    pub fn validate_recorded_bits(&self, recorded: &BTreeMap<String, i64>) -> Result<(), FactTemplateLibraryError>;
}
// PartialEq without Eq from 1.9.0 (f64 fields); CanonicalFactValue likewise.
pub struct FactTemplatePayload {
    #[serde(default, skip_serializing_if = "Option::is_none")] pub bit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub confidence: Option<f64>,
    #[serde(default, rename = "finder_confidence", skip_serializing_if = "Option::is_none")] pub finder_confidence: Option<f64>,
    /* unchanged fields */
}
pub trait FactExtractor { fn template_library(&self) -> Option<&FactTemplateLibrary> { None } }
```

`FactExtractionError` is unchanged; `layout(_:)` still reports an unknown
template or variant with `invalidRequest`.

## Template projection (1.4.0, CONTRACT C15)

**Swift:**

```swift
public struct FactTemplateProjectionRule: Codable, Equatable, Sendable {
    public struct Condition: Codable, Equatable, Sendable {
        public let field: String
        public let values: [String]            // wire key "in"
        public init(field: String, values: [String])
    }
    public struct Alternative: Codable, Equatable, Sendable {
        public let predicate: String
        public let object: String
        public let when: Condition?            // omitted when nil
        public init(predicate: String, object: String, when: Condition? = nil)
    }
    public let subject: [String]
    public let predicates: [Alternative]
    public init(subject: [String], predicates: [Alternative])
    public func project(_ fields: [String: String]) -> (subject: String, predicate: String, object: String)  // raw
}
public struct FactTemplateDefinition {
    public let projection: FactTemplateProjectionRule?   // wire key "projection"; a loaded library's are non-nil
}
public enum FactTemplateLibraryError {
    case projectionMissing(template: String)
    case projectionField(template: String, field: String)
    case projectionPredicate(template: String, predicate: String)
    case projectionGuarantee(template: String)
}
public enum FactTemplateProjection {
    public static func project(_ payload: FactTemplatePayload, library: FactTemplateLibrary) -> (subject: String, predicate: String, object: String)
    public static func canonical(payload: FactTemplatePayload, library: FactTemplateLibrary) -> CanonicalFactValue?
    public static func validate(candidate: FactCandidate, value: CanonicalFactValue, source: String, library: FactTemplateLibrary) -> Bool
}
// FactExtractionKitProviders
extension SelectorTemplatePackage {
    public static func installedLibrary(directory: URL) throws -> FactTemplateLibrary
}
```

**Rust:**

```rust
pub struct FactTemplateProjectionRule { pub subject: Vec<String>, pub predicates: Vec<FactTemplateProjectionAlternative> }
pub struct FactTemplateProjectionAlternative { pub predicate: String, pub object: String, pub when: Option<FactTemplateProjectionCondition> }
pub struct FactTemplateProjectionCondition { pub field: String, #[serde(rename = "in")] pub values: Vec<String> }
impl FactTemplateProjectionRule { pub fn project(&self, fields: &BTreeMap<String, String>) -> (String, String, String); }
pub struct FactTemplateDefinition { pub projection: Option<FactTemplateProjectionRule>, /* ... */ }
pub enum FactTemplateLibraryError {
    ProjectionMissing { template: String },
    ProjectionField { template: String, field: String },
    ProjectionPredicate { template: String, predicate: String },
    ProjectionGuarantee { template: String },
    /* ... */
}
pub fn template_projection(payload: &FactTemplatePayload, library: &FactTemplateLibrary) -> (String, String, String);
pub fn template_canonical(payload: FactTemplatePayload, library: &FactTemplateLibrary) -> Option<CanonicalFactValue>;
pub fn validate_template_candidate(candidate: &FactCandidate, value: &CanonicalFactValue, source: &str,
    library: &FactTemplateLibrary) -> bool;
// fact_extraction_kit_providers::selector_package
pub fn installed_template_library(directory: &Path) -> Result<FactTemplateLibrary, String>;
```

## Template library v4 (1.6.0, contract 2.0.0 C1, C1b, C15 v2)

A library is schema_version 2 only (the model lab's `shared/templates-v4/*.json`). The
v3 layout (schema_version 1) no longer loads.

**Swift:**

```swift
public enum FactTemplateShape: String, Codable, Equatable, Sendable {
    case factoid, fact
    public var slots: [String] { get }           // factoid: subject, value, qualifier; fact: actor, action, object, when, where, outcome
    public var requiredFields: [String] { get }  // factoid: subject, value; fact: action
}
public struct FactTemplateDefinition {
    public let shape: FactTemplateShape          // wire key "shape"; required
    public let fixed: [String: String]           // wire key "fixed"; required (may be empty)
    public let extras: [String]                  // wire key "extras"; required (may be empty)
    public let slotMap: [String: [String]]       // wire key "slot_map"; required (may be empty)
    public func convertedFields(_ stored: [String: String]) -> [String: String]?  // nil: already v4
}
public enum FactTemplateLibraryError {
    case mixedSchemaVersions(versions: [Int])
    case unsupportedSchemaVersion(template: String, version: Int)
    case shapeFields(template: String)
    case shapeRequired(template: String)
    case fixedField(template: String, field: String)
    case slotMap(template: String, slot: String)
}
extension FactTemplateLibrary { public static let schemaVersion: Int /* 2 */ }
```

**Rust:**

```rust
#[serde(rename_all = "lowercase")]
pub enum FactTemplateShape { Factoid, Fact }
impl FactTemplateShape {
    pub fn slots(&self) -> &'static [&'static str];
    pub fn required_fields(&self) -> &'static [&'static str];
}
pub struct FactTemplateDefinition {
    pub shape: FactTemplateShape,
    pub fixed: BTreeMap<String, String>,
    pub extras: Vec<String>,
    pub slot_map: BTreeMap<String, Vec<String>>,
    /* ... */
}
impl FactTemplateDefinition {
    pub fn converted_fields(&self, stored: &BTreeMap<String, String>) -> Option<BTreeMap<String, String>>;
}
pub enum FactTemplateLibraryError {
    MixedSchemaVersions { versions: Vec<i64> },             // i64, as Swift's Int
    UnsupportedSchemaVersion { template: String, version: i64 },
    ShapeFields { template: String },
    ShapeRequired { template: String },
    FixedField { template: String, field: String },
    SlotMap { template: String, slot: String },
    /* ... */
}
impl FactTemplateLibrary { pub const SCHEMA_VERSION: i64 = 2; }
// FactTemplateDefinition.schema_version and .bit are i64, as Swift's Int (1.7.0).
// serde `deserialize_with` helpers for integer fields read as Swift reads an Int (1.7.0):
pub fn integral_i64<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<i64, D::Error>;
pub fn integral_usize<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<usize, D::Error>;
```

Integer fields (`schema_version`, `bit`) decode in both ports as Swift's
`JSONDecoder` reads an `Int`: an integral number written `2.0` or `4e0` is an
integer; a non-integral number, or one outside the `i64` range, refuses the
library as `invalidLibrary` (1.7.0; shared vector
`Tests/Conformance/template_integer_fields_v1.json`).

`SelectedTinyFactExtractor.render` / `render` omit a template's `fixed`
fields from its schema; `parse` sets them. The prompt layout is otherwise
unchanged. `FactTemplateProjection.validVariant` / `valid_template_variant`
read the birthday date from `value`.

The projection rule, validation order and guard are FACTEXTRACTIONKIT_SPEC
§ Template projection.

## Arctic selector span split (1.2.0, rule v2 in 1.12.0)

```swift
// FactExtractionKitProviders
extension RuntimeArcticFactSelector {
    public static let spanRuleVersion: String   // "arctic-span-split-v2"
    public static func splitSource(text: String, maximumContentTokens: Int,
                                   tokenizer: WordPieceTokenizer) throws -> [FactTemplateSourceSpan]
}
```

```rust
// fact_extraction_kit_providers::arctic_selector
pub const SPAN_RULE_VERSION: &str = "arctic-span-split-v2";

// fact_extraction_kit_providers
impl OnnxArcticSelector {
    pub fn check_source_window(&self, text: &str) -> Result<(), FactExtractionError>;
}
```

`split(text:maximumContentTokens:)` calls `splitSource` with the selector's
own vocabulary. The Rust twin is the crate-internal `split_source`, behind
`OnnxArcticSelector`'s `split` (`FactSpanListSelector`) and `FactFinderSelector`'s
`split`; Swift's `RuntimeFactFinders.split` calls `splitSource` over the
finder package's `vocab.txt`. Both return the same scalar
spans for the same text, budget and vocabulary: from each start the longest
prefix that fits, moved back to the last newline or sentence stop whose span
also fits. The rule is in the specification section "Arctic selector span
split". The shared vector `Tests/Conformance/arctic_span_split_v2.json` pins
the rule, and both ports read it (its real-vocab cases read
`tools/encoder-models/vocab/vocab.txt`). A budget outside 1...2046, or a start
from which no prefix fits, throws `invalidRequest` in both ports.

`OnnxArcticSelector::check_source_window` returns `Ok(())` for a source of at most 512 selector
ids, `[CLS]` and `[SEP]` included; `InvalidRequest("selector source exceeds 512 tokens")` past that;
`InferenceFailed("arctic selector: …")` when the tokenizer fails. `find` runs it first; a caller outside the crate
that scores the selector itself must run it first too.

`spanRuleVersion` / `SPAN_RULE_VERSION` is part of both selected-Tiny recipes
(the extractor spec's `schemaVersion`): `arctic-selected-tiny-v2/<span
rule>/<template digest>` and `kgf-finders-selected-tiny-v2/<span
rule>/<template digest>` (Rust joins with `:`), so a span rule change
re-extracts.

## Selector and finder router (1.19.0, contract C16 v3)

```swift
// FactExtractionKit
public struct FactTemplateFinding: Equatable, Sendable {
    public let template: String; public let variant: String?; public let confidence: Double
    public init(template: String, variant: String? = nil, confidence: Double)
    public var selection: FactTemplateSelection { get }
}
public enum FactFinderMember: String, Sendable, CaseIterable { case gliclass, arctic }   // a member's model kind
public enum FactFinderList {
    public static func ordered(_ findings: [FactTemplateFinding]) -> [FactTemplateFinding]
}
public protocol FactTemplateSelector: Sendable {
    var spanBudget: Int { get }   // content tokens; default 510
    func split(text: String, maximumContentTokens: Int) async throws -> [FactTemplateSourceSpan]
    var findPasses: Int { get }
    func findPass(_ pass: Int, spans: [String]) async throws -> FactSelectorPass
    func route(spans: [String], passes: [FactSelectorPass]) throws -> [FactRoutedFinding]
    func routeExplained(spans: [String], passes: [FactSelectorPass]) throws -> FactRouteExplanation   // 1.20.0
}
extension FactTemplateSelector {
    public var spanBudget: Int { get }   // 510
    public func find(spans: [String]) async throws -> [FactRoutedFinding]   // every pass, then route
    public func routeExplained(spans: [String], passes: [FactSelectorPass]) throws -> FactRouteExplanation   // entries, no groups
}
public enum FactSelectorPass: Sendable, Equatable {
    case probabilities([[String: Double]])   // per span: label → calibrated probability
    case lists([[FactTemplateFinding]])      // per span: its list
}
public struct FactRoutedFinding: Sendable, Equatable {
    public let span: Int; public let finding: FactTemplateFinding
    public init(span: Int, finding: FactTemplateFinding)
}
public protocol FactSpanListSelector: FactTemplateSelector {   // one pass; the route is every span's list in order
    func find(text: String) async throws -> [FactTemplateFinding]
}

public enum FactSignalQuant {
    public static let boundaries: [Double]           // the 255 byte boundaries, ascending
    public static func byte(_ p: Double) -> UInt8
}
public enum FactRouterThresholdMode: String, Sendable, Equatable, CaseIterable { case bins, curves }
public enum FactSettingSource: String, Sendable, Equatable, CaseIterable { case setting, package, `default` }   // either switch
public enum FactJudgeSwitch: String, Sendable, Equatable, CaseIterable { case on, off }
public enum FactReceiptBypass: String, Sendable, Equatable, CaseIterable {   // fact_extraction.receipt_bypass (1.38.0)
    case on, off
    public static func admissionLine(model: String, chargedBytes: Int64) -> String
}
public struct FactRouterCurves: Sendable, Equatable {   // a group's `curves`
    public let tables: [String: [String: [UInt16]]]; public let k: Int; public let kFloor: Int
    public init(tables: [String: [String: [UInt16]]], k: Int, kFloor: Int)
}
public struct FactRouterGroup: Sendable, Equatable {
    public let templates: [String]; public let variants: [String]; public let trusted: [String: String]
    public let cutBytes: [String: [String: UInt8]]
    public let curves: FactRouterCurves?             // nil: the group routes in bins mode only
    public let levelRules: [String: FactLevelRule]   // bins mode: template -> its quality level rule (1.36.0); empty from the config
    public init(templates: [String], variants: [String], trusted: [String: String],
                cutBytes: [String: [String: UInt8]], curves: FactRouterCurves?) throws
    // The config's group routing each template of `levelRules` by its rule, the rule's strong variant trusted;
    // throws FactLevelMap.refusal for a template or variant outside the group, strong as weak, bA > tA, or an empty tB
    // with bA < tA (an empty tB is "A alone": bin 2 at A >= tA, else no candidate; 1.37.0).
    public func applying(levelRules: [String: FactLevelRule]) throws -> FactRouterGroup   // 1.36.0
}
// The per-kind quality levels and the package's level-map.json (1.36.0)
public enum FactQualityLevel { public static let levels: [Int]; public static let defaultLevel: Int }   // [95, 90, 85, 80, 75], 90
public struct FactLevelRule: Sendable, Equatable {
    public let strong: String; public let tA: UInt8; public let bA: UInt8
    public let tB: [String: UInt8]                                // empty = "A alone", with bA == tA (1.37.0)
    public init(strong: String, tA: UInt8, bA: UInt8, tB: [String: UInt8])
}
public struct FactLevelMap: Sendable, Equatable {
    public static let schemaVersion: Int                          // 1
    public static let refusal: FactExtractionError               // invalidRequest("invalid finder level map")
    public let kinds: [String: [Int: FactLevelRule]]
    public init(data: Data) throws                                // the schema; refusal otherwise
    public func validate(against config: FactRouterConfig) throws   // kinds are templates, variants the kind's (one) group's
    public func resolve(levels: [String: Int], config: FactRouterConfig) -> FactLevelResolution
}
public struct FactLevelResolution: Sendable, Equatable {
    public struct Kind: Sendable, Equatable { public let kind: String; public let requested: Int; public let applied: Int? }
    public let kinds: [Kind]                                      // every template, name order; applied nil = bins cut
    public let rules: [String: [String: FactLevelRule]]           // group -> template -> rule applied
    public var fallbacks: [Kind] { get }
    public var fallbackText: String { get }                       // "<kind> <asked> -> <applied|bins cut>, ..." or "none"
    public func appliedDifference(from other: FactLevelResolution) -> String   // "<kind>=<level|bins>,..." or ""
    public static func unmapped(levels: [String: Int], config: FactRouterConfig) -> FactLevelResolution
}
public struct FactRouterConfig: Sendable, Equatable {
    public let mode: FactRouterThresholdMode         // effective: the setting, else the package's
    public let modeSource: FactSettingSource
    public let packageMode: FactRouterThresholdMode  // the package's own, .bins when absent
    public let ceiling: Int
    public let groups: [String: FactRouterGroup]; public let variantModels: [String: String]
    // router_config.json with fact_extraction.threshold_mode; curves mode over a group without
    // `curves` throws invalidRequest("finder router curves mode needs groups.<group>.curves"); a template listed
    // in two groups throws invalidRequest("invalid finder router") (1.37.0)
    public init(data: Data, thresholdMode: FactRouterThresholdMode? = nil) throws
}
public struct FactRoutedTemplate: Sendable, Equatable {
    public let template: String; public let bin: Int; public let sort: Int; public let trustedSpan: Int?
}
public struct FactRouterOutput: Sendable, Equatable {
    public let bins: [String: Int?]; public let send: [FactRoutedTemplate]; public let bitmaps: [Int64]   // bins 1, 2, 3
}
public enum FactRouterID { public static func valid(_ id: String) -> Bool }   // [a-z0-9_]+, byte by byte
public enum FactJSONKeys {
    public static func hasDuplicate(_ data: Data) -> Bool   // true also for a key the scan cannot decode
    public static let maximumNesting: Int                   // 64
    public static let numberBounds: (digits: Int, length: Int, exponent: Int, exponentCharacters: Int)   // (17, 24, 300, 4)
    public static func wellFormed(_ data: Data) -> Bool     // UTF-8, no BOM, no control byte but \t \n \r, no trailing comma, nesting <= 64, strict parse
}
public enum FactFinderRouter {
    public static func bin(template: String, bytes: [String: UInt8], group: FactRouterGroup,
                           mode: FactRouterThresholdMode) -> (bin: Int, sort: Int)?
    public static func recordBytes(probabilities: [String: [[String: Double]]], group: FactRouterGroup)
        -> (bytes: [String: [String: UInt8]], trustedSpans: [String: Int], trustedProbabilities: [String: Double])
    public static func route(bytes: [String: [String: UInt8]], trustedSpans: [String: Int] = [:],
                             group: FactRouterGroup, mode: FactRouterThresholdMode, ceiling: Int) -> FactRouterOutput
}
```

```rust
// fact_extraction_kit
pub struct FactTemplateFinding { pub template: String, pub variant: Option<String>, pub confidence: f64 }
impl FactTemplateFinding { pub fn selection(&self) -> FactTemplateSelection; }
pub enum FactFinderMember { Gliclass, Arctic }
impl FactFinderMember { pub fn parse(name: &str) -> Option<Self>; }
pub fn ordered_findings(findings: Vec<FactTemplateFinding>) -> Vec<FactTemplateFinding>;
pub trait FactTemplateSelector: Send + Sync {
    fn span_budget(&self) -> usize { 510 }
    fn split(&self, text: &str, maximum_content_tokens: usize) -> Result<Vec<FactTemplateSourceSpan>, FactExtractionError>;
    fn find_passes(&self) -> usize;
    fn find_pass(&self, pass: usize, spans: &[String]) -> Result<FactSelectorPass, FactExtractionError>;
    fn route(&self, spans: &[String], passes: &[FactSelectorPass]) -> Result<Vec<FactRoutedFinding>, FactExtractionError>;
    fn route_explained(&self, spans: &[String], passes: &[FactSelectorPass])
        -> Result<FactRouteExplanation, FactExtractionError>;   // provided: entries, no groups (1.20.0)
    fn find(&self, spans: &[String]) -> Result<Vec<FactRoutedFinding>, FactExtractionError>;   // provided
}
pub enum FactSelectorPass { Probabilities(Vec<BTreeMap<String, f64>>), Lists(Vec<Vec<FactTemplateFinding>>) }
pub struct FactRoutedFinding { pub span: usize, pub finding: FactTemplateFinding }
pub trait FactSpanListSelector: Send + Sync {
    fn split(&self, text: &str, maximum_content_tokens: usize) -> Result<Vec<FactTemplateSourceSpan>, FactExtractionError>;
    fn find(&self, text: &str) -> Result<Vec<FactTemplateFinding>, FactExtractionError>;
}
impl<T: FactSpanListSelector> FactTemplateSelector for T { /* one pass of lists */ }

pub fn signal_boundaries() -> &'static [f64; 255];
pub fn signal_byte(p: f64) -> u8;
pub enum FactRouterThresholdMode { Bins, Curves }
impl FactRouterThresholdMode { pub const ALL: [Self; 2]; pub fn parse(name: &str) -> Option<Self>; pub fn name(self) -> &'static str; }
pub enum FactSettingSource { Setting, Package, Default }   // either switch
pub enum FactJudgeSwitch { On, Off }
impl FactJudgeSwitch { pub fn parse(name: &str) -> Option<Self>; pub fn name(self) -> &'static str; }
pub enum FactReceiptBypass { On, #[default] Off }   // fact_extraction.receipt_bypass (1.38.0); Default is Off
impl FactReceiptBypass { pub fn parse(name: &str) -> Option<Self>; pub fn name(self) -> &'static str;
    pub fn admission_line(model: &str, charged_bytes: i64) -> String; }
impl FactSettingSource { pub fn name(self) -> &'static str; }   // "setting" | "package" | "default"
pub struct FactRouterCurves { pub tables: BTreeMap<String, BTreeMap<String, Vec<u16>>>, pub k: u32, pub k_floor: u32 }
pub struct FactRouterGroup { pub templates: Vec<String>, pub variants: Vec<String>, pub trusted: BTreeMap<String, String>,
    pub cut_bytes: BTreeMap<String, BTreeMap<String, u8>>, pub curves: Option<FactRouterCurves>,
    pub level_rules: BTreeMap<String, FactLevelRule> }   // 1.36.0
impl FactRouterGroup { pub fn new(/* the fields but level_rules, in order */) -> Result<Self, FactExtractionError>;
    pub fn applying(&self, level_rules: BTreeMap<String, FactLevelRule>) -> Result<Self, FactExtractionError>; }   // 1.36.0
// fact_level_map (1.36.0): Swift's FactQualityLevel, FactLevelRule (t_a, b_a, t_b), FactLevelMap, FactLevelResolution
pub const FACT_QUALITY_LEVELS: [u8; 5]; pub const FACT_QUALITY_DEFAULT_LEVEL: u8;
pub fn level_map_refusal() -> FactExtractionError;
pub struct FactLevelRule { pub strong: String, pub t_a: u8, pub b_a: u8, pub t_b: BTreeMap<String, u8> }   // empty t_b = A alone, b_a == t_a
pub struct FactLevelMap { pub kinds: BTreeMap<String, BTreeMap<u8, FactLevelRule>> }
impl FactLevelMap { pub const SCHEMA_VERSION: i64; pub fn parse(bytes: &[u8]) -> Result<Self, FactExtractionError>;
    pub fn validate(&self, config: &FactRouterConfig) -> Result<(), FactExtractionError>;
    pub fn resolve(&self, levels: &BTreeMap<String, u8>, config: &FactRouterConfig) -> FactLevelResolution; }
pub struct FactLevelKind { pub kind: String, pub requested: u8, pub applied: Option<u8> }
pub struct FactLevelResolution { pub kinds: Vec<FactLevelKind>, pub rules: BTreeMap<String, BTreeMap<String, FactLevelRule>> }
impl FactLevelResolution { pub fn unmapped(levels: &BTreeMap<String, u8>, config: &FactRouterConfig) -> Self;
    pub fn fallbacks(&self) -> Vec<&FactLevelKind>; pub fn fallback_text(&self) -> String;
    pub fn applied_difference(&self, other: &FactLevelResolution) -> String; }
pub struct FactRouterConfig { pub mode: FactRouterThresholdMode, pub mode_source: FactSettingSource,
    pub package_mode: FactRouterThresholdMode, pub ceiling: usize,
    pub groups: BTreeMap<String, FactRouterGroup>, pub variant_models: BTreeMap<String, String> }
impl FactRouterConfig { pub fn parse(bytes: &[u8], setting: Option<FactRouterThresholdMode>) -> Result<Self, FactExtractionError>; }   // a template in two groups: "invalid finder router"
pub struct FactRoutedTemplate { pub template: String, pub bin: u8, pub sort: i64, pub trusted_span: Option<usize> }
pub struct FactRouterOutput { pub bins: BTreeMap<String, Option<u8>>, pub send: Vec<FactRoutedTemplate>, pub bitmaps: [i64; 3] }
pub struct RecordBytes { pub bytes: BTreeMap<String, BTreeMap<String, u8>>, pub trusted_spans: BTreeMap<String, usize>,
    pub trusted_probabilities: BTreeMap<String, f64> }
pub fn is_router_id(id: &str) -> bool;
pub fn json_has_duplicate_keys(bytes: &[u8]) -> bool;   // true also for a key the scan cannot decode
pub const JSON_MAXIMUM_NESTING: usize;                  // 64
pub const JSON_NUMBER_DIGITS: usize;                    // 17
pub const JSON_NUMBER_LENGTH: usize;                    // 24
pub const JSON_NUMBER_EXPONENT: i64;                    // 300
pub const JSON_NUMBER_EXPONENT_CHARACTERS: usize;       // 4
pub fn json_is_well_formed(bytes: &[u8]) -> bool;       // Swift FactJSONKeys.wellFormed, rule for rule
pub fn route_bin(template: &str, bytes: &BTreeMap<String, u8>, group: &FactRouterGroup, mode: FactRouterThresholdMode) -> Option<(u8, i64)>;
pub fn record_bytes(probabilities: &BTreeMap<String, Vec<BTreeMap<String, f64>>>, group: &FactRouterGroup) -> RecordBytes;
pub fn route_record(bytes: &BTreeMap<String, BTreeMap<String, u8>>, trusted_spans: &BTreeMap<String, usize>,
                    group: &FactRouterGroup, mode: FactRouterThresholdMode, ceiling: usize) -> FactRouterOutput;
```

`FactFinderGate`, `FactFinderList.entries` / `merged`, `finder_entries`,
`merged_findings`, `FactFinderMember.pair` / `runtimes` and the span-level
`FactTemplateSelector.find(text:)` are gone (1.19.0): the finder router
replaces the per-template gates. An invalid router config is
`invalidRequest("invalid finder router")`; a pass list that does not fit the
selector is `invalidRequest("selector pass contract mismatch")`.
`SelectedTinyFactExtractor` takes the routed entries one at a time (see
Per-entry extractor). Each canonical candidate's payload carries its entry's
confidence as `finder_confidence`. A route that repeats an entry on a span,
names no span of the record or carries a confidence outside 0...1 is an
invalid request ("selector list contract mismatch"). The rules are in the
specification section "Finder router".

## Observation (1.20.0)

`SelectedTinyFactExtractor` reports to an optional in-process observer; with none it reports nothing. The rules are in
the specification section "Observation". `RuntimeFactFinders` / `FactFinderSelector` implement `routeExplained` /
`route_explained` (each finder's variant probabilities and router output); `route` returns its entries.

```swift
// FactExtractionKit
public struct FactRouteGroupDetail: Sendable, Equatable {
    public let finder: String
    public let variantProbabilities: [String: [[String: Double]]]   // variant → per span → template → p
    public let output: FactRouterOutput
}
public struct FactRouteExplanation: Sendable, Equatable {
    public let entries: [FactRoutedFinding]; public let groups: [FactRouteGroupDetail]
}
public struct FactParsedRow: Sendable, Equatable { public let fields: [String: String]; public let evidence: String }
public enum FactExtractionStage: String, Sendable, Equatable { case find, generate, judge }
public enum FactExtractionObservation: Sendable, Equatable {
    case modelCall(stage: FactExtractionStage, seconds: Double)
    case record(sourceID: String, spans: [FactTemplateSourceSpan], route: FactRouteExplanation, finderSeconds: Double)
    case generation(sourceID: String, span: Int, selection: FactTemplateSelection, prompt: String, raw: String?,
                    seconds: Double, accepted: [FactParsedRow], refusals: [String])
    case judged(sourceID: String, span: Int, selection: FactTemplateSelection, fields: [String: String],
                confidence: Double, seconds: Double)
}
public protocol FactExtractionObserver: Sendable { func observe(_ observation: FactExtractionObservation) }

// FactExtractionKitProviders
public struct SelectedTinyFactExtractor {
    public init(spec: FactExtractorModelSpec, executionIdentity: String? = nil, library: FactTemplateLibrary,
                selector: any FactTemplateSelector, judge: (any FactJudge)? = nil,
                observer: (any FactExtractionObserver)? = nil,
                generate: @escaping @Sendable (String, FactWorkBudget) async throws -> String)
}
```

```rust
// fact_extraction_kit
pub struct FactRouteGroupDetail { pub finder: String,
    pub variant_probabilities: BTreeMap<String, Vec<BTreeMap<String, f64>>>, pub output: FactRouterOutput }
pub struct FactRouteExplanation { pub entries: Vec<FactRoutedFinding>, pub groups: Vec<FactRouteGroupDetail> }
pub struct FactParsedRow { pub fields: BTreeMap<String, String>, pub evidence: String }
pub enum FactExtractionStage { Find, Generate, Judge }
impl FactExtractionStage { pub fn as_str(self) -> &'static str; }
pub enum FactExtractionObservation {
    ModelCall { stage: FactExtractionStage, seconds: f64 },
    Record { source_id: String, spans: Vec<FactTemplateSourceSpan>, route: FactRouteExplanation, finder_seconds: f64 },
    Generation { source_id: String, span: usize, selection: FactTemplateSelection, prompt: String, raw: Option<String>,
                 seconds: f64, accepted: Vec<FactParsedRow>, refusals: Vec<String> },
    Judged { source_id: String, span: usize, selection: FactTemplateSelection, fields: BTreeMap<String, String>,
             confidence: f64, seconds: f64 },
}
pub trait FactExtractionObserver: Send + Sync { fn observe(&self, observation: &FactExtractionObservation); }
pub struct FactBatchCancellation;   // a shared flag: new(), cancel(), is_cancelled()

// fact_extraction_kit_providers
impl SelectedTinyFactExtractor {
    pub fn with_observer(self, observer: Arc<dyn FactExtractionObserver>) -> Self;
}
```

## Per-entry extractor (1.8.0, contract 2.0.0 C5 v2)

`render` builds one template's text-first prompt, byte for byte the model lab's reference implementation in `shared/common/tiny_prompt.py` `render`:

```swift
// FactExtractionKitProviders
extension SelectedTinyFactExtractor {
    /// "<|input|>\n### Text:\n{text}\n\n### Template:\n{schema}\n<|output|>"
    public static func render(library: FactTemplateLibrary, selection: FactTemplateSelection, text: String) throws -> String
}
```

```rust
// fact_extraction_kit_providers::selected_tiny_fact_extractor
impl SelectedTinyFactExtractor {
    pub fn render(library: &FactTemplateLibrary, selection: &FactTemplateSelection, text: &str) -> Result<String, FactExtractionError>;
}
```

The selection list and the unused `conversationDate`/`speaker` parameters are gone. The constructors and the
`generate` seam (`(prompt, budget) -> String`) are unchanged.

`extractShaped` / `extract_shaped` call `generate` once per list entry, in list order. `stopReason` /
`stop_reason` is always `nil`/`None`, since there is no adaptive split.

`rejectedReasons` / `rejected_reasons` entries are `<selection key>:<reason>`. The reasons are:

| Reason | Scope | Meaning |
|---|---|---|
| `incomplete_output` | entry | not JSON, or the generation failed as a subdivision request (`needsSubdivision`) |
| `wrong_key` | entry | not an object holding exactly the template's key with a list value |
| `wrong_fields` | row | not exactly the prompt's aliases, or a non-string value |
| `ungrounded` | row | a non-empty, non-fixed value not in the span as whole words (P5 rule; a control, bidi control or joiner beside the match or at the value's own edge is no boundary, 1.21.0) |
| `missing_required` | row | a required field, or every field of a required-any-of group, is blank |
| `invalid_birthday_precision` | row | a birthday date without birthday precision |
| `field_too_long` | row | the projected subject or object is longer than 240 scalars |
| `evidence_too_wide` | row | the evidence interval is wider than 600 scalars |
| `control_in_evidence` | row | the evidence interval holds a control (Cc, not White_Space) or a bidi control (1.21.0) |
| `invalid_projection` | row | the canonical value fails the storage guard |

A row whose every asked value is empty or only Unicode White_Space (1.9.0), and `[]`, are refused by nothing.
The judge refuses nothing (1.9.0); the floor's `<template>:below_floor` is added when the duty applies the
floor (see Confidence floor).

`CoreAINuExtractEngine` (internal) keeps its key/value cache between calls and continues from a shared token prefix.
The rest of a reused prompt goes through the asset's `extend_b` in chunks of its E when the asset has that function,
else through `decode_b` (1.14.0); there is no setting. `init(..., reusesPrefix: Bool = true)` turns reuse off for
tests. `extendsThroughExtendB: Bool = true` takes `extend_b` when the asset has it; the timing test passes `false` to
keep the `decode_b` feed on an asset with `extend_b`. Product callers pass neither. The Rust ONNX Tiny has no `extend_b` and reuses a prefix through `decode_b`. See the specification for the rule, the
measurement and the evidence.

The Core AI Tiny asset's functions, over the shared states `cache_k` / `cache_v` `[layers, 1, kv_heads, MAX,
head_dim]`:

| Function | Inputs | Required |
|---|---|---|
| `prefill_b` | `input_ids [1, S]`, `attention_mask [1, S]`, `position [1]` (S = the resolved prefill width below) | yes |
| `decode_b` | `input_ids [1, 1]`, `attention_mask [1, MAX]`, `cache_pos [1]` | yes |
| `extend_b` | `input_ids [1, E]`, `attention_mask [1, MAX]`, `start [1]`, `position [1]` | no (1.14.0) |

All inputs are Int32. Each function returns `logits [1, vocab]`. An asset whose `extend_b` has any other geometry,
including other logits, is refused (`unavailable`); an asset without it keeps the `decode_b` feed.

Vectors, run by both ports: `Tests/Conformance/tiny_prompt_v2.json` and `Tests/Conformance/fact_parser_v2.json`.

## NuExtract export receipt and fixed prefill shape (1.11.0)

```swift
// FactExtractionKitProviders
public struct NuExtractExportReceipt: Sendable, Equatable {
    public static let fileName: String        // "export-receipt.json"
    public static let schemaVersion: Int      // 1
    public let precision: String?             // Core AI only: "q4" | "q8"
    public let weightsID: String?             // "<name>@<sha256>" (1.16.0)
    public let prefillTokens: Int
    public let measuredPeakBytes: Int64
    public static func url(beside engineURL: URL) -> URL
    public static func readBytes(at url: URL) throws -> Data // invalidRequest ("NuExtract receipt tampered: …"):
                                              // symlink, non-regular, oversized; unavailable: missing, unreadable
    public init(beside engineURL: URL) throws // FactExtractionError.unavailable when missing
    public init(data: Data) throws            // FactExtractionError.invalidRequest when invalid
}
public struct NuExtractReceiptFields: Sendable, Equatable {
    public let weightsID: String?
    public let prefillTokens: Int?
    public let measuredPeakBytes: Int64?
    public init(data: Data)
    public static func read(at url: URL) throws -> (bytes: Data, fields: NuExtractReceiptFields)?
    public static func listed(in descriptor: ModelPackageDescriptor) throws -> (url: URL, fields: NuExtractReceiptFields)?
}
```

```rust
// fact_extraction_kit_providers::nu_extract_export_receipt (re-exported at the crate root); the file name, schema
// version and 64 KiB bound are ModelRuntimeKit's (model_runtime_kit::export_receipt). The ONNX Tiny's receipt sits
// in its package directory and carries no precision.
pub struct NuExtractExportReceipt { pub weights_id: Option<String>, // 1.16.0
    pub prefill_tokens: usize, pub measured_peak_bytes: i64 }
impl NuExtractExportReceipt {
    pub fn path_in(directory: &Path) -> PathBuf;                                // <directory>/export-receipt.json
    pub fn from_slice(bytes: &[u8]) -> Result<Self, FactExtractionError>;       // InvalidRequest when invalid
}
pub struct NuExtractReceiptFields {
    pub weights_id: Option<String>, pub prefill_tokens: Option<usize>, pub measured_peak_bytes: Option<i64>,
}
impl NuExtractReceiptFields {
    pub fn from_slice(bytes: &[u8]) -> Self;
    pub fn read(path: &Path) -> Result<Option<(Vec<u8>, Self)>, FactExtractionError>;
}
```

`NuExtractExportReceipt` checks a complete receipt. The Tiny loaders use `NuExtractReceiptFields`
(Rust `nu_extract_receipt_fields`, re-exported at the crate root). It reads each valid field independently;
unparsable data or a schema other than 1 yields no fields. `read` returns the bytes it parsed, or nil / `None`
for a missing or unreadable receipt. A symlink, a non-regular file or a file over 64 KiB is `invalidRequest`.
Swift `listed(in:)` also returns nil for an unlisted receipt, maps the file refusal to `unsupportedPackage`
and refuses a hash mismatch as `assetMismatch`.
The Rust Tiny `descriptor` and `worker_config` also map the tamper refusal to `unsupportedPackage`.

The Tiny package and the backend the model worker program loads for it (FACTEXTRACTIONKIT_SPEC § NuExtract export
receipt, fixed prefill shape and host lifetime, Host lifetime):

```swift
// FactExtractionKitProviders, macOS with Core AI
public enum CoreAITinyPackage {
    public static let architecture: String          // "nuextract-coreai-tiny"
    public static let backendABI: String            // "coreai-nuextract-v3"
    public static let precisions: Set<String>       // ["q8", "q4"]
    // RuntimeFailure.unsupportedPackage for another architecture, ABI or precision.
    public static func validate(_ descriptor: ModelPackageDescriptor) throws
    public static let missingPrecisionReason: String
    public static func precision(setting: String?, assetURL: URL) -> String?
    public static func chargedPeakBytes(measuredPeakBytes: Int64?, installed: Int64) -> Int64
    // Validates, reads the optional receipt with NuExtractReceiptFields.listed(in:), checks asset coverage,
    // takes the process's Tiny load claim and loads the engine at the resolved prefill width.
    // The backend's unload releases the claim, once, and not the engine's memory. judgeTemplateSHA256 is not read.
    public static func tinyBackend(descriptor: ModelPackageDescriptor, judgeTemplateSHA256: String?,
                                   aroundLoad: CoreAINuExtractInlineFactExtractor.AroundLoad? = nil)
        async throws -> any ModelRuntimeBackend
}
```

```rust
// fact_extraction_kit_providers::onnx_tiny_package (re-exported at the crate root)
pub struct OnnxTinyPackage;
impl OnnxTinyPackage {
    pub const ARCHITECTURE: &'static str;   // "nuextract-onnx-tiny"
    pub const BACKEND_ABI: &'static str;    // "nuextract-onnx-v1"
    pub const FILE_NAMES: [&'static str; 6];  // prefill_b.onnx(.data), decode_b.onnx(.data), tokenizer.json, export-receipt.json
    pub fn graph_file_names() -> &'static [&'static str];   // the four graph files
    // UnsupportedPackage for another architecture or ABI; AssetMismatch for a missing required asset (receipt optional).
    pub fn validate(descriptor: &ModelPackageDescriptor) -> Result<(), RuntimeFailure>;
    pub fn charged_peak_bytes(measured_peak_bytes: Option<i64>, installed: i64) -> i64;
    // Hashes the five required files and any readable receipt; revision is weights_id or model_version.
    pub fn descriptor(directory: &Path, model_version: &str) -> Result<ModelPackageDescriptor, RuntimeFailure>;
    pub fn worker_config(descriptor: &ModelPackageDescriptor) -> Result<NuExtractWorkerConfig, RuntimeFailure>;
    // Validates, checks any readable listed receipt against its hash (Failed(AssetMismatch)) and loads the ONNX engine;
    // the engine's walk failure comes back unchanged, for ModelRuntimeKit's mootai_wire::walk_backend_loader (ADR 0156).
    // The backend's unload drops the engine. judge_template_sha256 is not read.
    pub fn tiny_backend(descriptor: &ModelPackageDescriptor, judge_template_sha256: Option<&str>)
        -> Result<Box<dyn ModelRuntimeBackend>, WalkFailure<RuntimeFailure>>;
}
```

- `chargedPeakBytes` / `charged_peak_bytes` charges the larger of the measured peak and installed bytes,
  or installed bytes alone if no peak is available. A lower measurement logs one line (Swift OSLog notice, Rust stderr).
- `precision(setting:assetURL:)` accepts `q4` or `q8`. With no setting it takes the last such hyphen-separated
  segment of the asset's basename. An invalid setting or no matching segment returns nil; `missingPrecisionReason`
  names the setting and filename options.
- Swift's worker configuration and extractor initializers take `prefillTokens: Int?`. The configuration and Rust
  `worker_config` use the receipt's `prefill_tokens` when available, else the fixed width P of `prefill_b`'s
  `[1, P]` input, else 1024 for the worker. The shape reaches the engine through these parameters:
  - Swift: `CoreAINuExtractEngine.init(assetURL:tokenizerURL:maximumNewTokens:prefillTokens:reusesPrefix:extendsThroughExtendB:)`
    (internal).
  - Swift: `CoreAINuExtractWorkerConfiguration.init(assetURL:tokenizerURL:modelVersion:prefillTokens:...)`, whose
    `executionIdentity` includes the shape when known.
  - Swift: `CoreAINuExtractFactExtractor.init(..., modelVersion:prefillTokens:...)`.
  - Rust: the crate-private ONNX Tiny engine loads with the package folder, the tokenizer, `maximum_new_tokens`,
    `prefill_tokens`, the model spec, the preferred unit and the placements, all taken from `NuExtractWorkerConfig`.
  - Rust: `NuExtractWorkerConfig.prefill_tokens` and `NuExtractWorkerConfig::tiny_v1_5(onnx_asset:
    impl Into<PathBuf>, tokenizer_path: impl Into<PathBuf>, model_version: impl Into<String>, prefill_tokens: usize)
    -> Self`.
  - `mootai serve` in both ports takes the Tiny options after `--`: a required `--prefill-tokens N`, and
    (1.39.0) an optional `--extractor-unit`
    (`neural-engine`, `gpu`, `cpu`; `gpu` when absent): Swift `CoreAINuExtractWorkerConfiguration.preferredUnit`
    (`init(..., preferredUnit: FactComputeUnit = .gpu)`, also on `CoreAINuExtractFactExtractor.init`), Rust
    `NuExtractWorkerConfig.preferred_unit`, which the ONNX Tiny engine's load takes.
- Both engines refuse a prompt longer than the shape with `needsSubdivision("prompt exceeds the fixed prefill
  shape")`. Swift pads every prefill to exactly that shape.
- `CoreAINuExtractInlineFactExtractor` has no `unload()`: the Swift Tiny engine actor inside the mootai child
  keeps its engine for that process. It is not a compile-time-selectable product host. The backend
  `CoreAITinyPackage.tinyBackend` returns does unload: that releases the process's Tiny load claim, so the next
  Tiny load in the process can take it.
- Product activation (Swift `ProcessModelRuntime`, Rust AriaMcpKit `process_model_runtime`):
  - The Tiny descriptor lists `export-receipt.json` as an asset when the package ships one.
  - Its `estimatedPeakBytes` is the receipt's `measured_peak_bytes`, never less than the installed bytes. A missing
    or unparsable receipt, or one with no `measured_peak_bytes`, loads and is charged its installed bytes, with no
    lab floor (FACTEXTRACTIONKIT_SPEC § The ONNX Tiny (Rust), Receipt and charge).
  - The Core AI descriptor's precision follows the same section.
  - A symlinked or oversized receipt, or any other non-regular file at its path (a directory, a FIFO, a socket), is tampering: `unsupportedPackage`.
  - At load a present receipt is read again, and its bytes must hash to the descriptor's asset (Rust
    `OnnxTinyPackage::tiny_backend`);
    a mismatch is `assetMismatch`.
  - The product accounts for the Tiny through its own mootai child, not a process-lifetime pin of a second
    parent-process engine.
  - The receipt's `weights_id`, when present, is the Tiny descriptor's `checkpointRevision` (1.16.0).

## Package checks after a load (1.16.0)

```swift
// FactExtractionKitProviders
public protocol RuntimeLoadCounting: Sendable { func loadGeneration() async -> UInt64 }   // model loads so far
extension CoreAINuExtractFactExtractor: RuntimeLoadCounting       // the mootai child's launches (1.47.0)
extension CoreAINuExtractInlineFactExtractor: RuntimeLoadCounting // 1 once the engine inside the child compiled
public actor VerifiedFactJudge: FactJudge {                        // a Core AI cross-encoder judge, as FactJudgePackage.judge
    public nonisolated let inner: any FactJudge
    public init(_ inner: any FactJudge, verify: @escaping @Sendable () throws -> Void)
}
```

```rust
// fact_extraction_kit_providers
impl MootAINuExtractClient { pub fn launches(&self) -> u64; }     // mootai child launches
```

The NuExtract runtime backend (both ports) verifies the descriptor's identity and assets after a generation in which
the extractor's load count changed; a file difference unloads it and fails that generation and every later one with
`assetMismatch`, and an identity failure does the same with `unsupportedPackage`. `FactJudgePackage.freshJudge()` verifies the file a Core AI cross-encoder judge reads when it is built (its tokenizer)
before building it, and wraps it in `VerifiedFactJudge`, which verifies every file again before its
first call compiles the model; Rust `FactJudgeLoader::load` verifies them again before the model is read (each
time a judge loads it: a package's judge on its first call, the runtime backend on each backend load; 1.18.0). Behaviour: FACTEXTRACTIONKIT_SPEC § Package
checks after a load.
  - The rule and the measurements are in the specification.

## Host registration, the Tiny operation and the Tiny client (1.28.0; 1.30.0)

Behaviour: MODELRUNTIMEKIT_SPEC § The mootai child; the child, MootAIChild, MootAIWire and their Rust twins are ModelRuntimeKit's (MODELRUNTIMEKIT_INTERFACE). This kit's part is its registration (FactExtractionHostRegistration / fact_extraction_host_registration), the Tiny operation and bench (TinyExtractionOperation, TinyExtractionBench / tiny_extraction_operation, tiny_extraction_bench), and the Tiny client over ModelRuntimeKit's child (CoreAINuExtractFactExtractor(child:) / tiny_extraction_client::MootAINuExtractClient). The product installs one process-wide child: Swift `ProcessModelRuntime.installMootAIChild`, whose `tinyFactory` uses `CoreAINuExtractFactExtractor(child:...)` and whose `ProductNativeFactory` uses `mootai.child.backend(descriptor:judgeTemplateSHA256:)`; Rust constructs it when its runtime starts (AriaMcpKit `runtime.rs`). Behaviour of what this kit loads there: FACTEXTRACTIONKIT_SPEC § Models in the mootai child.

```swift
// FactExtractionKitProviders (macOS, Core AI SDK)
public enum FactExtractionHostRegistration {
    public static let registration: ModelBackendRegistration   // "fact-extraction-coreai": matches CoreAIHostedClassifier.hosts; an engine refusal passes as ModelEngineRefusal
}
public enum CoreAIHostedClassifier {   // constructs the hosted backend inside the mootai child
    // a finder member, a judge or the standalone Arctic selector; a GLiClass package only as a finder member (it lists member_manifest.json)
    public static func hosts(_ descriptor: ModelPackageDescriptor) -> Bool
    public static func backend(_ descriptor: ModelPackageDescriptor, judge: FactJudgePackage?) async throws -> any ModelRuntimeBackend
}
public enum TinyExtractionOperation {   // the Tiny's `extraction` and `shapedPrompt` requests on the mootai wire
    public static let model: String     // "nuextract", the Tiny's load-state name
    public static func operation(extractor: CoreAINuExtractWorkerConfiguration?) -> MootAIOperation   // nil: every request is refused modelOff
}
public enum TinyExtractionBench {
    public static let benchPromptTokens: Int       // 1.42.0: 2048, every bench prompt's input bound
    public static func benchExtraction(host: ModelHost, extractor: CoreAINuExtractWorkerConfiguration, prompts: [String],
        repeats: Int, now: @Sendable () -> ContinuousClock.Instant, minimumSeconds: Double = 0,
        afterLoad: () async -> Void = {}) async -> ModelBenchReport   // 1.42.0
}
public struct CorpusEngineCompileGuard: CoreAIEngineCompileGuard {   // CorpusKit's CoreAIEngineGuard, for CoreAIModelLoad.engineGuard
    public init()
    public func compile<T>(_ asset: URL, _ load: () async throws -> T) async throws -> T
}
extension FactJudgeBackendRegistry { public func package(for packageID: String) -> FactJudgePackage?; public func judgeTemplateSHA256(for descriptor: ModelPackageDescriptor) -> String? }   // judgeTemplateSHA256 2.1.0
public actor CoreAINuExtractInlineFactExtractor: FactExtractor, NativeFactPromptGenerator, RuntimeLoadCounting {   // the Tiny engine inside the child
    public typealias AroundLoad = @Sendable () -> @Sendable () -> Void   // brackets the engine's lazy load with an optional embedder callback
    public init(configuration: CoreAINuExtractWorkerConfiguration, aroundLoad: AroundLoad? = nil, placements: ModelPlacements = .shared)
    public init(spec: FactExtractorModelSpec, run: @escaping @Sendable (FactExtractionRequest) async throws -> FactExtractionResponse)   // the test seam
}
// FactExtractionError.fromWire(code:message:) is internal; the wire decode is the same in both ports.
```

```rust
// fact_extraction_kit_providers; fact_extraction_host_registration, tiny_extraction_operation, tiny_extraction_bench and
// worker_command need no feature
// fact_extraction_host_registration: registration "fact-extraction-candle"; a judge goes to admit_judge, the
// selector is read against the template library digest library_digest gives (none: UnsupportedPackage)
pub fn fact_extraction_host_registration(library_digest: impl Fn(&ModelPackageDescriptor) -> Option<String> + Send + Sync + 'static)
    -> BackendRegistration;
// tiny_extraction_operation: the operation `extraction`, answered on the engine the worker options name; with no options every request it serves is refused modelOff "mootai hosts no NuExtract engine" and EXTRACTOR_MODEL is recorded not hosted (off)
pub fn tiny_extraction_operation(arguments: Vec<String>) -> MootAIOperation;
// tiny_extraction_bench
pub const BENCH_PROMPT_TOKENS: usize;              // 1.42.0: 2048
pub fn bench_extraction(host: &ModelHost, arguments: &[String], prompts: &[String], plan: BenchPlan,
    now: &dyn Fn() -> Instant, after_load: AfterLoad<'_>) -> ModelBenchReport;   // 1.42.0
// fact_extraction_kit_providers::worker_command
pub fn check_arguments(arguments: impl Iterator<Item = String>) -> Result<(), String>;   // mootai validates Tiny options without loading an engine
// parse_arguments stays crate-private; tiny_extraction_operation builds the engine from it in the mootai child's host where the operation is registered, and with no arguments builds none.
// fact_extraction_kit_providers::fact_judge_admission (not feature-gated)
pub fn admit_judge(descriptor: &ModelPackageDescriptor, judge_template_sha256: Option<&str>)
    -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure>;   // validate_assets (its failure passes through); then the package is read from the judge/ manifest's directory against the digest. No digest, no manifest, or a package that does not load: UnsupportedPackage. A derived package id that differs from the descriptor's: AssetMismatch. The package's model load then gives the walk's ending (judge_load_failure): a refused walk is ResourceDenied, a no-rung walk (an ONNX Runtime that does not start included) UnavailableBackend, any other failure UnsupportedPackage. No judge registry is consulted.
// fact_extraction_kit_providers::extractor_model
pub const EXTRACTOR_MODEL: &str;                   // "nuextract"
// fact_extraction_kit_providers::tiny_payload: the Tiny's payloads on worker protocol 6 (WorkerRequest and WorkerResponse are model_runtime_kit's)
pub struct ShapedPromptRequest { pub prompt: String, pub maximum_input_tokens: usize, pub maximum_chunks: usize,
                                 pub maximum_facts: usize, pub deadline_unix_milliseconds: Option<i64> }
pub fn tiny_refusal(request: &WorkerRequest) -> Option<WorkerResponse>;   // version, operations, classifier op, model op, zero bound
pub fn extraction_success(request_id: u64, response: &FactExtractionResponse) -> WorkerResponse;
pub fn extraction_failure(request_id: u64, error: FactExtractionError) -> WorkerResponse;   // carries error.code()
// fact_extraction_kit_providers::model_compute_unit
pub fn model_compute_unit(unit: FactComputeUnit) -> ModelComputeUnit;   // the ModelRuntimeKit unit of the same spelling
```

The wire types are ModelRuntimeKit's, in both ports (MODELRUNTIMEKIT_SPEC § The mootai wire; checked against the shared `Tests/Conformance/worker_protocol_v6.json`). The Swift Tiny client builds its requests as `MootAIProtocol.Request` values.

## The Tiny over the child (1.47.0)

Behaviour: FACTEXTRACTIONKIT_SPEC § The Tiny extractor over the child.

```swift
// FactExtractionKitProviders (macOS)
extension CoreAINuExtractFactExtractor {
    public init(child: MootAIChild, assetURL: URL, tokenizerURL: URL, modelVersion: String, prefillTokens: Int?,
                engine: CoreAINuExtractEngineKind = .tiny, maximumInputCharacters: Int = 12_000,
                maximumFactsPerSource: Int = 16, maximumNewTokens: Int = 1_024, preferredUnit: FactComputeUnit = .gpu,
                requestTimeoutSeconds: UInt64 = 60) throws   // the Tiny over the child, as model "nuextract"
    public func loadGeneration() async -> UInt64         // RuntimeLoadCounting: the mootai child's launches
    public func unload() async                           // the child stops hosting the Tiny and exits when it hosts nothing
    public nonisolated func workerResidentBytes() async -> Int64?    // the child's resident bytes while this extractor is its memory owner; returns promptly, never awaits inference or the child's lifecycle; may be nil when the sample cannot be taken without waiting
}
```

```rust
// fact_extraction_kit_providers::tiny_extraction_client
pub struct MootAINuExtractClient { /* the Tiny over the child, as model "nuextract" */ }
impl MootAINuExtractClient {
    pub fn new(child: MootAIChild, config: NuExtractWorkerConfig) -> Result<Self, FactExtractionError>;
    pub fn with_request_timeout(child: MootAIChild, config: NuExtractWorkerConfig, request_timeout: Duration) -> Result<Self, FactExtractionError>;
    pub fn launches(&self) -> u64;
    pub fn resident_bytes(&self) -> Option<i64>;   // returns promptly, never awaits inference or the child's lifecycle; may be None when the sample cannot be taken without waiting
    pub fn shutdown(&self);
    pub fn generate_raw(&self, prompt: &str, budget: &FactWorkBudget, cancelled: &AtomicBool) -> Result<String, FactExtractionError>;
    pub fn extract_cancellable(&self, request: &FactExtractionRequest, cancelled: &AtomicBool) -> Result<FactExtractionResponse, FactExtractionError>;
}
pub fn hosts(descriptor: &ModelPackageDescriptor) -> bool;   // a HOSTED_ARCHITECTURES architecture, or a judge
pub const HOSTED_ARCHITECTURES: [&str; 5];
pub fn into_extraction_error(failure: MootAIFailure) -> FactExtractionError;   // the child's failure (model_runtime_kit's MootAIFailure) as this kit reports it
// fact_extraction_kit_providers::nuextract_config (1.47.0; NuExtractWorkerConfig is re-exported at the crate root)
impl NuExtractWorkerConfig { pub fn worker_arguments(&self) -> Vec<OsString>; }   // the engine's options after mootai serve's --, as a worker takes them; paths as the OS strings they are
// fact_extraction_kit_providers::runtime_fact_extractor
impl NuExtractRuntimeBackendFactory { pub fn load_in(&self, child: &MootAIChild, descriptor: &ModelPackageDescriptor)
    -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure>; }
// FactExtractionError::from_wire(code, message) (fact_extraction_kit): "waiting" and "modelOff" decode to Unavailable
```

## Finder router package (1.19.0, contract C4 v3)

```swift
// FactExtractionKitProviders
public enum SelectorTemplatePackage {
    public static let identityFormat: String          // "filename-tab-sha256-newline-v1"
    public static let gliclassV1Architecture: String  // "gliclass-template-selector-v1"
    public static let gliclassV1Refusal: String
    public static let findersV1Architecture: String   // "kgf-finders-v1"
    public static let findersV1Refusal: String
    public static func architecture(directory: URL) throws -> String
    public static func verifiedLibrary(directory: URL, filesSHA256: [String: String],
        templateSHA256: String, identityFormat: String) throws -> FactTemplateLibrary
    public static func installedLibrary(directory: URL) throws -> FactTemplateLibrary
}
public struct FactFinderPackage: Sendable {
    public static let architectureName: String   // "kgf-finders-v2"
    public static let finderNames: [String]      // ["fact", "factoid"]
    public struct Seed: Sendable {
        public let name: String; public let directory: URL
        public let gliclass: GliclassMemberManifest?; public let arctic: ArcticMemberManifest?
    }
    public struct Variant: Sendable { public let id: String; public let kind: FactFinderMember; public let seeds: [Seed] }
    public struct Finder: Sendable {
        public let name: String; public let labels: [String]; public let labelTexts: [String: String]
        public let variants: [Variant]; public let router: FactRouterGroup
        public var gliclassLabels: [RuntimeLabel] { get }
    }
    public struct Member: Sendable { public let finder: Finder; public let variant: Variant; public let seed: Seed }
    public let directory: URL; public let templateSHA256: String
    public let spanBudget: Int
    public let manifestSHA256: String; public let vocabSHA256: String
    public let library: FactTemplateLibrary; public let finders: [Finder]; public let router: FactRouterConfig
    public let levelMap: FactLevelMap?                        // level-map.json when pinned (1.36.0)
    public let qualityLevels: FactLevelResolution             // the levels routed (bins mode applies the rules)
    public let defaultQualityLevels: FactLevelResolution      // every kind at the default level
    public var members: [Member] { get }         // pass order: finders, variants, seeds
    public init(directory: URL, runtime: String, thresholdMode: FactRouterThresholdMode? = nil) throws   // at the default levels
    public func applyingQualityLevels(_ levels: [String: Int]) throws -> FactFinderPackage   // kind -> level (1.36.0)
    public var qualityLevelReport: String { get }   // "no level map (...)", "not applied (curves mode)", "fallback <text>"
    public static func qualityLevelReport(levelMap: FactLevelMap?, mode: FactRouterThresholdMode,
                                          resolution: FactLevelResolution) -> String
    public var qualityLevelIdentity: String { get }  // appliedDifference from the defaults; "" in curves mode
    public static func levelMap(directory: URL, pinned: String?, router: FactRouterConfig) throws -> FactLevelMap?
    public static let levelMapFileName: String       // "level-map.json"
    public let finderLoop: FactFinderLoopParameters?          // finder_loop.json when pinned by finder_loop_sha256 (§ Finder loop)
    public static let finderLoopFileName: String     // "finder_loop.json"
}
public struct GliclassMemberManifest: Decodable, Sendable {
    public static let architectureName: String   // "gliclass-finder-member-v1"
    public static let fileName: String           // "member_manifest.json"
    public let labels: [String]; public let maxLabels: Int; public let sequenceLength: Int; public let temperature: Double
    public let classTokenPooling: GliclassClassTokenPooling   // 6.0.0: required (schema_version 2); the shape carries it
    public let textFeatures: Bool
    public static func forPackage(_ descriptor: ModelPackageDescriptor, runtime: String) throws -> GliclassMemberManifest
    public init(directory: URL, runtime: String) throws
    public var shape: GliclassRuntimeShape { get }
}
public struct ArcticMemberOutput: Decodable, Sendable, Equatable {
    public let name: String; public let width: Int; public let heads: [ArcticMemberOutputHead]
    public init(name: String, width: Int, heads: [ArcticMemberOutputHead])
}
public struct ArcticMemberOutputHead: Decodable, Sendable, Equatable {
    public let name: String; public let width: Int; public let columns: [Int]
    public init(name: String, width: Int, columns: [Int])
}
public struct ArcticMemberManifest: Decodable, Sendable {
    public let output: ArcticMemberOutput?
    public static let architectureName: String   // "arctic-finder-member-v1"
    public static let fileName: String           // "member_manifest.json"
    public let headHiddenSize: Int; public let temperature: Double
    public let sequenceLengths: [Int]   // effective list; schema 1: [512]
    public init(directory: URL) throws   // the validating entry point (schema, strict integer literals, order)
    public var labels: [String] { get }
    public var routingLabels: [RuntimeLabel] { get }   // ids "categories/<template>"
}
public struct RuntimeFactFinders: FactTemplateSelector {   // one pass per seed member
    public var spanBudget: Int { get }   // package budget
    public typealias Classify = @Sendable (String, FactFinderMember, ClassificationRequest) async throws -> RuntimeClassification
    public init(package: FactFinderPackage, classify: @escaping Classify) throws   // member: the seed's directory name
    public init(package: FactFinderPackage, descriptors: [String: ModelPackageDescriptor],
                manager: ModelRuntimeManager) throws
    public static func rewrite(_ text: String) -> String
}
extension ArcticSelectorManifest {   // the standalone Arctic package
    public static func findings(categories: [String: Double], variants: [String: [String: Double]],
                                threshold: Double, topK: Int?) throws -> [FactTemplateFinding]
}
```

```rust
// fact_extraction_kit_providers
pub mod selector_package {
    pub const GLICLASS_V1_ARCHITECTURE: &str; pub const GLICLASS_V1_REFUSAL: &str;
    pub const FINDERS_V1_ARCHITECTURE: &str; pub const FINDERS_V1_REFUSAL: &str;
    pub fn selector_package_architecture(directory: &Path) -> Result<String, String>;
    pub fn installed_template_library(directory: &Path) -> Result<FactTemplateLibrary, String>;
}
pub mod fact_finders {
    pub const FACT_FINDERS_ARCHITECTURE: &str; pub const FINDER_NAMES: [&str; 2];
    pub struct FactFinderSeed { pub name: String, pub directory: PathBuf,
        pub gliclass: Option<GliclassMemberManifest>, pub arctic: Option<ArcticMemberManifest> }
    pub struct FactFinderVariant { pub id: String, pub kind: FactFinderMember, pub seeds: Vec<FactFinderSeed> }
    pub struct FactFinder { pub name: String, pub labels: Vec<String>, pub label_texts: BTreeMap<String, String>,
        pub variants: Vec<FactFinderVariant>, pub router: FactRouterGroup }
    impl FactFinder { pub fn gliclass_labels(&self) -> Vec<RuntimeLabel>; }
    pub struct FactFinderPackage { pub directory: PathBuf, pub template_sha256: String, pub manifest_sha256: String,
        pub span_budget: usize,
        pub vocab_sha256: String, pub library: FactTemplateLibrary, pub finders: Vec<FactFinder>, pub router: FactRouterConfig,
        pub level_map: Option<FactLevelMap>, pub quality_levels: FactLevelResolution,
        pub default_quality_levels: FactLevelResolution,   // 1.36.0
        pub finder_loop: Option<FactFinderLoopParameters> }   // finder_loop.json when pinned (§ Finder loop)
    pub const LEVEL_MAP_FILE: &str;   // "level-map.json" (1.36.0)
    pub const FINDER_LOOP_FILE: &str;   // "finder_loop.json"
    pub struct FactFinderMemberRef<'a> { pub finder: &'a FactFinder, pub variant: &'a FactFinderVariant, pub seed: &'a FactFinderSeed }
    impl FactFinderPackage { pub fn load(directory: &Path, threshold_mode: Option<FactRouterThresholdMode>)
            -> Result<Self, String>;   // at the default levels; each GLiClass member by its own manifest runtime
        pub fn members(&self) -> Vec<FactFinderMemberRef<'_>>;   // pass order
        // 1.36.0, Swift's applyingQualityLevels, qualityLevelReport, qualityLevelIdentity, levelMap(directory:pinned:router:)
        pub fn with_quality_levels(self, levels: &BTreeMap<String, u8>) -> Result<Self, String>;
        pub fn quality_level_report(&self) -> String;
        pub fn quality_level_report_for(level_map: Option<&FactLevelMap>, mode: FactRouterThresholdMode,
                                        resolution: &FactLevelResolution) -> String;
        pub fn quality_level_identity(&self) -> String;
        pub fn level_map(directory: &Path, pinned: Option<&str>, router: &FactRouterConfig)
            -> Result<Option<FactLevelMap>, FactExtractionError>; }
    pub type FinderClassify = dyn Fn(&str, FactFinderMember, &ClassificationRequest) -> Result<RuntimeClassification, RuntimeFailure> + Send + Sync;   // the seed's directory name
    pub struct FactFinderSelector;  // impl FactTemplateSelector, one pass per seed member
    impl FactFinderSelector { pub fn new(package: FactFinderPackage, classify: Arc<FinderClassify>) -> Result<Self, String>; }
}
pub mod gliclass_member {
    pub const MEMBER_MANIFEST: &str; pub const GLICLASS_MEMBER_ARCHITECTURE: &str;
    pub struct GliclassMemberManifest { pub class_token_pooling: ClassTokenPooling, pub text_features: bool, /* the other member manifest fields */ }   // 6.0.0
    impl GliclassMemberManifest { pub fn load(directory: &Path, runtime: &str) -> Result<Self, String>; pub fn shape(&self) -> GliclassRuntimeShape; }
    pub fn rewrite_source(text: &str) -> String;
    pub fn onnx_gliclass_member_files(directory: &Path) -> Result<Vec<String>, String>;
    pub fn load_gliclass_finder_member(directory: &Path) -> Result<GliclassMemberManifest, String>;
}
pub fn load_onnx_gliclass_member(directory: &Path) -> Result<GliclassRuntimeBackend, RuntimeFailure>;
pub struct OnnxGliclassBackendFactory;   // impl ModelRuntimeBackendFactory
pub mod arctic_selector {
    pub const ARCTIC_MEMBER_ARCHITECTURE: &str;
    pub struct ArcticHead { pub labels: Vec<String>, pub kind: String }
    pub struct ArcticMemberManifest { pub output: Option<ArcticMemberOutput>, /* other member manifest fields */ }   // Deserialize and load both validate
    impl ArcticMemberManifest { pub fn load(directory: &Path) -> Result<Self, String>; pub fn labels(&self) -> &[String];
        pub fn sequence_lengths(&self) -> &[usize];   // effective list; schema 1: [512]
        pub fn routing_labels(&self) -> Vec<RuntimeLabel>; }   // ids the JSON pair ["categories", template]
    pub struct ArcticMemberOutput { pub name: String, pub width: i64, pub heads: Vec<ArcticMemberOutputHead> }
    pub struct ArcticMemberOutputHead { pub name: String, pub width: i64, pub columns: [i64; 2] }   // [start, end)
    pub fn template_directory_digest(directory: &Path) -> Result<String, String>;
    pub fn arctic_findings(categories: &BTreeMap<String, f64>, variants: &BTreeMap<String, BTreeMap<String, f64>>,
                           threshold: f64, top_k: Option<usize>) -> Result<Vec<FactTemplateFinding>, FactExtractionError>;
}
pub struct OnnxArcticMember;   // an arctic-finder-member-v1 member on its ONNX form
impl OnnxArcticMember {
    pub fn load(directory: &Path) -> Result<Self, RuntimeFailure>;   // a refusal is ResourceDenied; a folder,
        // manifest or digest failure is AssetMismatch; any other slot failure passes through unchanged
    pub fn labels(&self) -> &[String];
    pub fn input_ids(&self, text: &str) -> Result<Vec<u32>, RuntimeFailure>;   // [CLS] … [SEP]
    pub fn score_heads(&self, text: &str) -> Result<BTreeMap<String, BTreeMap<String, f64>>, RuntimeFailure>;
    pub fn unload(&self);
}
pub fn onnx_arctic_member_files(directory: &Path) -> Result<Vec<String>, String>;
pub struct OnnxArcticSelector;   // the standalone arctic-cls-multihead-v1 selector on ONNX Runtime; impl FactSpanListSelector
impl OnnxArcticSelector {
    pub fn load(directory: &Path, expected_template_sha256: &str) -> Result<Self, RuntimeFailure>;
        // failures as OnnxArcticMember::load's
    pub fn input_ids(&self, text: &str) -> Result<Vec<u32>, RuntimeFailure>;   // [CLS] … [SEP]
    pub fn check_source_window(&self, text: &str) -> Result<(), FactExtractionError>;
    pub fn score_heads(&self, text: &str) -> Result<BTreeMap<String, BTreeMap<String, f64>>, RuntimeFailure>;   // RequestLimitExceeded past 512 ids
    pub fn findings(&self, categories: &BTreeMap<String, f64>, variants: &BTreeMap<String, BTreeMap<String, f64>>)
        -> Result<Vec<FactTemplateFinding>, FactExtractionError>;   // the manifest's threshold and top_k
    pub fn unload(&self);
}
// the checks load runs before it opens the graph, with no session: the folder's files in order
// (selector_manifest.json, templates/<name>, vocab.txt, model.onnx, its external weights,
// model.onnx.export-receipt.json when present); a missing model.onnx gives the assetMismatch text,
// a symlink, directory or FIFO at the receipt path gives the unsupportedPackage text
pub fn onnx_arctic_selector_files(directory: &Path, expected_template_sha256: &str) -> Result<Vec<String>, String>;

#[cfg(any(test, feature = "test-support"))]   // builders for other crates' tests; no product code uses them
pub mod test_support {
    pub fn model_naming_weights(location: &str) -> Vec<u8>;   // an ONNX model whose one initializer names `location`
    pub mod onnx_protobuf {
        pub fn varint(value: u64) -> Vec<u8>;
        pub fn integer(field: u64, value: u64) -> Vec<u8>;
        pub fn delimited(field: u64, value: &[u8]) -> Vec<u8>;
    }
    pub struct StandaloneSelectorStandIn { /* private */ }
    impl StandaloneSelectorStandIn {
        // A threshold outside (0, 1), including NaN, or top_k zero gives "selector threshold or top_k out of range".
        pub fn new(vocab: &Path, threshold: Option<f64>, top_k: Option<usize>) -> Result<Self, String>;
        pub fn check_source_window(&self, text: &str) -> Result<(), FactExtractionError>;
        pub fn findings(&self, categories: &BTreeMap<String, f64>, variants: &BTreeMap<String, BTreeMap<String, f64>>)
            -> Result<Vec<FactTemplateFinding>, FactExtractionError>;
        pub fn split(&self, text: &str, maximum_content_tokens: usize) -> Result<Vec<FactTemplateSourceSpan>, FactExtractionError>;
    }
    pub struct OnnxSelectorFolder { pub manifest: Value, pub inputs: Vec<String>, pub output: String,
        pub shape: Vec<u64>, pub constants: Vec<f32>, pub model: bool }   // impl Default: a three-head, 7-wide selector
    impl OnnxSelectorFolder {
        pub fn write(&self, directory: &Path) -> String;   // a standalone selector folder; returns its template digest
    }
}
```

`GliclassSelectorManifest`, `RuntimeGliclassFactSelector`, `GliclassFactSelector`
and the `gliclass_selector` module are gone: a `gliclass-template-selector-v1`
package is refused with `gliclassV1Refusal` / `GLICLASS_V1_REFUSAL`, a
`kgf-finders-v1` package with `findersV1Refusal` / `FINDERS_V1_REFUSAL`. The
package layout, rules and refusal families are in the specification section
"Finder router package"; each seed member gets its own descriptor. The product activation (Swift `ProcessModelRuntime`, Rust
AriaMcpKit `selected_extractor`) reads `SelectorTemplatePackage.architecture` /
`selector_package_architecture`; a finder member's descriptor is
`gliclass-coreai` / `gliclass-onnx` (GLiClass) or
`arctic-finder-member-coreai` / `arctic-finder-member-v1` (Arctic). Rust matches `arctic-finder-member-v1` on its ONNX
form only (`OnnxArcticMember`, `model.onnx`) and refuses a member folder that holds `selector.aimodel` as
`unsupportedPackage`, before the load; the host registration discards the refusal text (`arctic finder member is the
Core AI form (selector.aimodel); this port does not run it (Swift on coreai only)`), so callers see only
`unsupportedPackage`. Swift alone runs the Core AI form (`arctic-finder-member-coreai`). Rust runs the standalone
`arctic-cls-multihead-v1` selector on ONNX Runtime only (`OnnxArcticSelector`); a folder without `model.onnx` is
`assetMismatch`.

`onnx_arctic_member_files` and `onnx_gliclass_member_files` list the member manifest, `model.onnx`,
the tokenizer file and the external weights named by the graph. `load_gliclass_finder_member` checks
those files and the ONNX manifest keys without opening a session. `load_onnx_gliclass_member` returns
`unsupportedPackage` for a missing runtime or invalid manifest keys, `assetMismatch` for missing files,
a corrupt model or insufficient logits width, and `unavailableBackend` if ONNX Runtime cannot start.

A `gliclass-onnx` member's graph (Rust only) takes Float16 `input_high`, `input_mid`, `input_low`, `attention_mask`
[1, L], `label_pool` [1, `max_labels`, L] and, exactly when the manifest's `text_features` is true, Float16
`text_mask` [1, L] (L is `sequence_length`), listed in that order in the manifest's `inputs`. `text_mask` is 1 from
the window's `<<SEP>>` through its last real token and 0 elsewhere. A manifest whose `inputs` do not match its
`text_features` is `unsupportedPackage`; a graph whose inputs do not match it is `assetMismatch`. The rules are in the
specification section "Finder router package", **Rust ONNX GLiClass member**.

## Finder loop

```swift
// FactExtractionKitProviders
public struct FactFinderLoopParameters: Sendable, Equatable {
    public enum PeakMode: String, Sendable, CaseIterable { case height, zscore }
    public enum ShrinkSides: String, Sendable, CaseIterable { case left, right, both }
    public enum DropRule: String, Sendable, CaseIterable { case step, peak }
    public let referenceCommit: String
    public let windowTokens: Int; public let stepWords: Int; public let trimWords: Int
    public let payloadBudget: Int; public let maxTargets: Int
    public let peakMode: PeakMode; public let peakHeight: Double; public let peakProminence: Double; public let peakZ: Double
    public let shrinkSides: ShrinkSides; public let dropRule: DropRule; public let drop: Double
    public init(data: Data) throws   // invalidRequest("invalid finder loop parameters: <reason>")
}
public struct FactFinderLoopWord: Sendable, Equatable { public let start: Int; public let end: Int }      // scalar offsets
public struct FactFinderLoopWindow: Sendable, Hashable { public let lo: Int; public let hi: Int }        // words [lo, hi)
public struct FactFinderLoopPeak: Sendable, Equatable { public let kind: String; public let window: Int; public let score: Double }
public struct FactFinderLoopAsk: Sendable, Equatable { public let lo: Int; public let hi: Int; public let score: Double }
public struct FactFinderLoopShrink: Sendable, Equatable {
    public let kind: String; public let window: Int; public let asks: [FactFinderLoopAsk]; public let result: FactFinderLoopAsk
}
public struct FactFinderLoopBlock: Sendable, Equatable {
    public let kind: String; public let start: Int; public let end: Int; public let lo: Int; public let hi: Int; public let targets: Int
}
public struct FactFinderLoopPayload: Sendable, Equatable {
    public let kind: String; public let pieces: [FactFinderLoopWindow]; public let text: String
    public let inputTokens: Int; public let targets: Int
    public var oversize: Bool { get }      // bit 0 of its flag bitmap: inputTokens > payloadBudget
    public var overTargets: Bool { get }   // bit 1: targets > maxTargets
}
public struct FactFinderLoopResult: Sendable, Equatable {
    public let words: [FactFinderLoopWord]; public let firstWave: [FactFinderLoopWindow]; public let peaks: [FactFinderLoopPeak]
    public let shrink: [FactFinderLoopShrink]; public let blocks: [FactFinderLoopBlock]
    public let leftOut: [String: Int]; public let payloads: [FactFinderLoopPayload]
}
public enum FactFinderLoop {
    public static let eps: Double      // 1e-9
    public static let joiner: String   // " ... "
    public static func words(text: String) -> [FactFinderLoopWord]
    public static func firstWave(text: String, words: [FactFinderLoopWord], windowTokens: Int, stepWords: Int,
                                 finderTokens: (String) throws -> Int) throws -> [FactFinderLoopWindow]
    public static func peaks(scores: [[String: Double]], parameters: FactFinderLoopParameters) -> [FactFinderLoopPeak]
    public static func shrink(peaks: [FactFinderLoopPeak], windows: [FactFinderLoopWindow], parameters: FactFinderLoopParameters,
                              score: ([FactFinderLoopWindow]) async throws -> [[String: Double]]) async throws -> [FactFinderLoopShrink]
    public static func blocks(words: [FactFinderLoopWord], shrinks: [FactFinderLoopShrink]) -> [FactFinderLoopBlock]
    public static func pack(text: String, blocks: [FactFinderLoopBlock], parameters: FactFinderLoopParameters,
                            inputTokens: (String, String) throws -> Int) throws -> [FactFinderLoopPayload]   // (kind, text)
    public static func run(text: String, parameters: FactFinderLoopParameters, leftOutKinds: Set<String>,
                           score: ([FactFinderLoopWindow]) async throws -> [[String: Double]],
                           finderTokens: (String) throws -> Int,
                           inputTokens: (String, String) throws -> Int) async throws -> FactFinderLoopResult
}
```

```rust
// fact_extraction_kit_providers::fact_finder_loop (no feature gate)
pub const EPS: f64;        // 1e-9
pub const JOINER: &str;    // " ... "
pub enum FactFinderPeakMode { Height, Zscore }
pub enum FactFinderShrinkSides { Left, Right, Both }
pub enum FactFinderDropRule { Step, Peak }
#[derive(Clone, Debug, PartialEq)]
pub struct FactFinderLoopParameters { pub reference_commit: String, pub window_tokens: usize, pub step_words: usize,
    pub trim_words: usize, pub payload_budget: usize, pub max_targets: usize, pub peak_mode: FactFinderPeakMode,
    pub peak_height: f64, pub peak_prominence: f64, pub peak_z: f64, pub shrink_sides: FactFinderShrinkSides,
    pub drop_rule: FactFinderDropRule, pub drop: f64 }
impl FactFinderLoopParameters { pub fn from_json(bytes: &[u8]) -> Result<Self, FactExtractionError>; }
pub struct FactFinderLoopWord { pub start: usize, pub end: usize }
pub struct FactFinderLoopWindow { pub lo: usize, pub hi: usize }   // Hash
pub struct FactFinderLoopPeak { pub kind: String, pub window: usize, pub score: f64 }
pub struct FactFinderLoopAsk { pub lo: usize, pub hi: usize, pub score: f64 }
pub struct FactFinderLoopShrink { pub kind: String, pub window: usize, pub asks: Vec<FactFinderLoopAsk>, pub result: FactFinderLoopAsk }
pub struct FactFinderLoopBlock { pub kind: String, pub start: usize, pub end: usize, pub lo: usize, pub hi: usize, pub targets: usize }
pub struct FactFinderLoopPayload { pub kind: String, pub pieces: Vec<FactFinderLoopWindow>, pub text: String,
    pub input_tokens: usize, pub targets: usize, /* flag bitmap */ }
impl FactFinderLoopPayload { pub fn oversize(&self) -> bool; pub fn over_targets(&self) -> bool; }
pub struct FactFinderLoopResult { pub words: Vec<FactFinderLoopWord>, pub first_wave: Vec<FactFinderLoopWindow>,
    pub peaks: Vec<FactFinderLoopPeak>, pub shrink: Vec<FactFinderLoopShrink>, pub blocks: Vec<FactFinderLoopBlock>,
    pub left_out: BTreeMap<String, usize>, pub payloads: Vec<FactFinderLoopPayload> }
pub fn words(text: &str) -> Vec<FactFinderLoopWord>;
pub fn first_wave<F>(text: &str, words: &[FactFinderLoopWord], window_tokens: usize, step_words: usize, finder_tokens: F)
    -> Result<Vec<FactFinderLoopWindow>, FactExtractionError>
    where F: FnMut(&str) -> Result<usize, FactExtractionError>;
pub fn peaks(scores: &[BTreeMap<String, f64>], parameters: &FactFinderLoopParameters) -> Vec<FactFinderLoopPeak>;
pub fn shrink<S>(peaks: &[FactFinderLoopPeak], windows: &[FactFinderLoopWindow], parameters: &FactFinderLoopParameters, score: S)
    -> Result<Vec<FactFinderLoopShrink>, FactExtractionError>
    where S: FnMut(&[FactFinderLoopWindow]) -> Result<Vec<BTreeMap<String, f64>>, FactExtractionError>;
pub fn blocks(words: &[FactFinderLoopWord], shrinks: &[FactFinderLoopShrink]) -> Vec<FactFinderLoopBlock>;
pub fn pack<I>(text: &str, blocks: &[FactFinderLoopBlock], parameters: &FactFinderLoopParameters, input_tokens: I)
    -> Result<Vec<FactFinderLoopPayload>, FactExtractionError>
    where I: FnMut(&str, &str) -> Result<usize, FactExtractionError>;   // (kind, text)
pub fn run<S, F, I>(text: &str, parameters: &FactFinderLoopParameters, left_out_kinds: &BTreeSet<String>,
    score: S, finder_tokens: F, input_tokens: I) -> Result<FactFinderLoopResult, FactExtractionError>;   // bounds as above
```

The value types are Swift `Sendable` and `Equatable`, Rust `Clone`, `Debug`
and `PartialEq`. Offsets count Unicode scalars (Rust `char`s). The package
reads its parameters from a pinned `finder_loop.json`
(`FactFinderPackage.finderLoop` / `finder_loop`, file name
`finderLoopFileName` / `FINDER_LOOP_FILE`); unpinned, the file is not read and
the field is nil / `None`. Refusals, identical in both ports:
`invalidRequest("invalid finder loop parameters")` for a pinned file that is
unreadable or does not match `finder_loop_sha256`; `invalidRequest("invalid
finder loop parameters: <reason>")` from the parameter parse, whose reasons
and order are in the specification section "Finder loop" (Rust `load` returns
the same text as its `String` error); `invalidRequest("finder loop scores
differ from the windows asked")` from `shrink` and `run` when the score
closure returns another number of maps than windows asked. The product calls
none of this yet.

## GLiClass runtime (1.3.0)

```swift
// FactExtractionKitProviders
public enum GliclassClassTokenPooling: String, Sendable, Equatable, Decodable { case first, average }   // 6.0.0
public struct GliclassRuntimeShape: Sendable, Equatable {
    public let labelCapacity: Int; public let sequenceLength: Int; public let temperature: Double
    public let classTokenPooling: GliclassClassTokenPooling
    public init(labelCapacity: Int, sequenceLength: Int, temperature: Double, classTokenPooling: GliclassClassTokenPooling)   // 6.0.0: no default; replaces the three-argument init
    public static func forPackage(_ descriptor: ModelPackageDescriptor, runtime: String) throws -> GliclassRuntimeShape   // throws unsupportedPackage when the descriptor lists no member_manifest.json or an invalid one
}
public struct GliclassWindow: Sendable, Equatable { public let ids: [Int32]; public let labelSpans: [Range<Int>]; public let separator: Int }
public protocol GliclassWindowScorer: Sendable {
    func logits(for window: GliclassWindow) async throws -> [Float]
    func unload() async
}
public struct GliclassPromptTokens: Sendable, Equatable {
    public let open: Int32, close: Int32, label: Int32, separator: Int32, pad: Int32
    public let openToken: String, closeToken: String
    public var reservedMarkers: [String] { get }
}
public struct GliclassPromptEncoder: Sendable {
    public let tokens: GliclassPromptTokens
    public init(tokenizerURL: URL) throws
    public func ids(labels: [String], text: String) -> [Int32]
}
public enum GliclassPrompt {
    public static let reservedMarkers: [String]; public static let maximumWindows: Int
    public static func reservedMarker(in text: String) -> String?
    public static func reservedMarker(in text: String, among markers: [String]) -> String?
    public static func windows(ids: [Int32], specialMask: [Bool], limit: Int, separator: Int32) throws -> [[Int32]]
    public static func window(_ ids: [Int32], labelCount: Int, tokens: GliclassPromptTokens, textFeatures: Bool) throws -> GliclassWindow
}
public actor GliclassRuntimeBackend: ModelRuntimeBackend {
    public static let maximumTextBytes: Int
    public init(encoder: GliclassPromptEncoder, shape: GliclassRuntimeShape, textFeatures: Bool, scorer: any GliclassWindowScorer)
}
```

```rust
// fact_extraction_kit_providers::gliclass_runtime
pub const RESERVED_MARKERS: [&str; 4];
pub fn reserved_marker(text: &str) -> Option<&'static str>;
pub enum ClassTokenPooling { First, Average }   // 6.0.0; derives Clone, Copy, Debug, PartialEq, Eq. Deserialize is hand-written and accepts only the JSON strings "first" and "average", refusing every other value (an object such as {"first":null}, "First", null, a number or a bool)
pub struct GliclassRuntimeShape { pub label_capacity: usize, pub sequence_length: usize, pub temperature: f64, pub class_token_pooling: ClassTokenPooling }
impl GliclassRuntimeShape {
    pub fn for_package(descriptor: &ModelPackageDescriptor, runtime: &str) -> Result<Self, RuntimeFailure>;   // UnsupportedPackage when the descriptor lists no member_manifest.json or an invalid one
}
pub struct GliclassWindow { pub ids: Vec<u32>, pub label_spans: Vec<(usize, usize)>, pub separator: usize }
pub trait GliclassWindowScorer: Send { fn logits(&mut self, window: &GliclassWindow, cancelled: &AtomicBool) -> Result<Vec<f32>, RuntimeFailure>; }
pub fn prompt_ids<S: AsRef<str>>(tokenizer: &Tokenizer, labels: &[S], text: &str) -> Result<(Vec<u32>, Vec<u32>), RuntimeFailure>;
pub fn load_prompt_tokenizer(path: &Path) -> Result<Tokenizer, RuntimeFailure>;
pub fn classification_windows(ids: &[u32], special: &[u32], limit: usize, text_token_id: u32) -> Result<Vec<Vec<u32>>, RuntimeFailure>;
pub fn label_window(ids: Vec<u32>, label_count: usize, class_token_id: u32, text_token_id: u32, text_features: bool) -> Result<GliclassWindow, RuntimeFailure>;
pub fn label_pool(window: &GliclassWindow, pooling: ClassTokenPooling, length: usize) -> Vec<f32>;   // 6.0.0: row-major, label_spans.len() rows of length columns; the mode is the specification's Pooling rule. Returns no error. Precondition: every label span has start < end <= length; outside it the function may panic or produce wrong rows. Production callers guarantee the precondition through label_window
pub struct GliclassRuntimeBackend;  // impl ModelRuntimeBackend
impl GliclassRuntimeBackend { pub fn with_scorer(tokenizer: Tokenizer, shape: GliclassRuntimeShape, text_features: bool, scorer: Box<dyn GliclassWindowScorer>) -> Result<Self, RuntimeFailure>; }
```

```swift
// macOS with Core AI (1.13.0; 1.39.0 FactComputeUnit): the unit the asset prefers; nil = the package
// form's own (finder members .neuralEngine; the standalone Arctic package .gpu).
public struct CoreAIRuntimeClassifierFactory: ModelRuntimeBackendFactory {
    public init(modelURL: URL, tokenizerURL: URL, computeUnit: FactComputeUnit? = nil)
}
public struct CoreAIArcticSelectorFactory: ModelRuntimeBackendFactory {
    public init(directory: URL, computeUnit: FactComputeUnit? = nil)
}
```

```rust
// rust/providers (1.39.0): Default walks the compute ladder (a finder member prefers the engine, which this
// port lacks, so it starts at the GPU); on_device loads there only.
impl Default for GliclassRuntimeBackendFactory;
impl GliclassRuntimeBackendFactory { pub fn on_device(device: Device) -> Self; }
```

A finder member's Core AI graph is the fp16 engine form (specification
"Two finders", 1.13.0): the GLiClass scorer runs `embed_l<L>` then
`encode_l<L>`, the Arctic backend `main_l<L>` for each listed length (R-347). After asset validation and ModelRuntimeKit's Swift loader's missing-file
check succeed, model compilation walks the compute ladder from the preferred unit (§ Compute ladder). The finder
factories type their own asset-validation failures as `RuntimeFailure.assetMismatch`: the descriptor's file-coverage
check (including a missing asset), the GLiClass tokenizer, the Arctic standalone and member manifests, the Arctic
template library's bytes and digest, and the WordPiece vocabulary. The public manifest and template-library loaders
keep their own errors; only the factory boundary types them. The Rust `load_prompt_tokenizer` maps a tokenizer that
fails to load or configure the same way.

ModelRuntimeKit's Swift `CoreAIModelLoad` loader throws `RuntimeFailure.unavailableBackend` at once, on no unit, when
the model file is absent; the Tiny and the cross-encoder judges also use this loader and can receive that failure. The manager
rethrows any `RuntimeFailure` unchanged (R-169). Its unchanged catch-all maps thrown non-`RuntimeFailure` Swift load
errors to `unavailableBackend`, including errors thrown by Core AI compilation or `loadFunction` that the factory does
not type. An absent (nil) GLiClass function is already typed `unavailableBackend`. A finder member graph whose inputs
are neither of its id forms (a GLiClass `embed_l<L>`, an Arctic `main_l<L>`) fails the load as
`RuntimeFailure.assetMismatch`, which the manager rethrows unchanged; an absent (nil) standalone Arctic
`main` function is `unsupportedPackage`; a missing member graph is `assetMismatch` (R-347).
`NativeFactRuntimeBackendFactory` also throws `unavailableBackend` for a `gliclass-coreai`
descriptor when no classifier factory is configured. Placement is the load path, proven by a stack sample.
`CoreAIRuntimeClassifierFactory` and `GliclassRuntimeBackendFactory` both read the shape from the descriptor (a listed
`member_manifest.json`, 1.7.0) and refuse a reserved marker with `RuntimeFailure.reservedMarker` (ModelRuntimeKit 1.1.0).
The rules are in the specification section "GLiClass runtime".

## Judge stage (1.15.0; added 1.5.0)

```swift
// FactExtractionKit
public struct FactJudgeCandidate: Equatable, Sendable {
    public let template: String; public let variant: String?; public let fields: [String: String]
    public init(template: String, variant: String?, fields: [String: String])
}
/// The source's access posture for the judge's sensitivity gate (1.32.0): adjective raw values, vault-class flag.
public struct FactSourceAccess: Equatable, Hashable, Sendable {
    public let sensitivity: Int                  // 0 normal, 16 elevated, 32 restricted, 48 secret
    public let exportability: Int                // 0 private (the default), 32 public
    public let provenanceSensitivity: Int        // capture-time sensitivity, provenance bits 30-35 (1.33.0)
    public let vaultClass: Bool                  // vault-class: LocusKit operational bit 30 or the vault-import rule (1.35.0, 1.35.1)
    public init(sensitivity: Int, exportability: Int, provenanceSensitivity: Int, vaultClass: Bool)
    public static let localOnly: FactSourceAccess // a request built without a source: nothing may leave
    public var permitsLeavingDevice: Bool        // exportability 32, both sensitivities 0 or 16, not vault-class
}
public enum FactJudgeSource: String, Codable, Sendable { case local, jev }   // 1.32.0
public enum FactJudgment: Equatable, Sendable {  // 1.32.0
    case local(confidence: Double)               // on-device; the floor decides
    case jev(pTrue: Double, cut: Double)         // kept at or above cut, dropped below; the floor does not apply
    case unjudged                                // the parser's confidence stands
}
public protocol FactJudge: Sendable {
    /// The verdict; a value outside [0, 1], or any error but unavailable, fails the source as
    /// inferenceFailed; unavailable is passed on, so the source waits (1.17.0). A judge that sends text off the
    /// device checks `source` first (1.32.0).
    func judge(_ candidate: FactJudgeCandidate, spanText: String, source: FactSourceAccess) async throws -> FactJudgment
    /// Lets go of the model while not needed; default nothing (1.17.0).
    func releaseModel() async
}
// FactExtractionKitProviders
extension SelectedTinyFactExtractor {
    public init(spec:, executionIdentity: String? = nil, library:, selector:,
                judge: (any FactJudge)? = nil, generate:)
    public let judge: (any FactJudge)?
}
public struct FactJudgePackage: Sendable {
    public static let manifestName: String       // "judge_manifest.json"
    public static let stubArchitecture: String   // "stub-judge-v1"
    public static let crossEncoderArchitecture: String // "cross-encoder-judge-v1"
    public static let crossEncoderV2Architecture: String // "cross-encoder-judge-v2"
    public static let coreAIRuntime: String      // "coreai", this port's (1.15.0)
    public static let candleRuntime: String      // "candle", refused here by name (1.15.0)
    public static let onnxRuntime: String        // "onnx", refused here by name
    public static let schemaVersion: Int         // 2
    public let architecture: String
    public let runtime: String?                  // "coreai" for a model judge's package, nil for the stub (1.15.0)
    public let promptFormat: String; public let templateSHA256: String
    public let identity: String                  // SHA-256 of the manifest bytes
    public let directory: URL                    // 1.17.0
    public let filesSHA256: [String: String]     // every pinned file but the manifest (1.17.0)
    public let judge: any FactJudge
    public init(directory: URL, templateSHA256: String) throws
    public func freshJudge() throws -> any FactJudge   // a new judge over the validated files (1.17.0)
}
// FactExtractionKitProviders, measured peaks and the judge runtime (1.17.0)
// ModelPackageReceipt (export-receipt.json of a finder member or a judge) is ModelRuntimeKit's (MODELRUNTIMEKIT_INTERFACE)
public enum FactJudgeRuntime {
    public static let backendABI: String         // "fact-judge-v1"
    public static let taskRecipe: String         // "fact-judge-score-v1"
    public static let trueLabel: RuntimeLabel    // id and text "true"
    public static let inputLimit: Int            // 64 KiB
    public static let scoreSeconds: TimeInterval // 600
    public static func descriptor(package: FactJudgePackage) throws -> ModelPackageDescriptor   // RuntimeFailure
}
public struct RuntimeFactJudge: FactJudge {     // scores through the runtime manager
    public let descriptor: ModelPackageDescriptor
    public init(descriptor: ModelPackageDescriptor, manager: ModelRuntimeManager)
}
public actor FactJudgeRuntimeBackend: ModelRuntimeBackend { public init(judge: any FactJudge) }
public final class FactJudgeBackendRegistry: @unchecked Sendable {
    public init()
    public func register(_ package: FactJudgePackage, for packageID: String)
    public func package(for packageID: String) -> FactJudgePackage?
    public func judgeTemplateSHA256(for descriptor: ModelPackageDescriptor) -> String?   // 2.1.0: the package's templateSHA256, nil when unregistered
}
public struct StubFactJudge: FactJudge {
    public static let tableName: String          // "stub_judge_table.json"
    public init(tableData: Data) throws          // {"default_confidence", "entries": [{"template", "fields", "confidence"}]}
}
// FactExtractionKitProviders, the judge text helpers the cross-encoder and the package read
public enum BonsaiJudgeText {
    public static let tokenCap: Int              // 2047, a model judge's max_tokens bound
    public static func pythonStrip(_ text: String) -> String   // Python's str.strip()
}
// FactExtractionKitProviders, the cross-encoder judge: not gated on Core AI; only its Core AI scorers (internal, one
// for cross-encoder-judge-v1, one for cross-encoder-judge-v2) need macOS with Core AI, and they load the asset on
// the first chunk scored, preferring the manifest's start_chip unit (the Neural Engine when absent).
public enum CrossEncoderPromptFormat: String, Sendable, Equatable, CaseIterable {   // rawValue: the format id
    case chunkmaxV1 = "cross-encoder-nli-chunkmax-v1"
    case chunkmaxV2 = "cross-encoder-nli-chunkmax-v2"   // v1's rendering, with the CJK sentence enders
}
public enum CrossEncoderJudgeText {              // the lab's rendering, pure strings over a token count
    public static let promptFormat: String       // "cross-encoder-nli-chunkmax-v1"
    public static let chunkTokens: Int           // 400
    public static func claim(_ candidate: FactJudgeCandidate) -> String   // json.dumps, sort_keys, ensure_ascii=True
    public static func lengthRefusal(tokens: Int, maxTokens: Int) -> String?   // tokens: the claim's plus the pair's 3 specials
    public static func splitSentences(_ text: String) -> [String]   // chunkmax-v1
    public static func splitSentences(_ text: String, format: CrossEncoderPromptFormat) -> [String]
    public static func packChunks(_ sentences: [String], size: Int, count: (String) -> Int) -> [String]
}
public enum CrossEncoderJudgeMath {              // pure arithmetic around the model
    public static func rung(for length: Int, rungs: [Int]) -> Int   // the smallest rung >= length (ascending rungs)
    public static func probability(scores: [Double], labels: Int, supportIndex: Int) throws -> Double
        // softmax over scores[0..<labels] at supportIndex, in Double; inferenceFailed("cross-encoder judge: P(true) is not a probability")
}
public struct CrossEncoderTokenizer: Sendable {
    public init(url: URL) throws                 // invalidRequest("cross-encoder judge tokenizer is invalid")
    public func encode(_ text: String) -> [Int32]   // no specials added
    public func pairIDs(_ premise: String, _ claim: String, maxTokens: Int) -> [Int32]   // [CLS] premise [SEP] claim [SEP], only the premise cut
}
public protocol CrossEncoderPairScorer: Sendable {   // the model seam: one pair, padded to its rung (v2) or max_tokens (v1)
    func pTrue(inputIDs: [Int32], attentionMask: [Float]) async throws -> Double
}
public actor CrossEncoderJudge: FactJudge {
    public init(tokenizer: CrossEncoderTokenizer, scorer: any CrossEncoderPairScorer, maxTokens: Int)   // chunkmax-v1, rungs [maxTokens]
    public init(tokenizer: CrossEncoderTokenizer, scorer: any CrossEncoderPairScorer, maxTokens: Int,
                format: CrossEncoderPromptFormat, rungs: [Int])   // rungs ascending, the last maxTokens
    public func score(_ candidate: FactJudgeCandidate, spanText: String) async throws -> Double   // the maximum over the chunks
}
```

```rust
// fact_extraction_kit
pub struct FactJudgeCandidate { pub template: String, pub variant: Option<String>, pub fields: BTreeMap<String, String> }
pub struct FactSourceAccess { pub sensitivity: i64, pub exportability: i64, pub provenance_sensitivity: i64,
                              pub vault_class: bool }   // 1.32.0; provenance_sensitivity 1.33.0; vault_class 1.35.0
impl FactSourceAccess { pub const LOCAL_ONLY: Self; pub fn permits_leaving_device(&self) -> bool; }  // Default = LOCAL_ONLY
pub enum FactJudgeSource { Local, Jev }          // serde lowercase; Default Local (1.32.0)
pub enum FactJudgment { Local { confidence: f64 }, Jev { p_true: f64, cut: f64 }, Unjudged }   // 1.32.0
pub trait FactJudge: Send + Sync {
    fn judge(&self, candidate: &FactJudgeCandidate, span_text: &str, source: &FactSourceAccess)
        -> Result<FactJudgment, FactExtractionError>;   // 1.32.0
    fn release_model(&self) {}   // 1.17.0: let go of the model while not needed (RuntimeFactJudge unloads its backend)
}
// fact_extraction_kit_providers
impl SelectedTinyFactExtractor {
    pub fn with_judge(self, judge: Arc<dyn FactJudge>, default_cut: Option<f64>) -> Self;
    pub fn replacing_judge(self, judge: Arc<dyn FactJudge>) -> Self;   // 1.32.0: same default cut and identity
    pub fn judge(&self) -> Option<Arc<dyn FactJudge>>;                 // 1.32.0
}
pub const BELOW_JEV_CUT_REASON: &str;            // "below_jev_cut" (selected_tiny_fact_extractor, 1.32.0)
// fact_extraction_kit_providers::fact_judge_package (not feature-gated)
pub const JUDGE_MANIFEST_NAME: &str; pub const STUB_JUDGE_ARCHITECTURE: &str; pub const STUB_JUDGE_TABLE_NAME: &str;
pub const JUDGE_MANIFEST_SCHEMA_VERSION: i64;  // 2 (i64 since 1.16.0: a negative or over-range value is the unsupported-version refusal, as in Swift); re-exported at the crate root
pub const CROSS_ENCODER_ARCHITECTURE: &str;      // "cross-encoder-judge-v1"; not re-exported
pub const CROSS_ENCODER_V2_ARCHITECTURE: &str;   // "cross-encoder-judge-v2", runs on onnx; not re-exported
pub const JUDGE_RUNTIME_CANDLE: &str; pub const JUDGE_RUNTIME_COREAI: &str;            // 1.15.0, re-exported
pub const JUDGE_RUNTIME_ONNX: &str;              // "onnx", the cross-encoder's runtime; re-exported
pub struct FactJudgePackage {
    pub architecture: String, pub runtime: Option<String>, pub prompt_format: String,
    pub template_sha256: String, pub identity: String,
    pub directory: PathBuf, pub files_sha256: BTreeMap<String, String>,   // 1.17.0
    pub judge: Arc<dyn FactJudge>, pub loader: FactJudgeLoader,            // loader 1.17.0
}
impl FactJudgePackage { pub fn load(directory: &Path, expected_template_sha256: &str) -> Result<Self, FactExtractionError>; }
#[derive(Clone, Debug)] pub struct FactJudgeLoader;   // private fields (1.17.0); re-exported
impl FactJudgeLoader { pub fn load(&self) -> Result<Arc<dyn FactJudge>, WalkFailure<FactExtractionError>>; }
    // the model judge's walk ending as it is: Refused or NoRung with the walk's reasons; Failed for any other load
    // failure (files that differ before the model is read, a bad tokenizer, a failed rung, the stub's bad table)
// model_runtime_kit::export_receipt::ModelPackageReceipt (the receipt of a finder member or a judge) is ModelRuntimeKit's (MODELRUNTIMEKIT_INTERFACE)
// fact_extraction_kit_providers::fact_judge_runtime (1.17.0; not feature-gated)
pub const BACKEND_ABI: &str; pub const TASK_RECIPE: &str; pub const TRUE_LABEL: &str;
pub const INPUT_LIMIT: usize; pub const SCORE_MILLIS: i64;
pub fn descriptor(package: &FactJudgePackage) -> Result<ModelPackageDescriptor, RuntimeFailure>;
// Compiles through the fact-extraction host registration with the supplied template digest. A descriptor
// failure passes through; otherwise announce receives each start and the result holds one outcome per unit.
pub fn compile_judge(package: &FactJudgePackage, judge_template_sha256: &str, units: &[ModelComputeUnit],
                     announce: impl Fn(&str, ModelComputeUnit) + 'static) -> Result<Vec<ModelUnitCompile>, RuntimeFailure>;
pub struct RuntimeFactJudge { pub descriptor: ModelPackageDescriptor, /* private */ }   // impl FactJudge
impl RuntimeFactJudge { pub fn new(descriptor: ModelPackageDescriptor, manager: Arc<ModelRuntimeManager>, owner_id: String) -> Self; }
pub struct FactJudgeRuntimeBackend;               // impl ModelRuntimeBackend
impl FactJudgeRuntimeBackend { pub fn new(judge: Arc<dyn FactJudge>) -> Self; }
pub struct FactJudgeBackendRegistry;              // const fn new(); register(package, package_id); backend(descriptor); judge_template_sha256(descriptor) (2.1.0)
pub struct StubFactJudge;  // private fields; impl FactJudge
impl StubFactJudge { pub fn new(table: &[u8]) -> Result<Self, FactExtractionError>; }
// fact_extraction_kit_providers::bonsai_judge_text (not feature-gated)
pub const BONSAI_TEXT_TOKEN_CAP: usize;          // 2047, a model judge's max_tokens bound
pub fn is_python_space(c: char) -> bool; pub fn python_strip(text: &str) -> &str;
// fact_extraction_kit_providers::cross_encoder_judge_text (not feature-gated)
pub const CROSS_ENCODER_PROMPT_FORMAT: &str;     // "cross-encoder-nli-chunkmax-v1"
pub const CROSS_ENCODER_PROMPT_FORMAT_V2: &str;  // "cross-encoder-nli-chunkmax-v2"
pub enum CrossEncoderPromptFormat { ChunkmaxV1, ChunkmaxV2 }   // Clone, Copy, Debug, PartialEq, Eq; declared in pub mod
                                                 // cross_encoder_prompt_format, re-exported here; ChunkmaxV2: v1's rendering with the CJK enders
impl CrossEncoderPromptFormat { pub fn id(self) -> &'static str; }   // "cross-encoder-nli-chunkmax-v1" / "-v2"
pub const CHUNK_TOKENS: usize;                   // 400
pub const PAIR_SPECIALS: usize;                  // 3: [CLS] A [SEP] B [SEP]
pub fn claim(candidate: &FactJudgeCandidate) -> String;   // json.dumps, sort_keys, ensure_ascii=True
pub fn split_sentences(text: &str, format: CrossEncoderPromptFormat) -> Vec<String>;
pub fn pack_chunks(sentences: &[String], size: usize, count: impl Fn(&str) -> usize) -> Vec<String>;
pub fn length_refusal(tokens: usize, max_tokens: usize) -> Option<String>;   // tokens: the claim's plus PAIR_SPECIALS
pub fn padded_feed(ids: &[u32], max_tokens: usize, pad_id: u32) -> (Vec<i64>, Vec<i64>);   // (input_ids, attention_mask)
// fact_extraction_kit_providers::cross_encoder_judge (not feature-gated; not re-exported)
pub trait CrossEncoderScorer: Send + Sync {      // declared in pub mod cross_encoder_scorer, re-exported here;
                                                 // the model seam: one pair padded to max_tokens, its P(true)
    fn p_true(&self, input_ids: &[i64], attention_mask: &[i64]) -> Result<f64, FactExtractionError>;
}
pub struct CrossEncoderTokenizer;                // private fields
impl CrossEncoderTokenizer {
    pub fn load(path: &Path) -> Result<Self, FactExtractionError>;   // InvalidRequest("cross-encoder judge tokenizer is invalid")
    pub fn encode(&self, text: &str) -> Vec<u32>;   // no specials added
    pub fn pair_ids(&self, premise: &str, claim: &str, max_tokens: usize) -> Vec<u32>;
}
pub struct CrossEncoderJudge;                    // private fields; impl FactJudge; renders cross-encoder-nli-chunkmax-v2
impl CrossEncoderJudge {
    pub fn new(tokenizer: CrossEncoderTokenizer, scorer: Arc<dyn CrossEncoderScorer>, max_tokens: usize) -> Self;
    pub fn lazy(tokenizer: CrossEncoderTokenizer,
                loader: impl Fn() -> Result<Arc<dyn CrossEncoderScorer>, FactExtractionError> + Send + Sync + 'static,
                max_tokens: usize) -> Self;   // the scorer made on the first chunk scored; a failed load is kept
    pub fn load(model: &Path, tokenizer: &Path, max_tokens: usize,
                open: impl FnOnce(&Path) -> Result<Arc<dyn CrossEncoderScorer>, WalkFailure<FactExtractionError>>,
                verify: impl FnOnce() -> Result<(), WalkFailure<FactExtractionError>>)
                -> Result<Self, WalkFailure<FactExtractionError>>;
        // the tokenizer loads (its error is Failed), verify runs, then open builds the scorer over model.onnx, all
        // before load returns; verify's and open's endings come back as they are
    pub fn score(&self, candidate: &FactJudgeCandidate, span_text: &str) -> Result<f64, FactExtractionError>;   // the maximum over the chunks
}
// fact_extraction_kit_providers::onnx_cross_encoder (not feature-gated; not re-exported)
pub struct OnnxCrossEncoder;                     // private fields; impl CrossEncoderScorer
impl OnnxCrossEncoder {
    pub fn load(model: &Path, start: ModelComputeUnit, vitisai: Option<&JudgeVitisai>)
        -> Result<Self, WalkFailure<FactExtractionError>>;
        // ORT through onnx_runtime_lib::initialize(None); the session through ModelRuntimeKit's walk from `start`
        // (placement "cross-encoder judge"), the NPU rung registering VitisAI with the package's vitisai options
        // (JudgeVitisai is crate-internal: a caller outside the crate passes None); a runtime that does not
        // initialize is NoRung with ONNX Runtime's reason, before any walk; a failed session rung is
        // Failed(InvalidRequest("cross-encoder judge: <reason>")); a refused walk (a Neural Engine refusal, or the GPU barred after one) is Refused and a walk with no rung (every rung
        // absent) is NoRung, each with the walk's reasons. The package's lazy judge reads Refused and NoRung as
        // Unavailable("cross-encoder judge: <reasons>"); the runtime backend's load reads them through
        // runtime_failure_for_walk (FACTEXTRACTIONKIT_SPEC § The judge through the runtime)
}
pub struct CrossEncoderV2Head { pub scores_columns: usize, pub labels: usize, pub support_index: usize }
pub struct OnnxCrossEncoderV2;                   // private fields; impl CrossEncoderScorer (pub mod onnx_cross_encoder_v2)
impl OnnxCrossEncoderV2 {
    pub fn load(model: &Path, max_tokens: usize, head: CrossEncoderV2Head, start: ModelComputeUnit,
                vitisai: Option<&JudgeVitisai>) -> Result<Self, WalkFailure<FactExtractionError>>;
        // the v2 head's session through the same walk and endings as OnnxCrossEncoder::load; CrossEncoderV2Head
        // (pub mod cross_encoder_v2_head) is the manifest's v2 head as the package read it
}
// fact_extraction_kit_providers::cross_encoder_session_signature (not feature-gated; not re-exported)
pub const NOT_THE_V2_JUDGE_SIGNATURE: &str;
pub fn check_v2_session_signature(
    inputs: &[(&str, Option<ort::tensor::TensorElementType>, Option<&[i64]>)],
    outputs: &[(&str, Option<ort::tensor::TensorElementType>, Option<&[i64]>)],
    max_tokens: usize, scores_columns: usize,
) -> Result<(), FactExtractionError>;
pub const NOT_THE_JUDGE_SIGNATURE: &str;         // "cross-encoder judge model is not input_ids, attention_mask -> p_true"
pub fn check_session_signature(inputs: &[(&str, Option<ort::tensor::TensorElementType>)],
                               outputs: &[(&str, Option<ort::tensor::TensorElementType>)])
    -> Result<(), FactExtractionError>;          // inputs exactly input_ids and attention_mask (int64), outputs exactly p_true (float32)
```

The judge architectures are `stub-judge-v1`, `cross-encoder-judge-v1` and `cross-encoder-judge-v2`; any other,
`bonsai-heads-v1` and `bonsai-lora-v1` included, is "unsupported judge architecture" in both ports. A model package,
a cross-encoder (`runtime`, `files`, `max_tokens`, the judge's own `prompt_format` for its architecture and runtime),
is valid only in the port that runs its runtime for its architecture: Swift runs `coreai` (`cross-encoder-judge-v1`,
`cross-encoder-judge-v2`); Rust runs both architectures on `onnx`. `candle` is a known runtime that no port runs
for a judge. Any other known runtime is refused by name ("judge package is for the <runtime> runtime; this port runs
<runtime>"). The Rust `onnx` package's roles are `model` (`model.onnx`) and `tokenizer`, with no <!-- external -->
`config`. On `onnx`, v2 keeps external weights beside the graph, requires `rungs` to be exactly
`[max_tokens]` and checks `asset_sha256` against the model file's pin. Rust reads the tokenizer when the package loads and builds the model's
session through ModelRuntimeKit's walk when the judge's backend loads, before
any chunk is scored. The in-process judge reports a refused or rungless walk as `unavailable`,
including a runtime that cannot start; a failed session build is `InvalidRequest`.
Swift reads the tokenizer at package load and compiles the Core AI asset on the first
`judge` call, once per activation. Neither port reads a safetensors file for a judge. The cross-encoder's package read also checks
its tokenizer's shape in both ports and, for `cross-encoder-judge-v2`, the manifest's `scores_columns`, `labels`,
`support_index`, `rungs` and `asset_sha256` in both ports; in Swift its model loads on the first chunk it scores, in Rust
when its backend loads (specification "Cross-encoder judge"). The Rust cross-encoder is in every build, with no feature.
A model package's manifest may name a `start_chip`, `gpu`, `neural_engine` or `cpu`, checked in both ports after
the roles and before the files are hashed. In both ports (absent is `neural_engine`) the cross-encoder scorers
prefer that unit when they load, and a process that starts `cross-encoder judge` GPU-first moves `neural_engine` to
the GPU (Swift's Core AI scorers; Rust's `OnnxCrossEncoder` through ModelRuntimeKit's walk). A model judge returns P(true); a text
over
the package's `max_tokens` fails the source as `inferenceFailed` with the same
reason in both ports (`lengthRefusal` / `length_refusal`), before any model work;
for the cross-encoder that is a claim that leaves no premise token, and a long
span is cut into chunks instead.
The cross-encoder's constructors (Swift
`CrossEncoderJudge.init`, Rust `CrossEncoderJudge::new`, `lazy` and `load`) do
not check `max_tokens`; the package keeps it in 1...2047.

`FactJudgment`, the manifest and package `threshold`, and the
`<template>:judge_discard` reason are removed (1.9.0). With a judge, a stored
candidate's `confidence` and its payload's `confidence` are the judge's; with
none, both are 0.5. An invalid package is `invalidRequest` / `InvalidRequest`;
a schema 1 manifest is invalid. The caller passes the installed selector
library's digest as the expected `template_sha256`. The product activation
reads `fact_extraction.judge_package` and runs it only when
`fact_extraction.judge` is `on` (default `off`); `fact_extraction.threshold_mode`
overrides the finder package's router mode:

```swift
// FactExtractionKit: every extractor; nil unless a running judge declares a cut
public protocol FactExtractor { var defaultConfidenceFloor: Double? { get } /* default nil */ }
// FactExtractionKitProviders
public struct FactJudgeDefaults: Sendable, Equatable {          // judge_manifest.json default_switch / default_cut
    public let judgeSwitch: FactJudgeSwitch?; public let cut: Double?
    public static func declared(directory: URL) throws -> FactJudgeDefaults
}
// FactJudgePackage.defaults: FactJudgeDefaults; SelectedTinyFactExtractor.init(..., judge:, defaultConfidenceFloor:, ...)
// MootFactExtractorActivation (apps/mootx01)
enum ArcticSelectorConfiguration {                  // internal; read order: directory, judgeState, thresholdMode
    struct JudgeState: Equatable { let judgeSwitch: FactJudgeSwitch; let source: FactSettingSource
                                   let package: URL?; let defaultCut: Double? }
    static func directory(settingsDirectory: URL) throws -> URL?
    static func provider(settingsDirectory: URL) throws -> Any?
    static func judgeState(settingsDirectory: URL) throws -> JudgeState   // setting, else package default_switch, else off
    static func judgeDirectory(settingsDirectory: URL) throws -> URL?     // judgeState(...).package
    static func judgeSwitch(settingsDirectory: URL) throws -> FactJudgeSwitch?
    static func thresholdMode(settingsDirectory: URL) throws -> FactRouterThresholdMode?
}
public enum FactChainSwitches { public static func statusLines(settingsDirectory: URL) -> [String] }   // mootx01 status
// ProcessModelRuntime.extractor(..., selectorDirectory:, thresholdMode:, judgeDirectory:, receiptBypass: = .off, observer:)
// ProcessModelRuntime.gliclassMemberDescriptor / arcticMemberDescriptor(directory:, receiptBypass: = .off, log: = nil)
// ProcessModelRuntime.validateInstalledPackage(kind:directory:selectorDirectory:receiptBypass: = .off, log: = nil)
// FactChainPreferences.receiptBypass() throws -> FactReceiptBypass   (public; 1.38.0)
// FactFinderPackage.init(directory: URL, runtime: String, thresholdMode: FactRouterThresholdMode? = nil) throws
```

```rust
// fact_extraction_kit::contract::FactExtractor: fn default_confidence_floor(&self) -> Option<f64> { None }
// fact_extraction_kit_providers::fact_judge_package
pub struct FactJudgeDefaults { pub judge_switch: Option<FactJudgeSwitch>, pub cut: Option<f64> }
impl FactJudgeDefaults { pub fn declared(directory: &Path) -> Result<Self, &'static str>; }
// FactJudgePackage.defaults; SelectedTinyFactExtractor::with_judge(judge, default_cut: Option<f64>)
// aria_mcp::runtime
pub fn fact_selector_package(config: Option<&serde_json::Value>) -> Result<Option<PathBuf>, &'static str>;
pub struct FactChainSettings { pub selector_package: Option<PathBuf>, pub judge_package: Option<PathBuf>,   // judge: Some only when on
    pub judge_switch: FactJudgeSwitch, pub judge_source: FactSettingSource, pub judge_default_cut: Option<f64>,
    pub threshold_mode: Option<FactRouterThresholdMode>,
    pub receipt_bypass: FactReceiptBypass,    // the fact_extraction.receipt_bypass row, Off when unset (1.38.0)
    pub extractor_unit: FactComputeUnit }     // the fact_extraction.extractor_unit row, Gpu when unset (1.39.0)
// FactChainPreferences::receipt_bypass(&self) -> Result<FactReceiptBypass, &'static str>   (1.38.0)
// FactChainPreferences::extractor_unit(&self) -> Result<FactComputeUnit, &'static str>     (1.39.0)
// aria_mcp::process_model_runtime::{set_tiny_unit(FactComputeUnit), tiny_unit() -> FactComputeUnit}   (1.39.0)
pub fn read_fact_config(dir: &Path) -> Result<Option<serde_json::Value>, &'static str>;   // refuses a repeated key
pub fn fact_chain_settings(config: Option<&serde_json::Value>) -> Result<FactChainSettings, &'static str>;
pub fn fact_chain_status_lines(dir: &Path) -> Vec<String>;          // mootx01 status
// aria_mcp::process_model_runtime::{tiny_extractor_selected, native_package_extractor_selected} take
// selector: Option<&Path>, threshold_mode: Option<FactRouterThresholdMode>, quality_levels, judge: Option<&Path>,
// receipt_bypass: FactReceiptBypass (1.38.0), in that order, then observer and jev; validate_installed_package(kind,
// directory, selector, receipt_bypass) (1.38.0; 2.1.1: no worker argument; the product uses the mootai child)
// fact_extraction_kit_providers: FactFinderPackage::load(directory, threshold_mode: Option<FactRouterThresholdMode>)
```

The refusals carry the same text in both ports:
`fact_extraction.judge must be on or off`,
`fact_extraction.judge on needs fact_extraction.judge_package`,
`fact_extraction.threshold_mode must be bins or curves`,
`fact_extraction.receipt_bypass must be on or off` (1.38.0),
`fact_extraction.extractor_unit must be gpu or neural_engine` (1.39.0),
`fact_extraction.judge_package needs fact_extraction.selector_package`,
`fact_extraction.<key> must be an absolute directory` (an existing one, in both
ports), `fact extraction configuration repeats a key`,
`fact extraction configuration is unreadable`,
`fact extraction configuration must be an object` (also for text that is not
well formed), `judge manifest default_switch must be on or off`,
`judge manifest default_cut must be a number from 0 to 1`,
`judge manifest start_chip must be gpu, neural_engine or cpu`,
`judge manifest is unreadable` and `judge manifest is invalid`. The rules are in the
specification sections "Judge stage" and "Stage switches".

## Jev judge (1.32.0)

```swift
// FactExtractionKitProviders
extension SelectedTinyFactExtractor {
    public static let belowJevCutReason: String  // "below_jev_cut"
    public func replacingJudge(_ judge: any FactJudge) -> SelectedTinyFactExtractor   // same default cut and identity
}
public enum JevJudgeCuts {
    public enum Group: String, Sendable, Equatable, CaseIterable { case fact, actions, states }
    public static let actions: Set<String>       // event, work_event, routine, commitment, schedule
    public static let states: Set<String>        // issue, item_state, tool_behavior, project_status, decision, rule_policy
    public static func group(of template: String) -> Group
    public static func cut(_ group: Group) -> Double   // actions 0.89, states 0.76, fact 0.75
}
public enum JevTemplateMeanings { public static let meanings: [String: String] }   // 38 templates; birthday absent
public struct JevKey: Equatable, Sendable, CustomStringConvertible, CustomDebugStringConvertible, CustomReflectable {
    public let value: String                     // read by the transport alone
    public init?(_ value: String)                // trimmed; nil when empty or outside visible ASCII
    public var description: String               // "<redacted>", as debugDescription and the mirror
}
public struct JevHTTPResponse: Sendable, Equatable { public let status: Int; public let body: Data; public init(status: Int, body: Data) }
public enum JevJudgeFailure: Error, Equatable, Sendable, CustomStringConvertible {
    case offline, timeout, rateLimited, redirect, oversized, malformed, status(Int), transport(String)
}
public protocol JevTransport: Sendable { func post(body: Data, bearer: String) async throws -> JevHTTPResponse }
public enum JevRequest {
    public static let endpoint: URL              // https://api.typesafe.ai/v1/systemone
    public static let model: String              // "jev-latest"
    public static let questionName: String       // "stated"
    public static let instructions: String; public static let criterionTrue: String; public static let criterionFalse: String
    public static let maximumResponseBytes: Int  // 65536
    public static let timeoutSeconds: Double     // 10
    public static func claim(_ candidate: FactJudgeCandidate) -> String
    public static func body(candidate: FactJudgeCandidate, spanText: String, meaning: String) throws -> Data
    public static func pTrue(from response: JevHTTPResponse) throws -> Double   // JevJudgeFailure
}
public struct JevFactJudge: FactJudge {
    public static let pauseSeconds: TimeInterval // 60: the pause after offline, timeout, 429 or transport (1.33.0)
    public let local: (any FactJudge)?
    /// The key in force is read before each request; nil sends nothing (1.33.0).
    public init(local: (any FactJudge)?, keySource: @escaping @Sendable () async -> JevKey?, transport: any JevTransport,
                failureLog: (@Sendable (JevJudgeFailure) -> Void)? = nil, now: @escaping @Sendable () -> Date)   // the host's clock (1.34.0)
    /// Tests only: a fixed key nothing can revoke; the clock defaults to a fixed instant.
    public init(local: (any FactJudge)?, key: JevKey, transport: any JevTransport,
                failureLog: (@Sendable (JevJudgeFailure) -> Void)? = nil,
                now: @escaping @Sendable () -> Date = { Date(timeIntervalSince1970: 0) })
    public func releaseModel() async             // ends a pause; forwards to the local judge
}
public final class URLSessionJevTransport: NSObject, JevTransport, URLSessionTaskDelegate, @unchecked Sendable {
    public init()                                // the product transport; refuses every redirect
}
```

```rust
// fact_extraction_kit_providers::jev_fact_judge (JevFactJudge, JevJudgeSetup, JevKey, JevTransport and
// NativeTlsJevTransport re-exported at the crate root)
pub enum JevJudgeGroup { Fact, Actions, States }
pub const JEV_ACTIONS: [&str; 5]; pub const JEV_STATES: [&str; 6];
pub fn jev_group(template: &str) -> JevJudgeGroup; pub fn jev_cut(group: JevJudgeGroup) -> f64;
pub const JEV_TEMPLATE_MEANINGS: [(&str, &str); 38]; pub fn jev_template_meaning(template: &str) -> Option<&'static str>;
pub struct JevKey(/* private */);                // Debug "<redacted>"
impl JevKey { pub fn new(value: &str) -> Option<Self>; pub fn value(&self) -> &str; }
pub struct JevHttpResponse { pub status: u16, pub body: Vec<u8> }
pub enum JevJudgeFailure { Offline, Timeout, RateLimited, Redirect, Oversized, Malformed, Status(u16), Transport(String) }
pub trait JevTransport: Send + Sync { fn post(&self, body: &[u8], bearer: &str) -> Result<JevHttpResponse, JevJudgeFailure>; }
pub const JEV_HOST: &str; pub const JEV_PATH: &str; pub const JEV_MODEL: &str;   // api.typesafe.ai, /v1/systemone, jev-latest
pub const JEV_MAXIMUM_RESPONSE_BYTES: usize;     // 65536
pub const JEV_MAXIMUM_HEADER_BYTES: usize;       // 16384
pub const JEV_TIMEOUT: Duration;                 // 10 s
pub fn jev_claim(candidate: &FactJudgeCandidate) -> String;
pub fn jev_body(candidate: &FactJudgeCandidate, span_text: &str, meaning: &str) -> Vec<u8>;
pub fn jev_p_true(response: &JevHttpResponse) -> Result<f64, JevJudgeFailure>;
pub type JevFailureLog = Arc<dyn Fn(&JevJudgeFailure) + Send + Sync>;
pub type JevKeySource = Arc<dyn Fn() -> Option<JevKey> + Send + Sync>;   // read before each request (1.33.0)
pub type JevClock = Arc<dyn Fn() -> i64 + Send + Sync>;                  // milliseconds (1.33.0)
pub fn jev_fixed_key(key: JevKey) -> JevKeySource; pub fn jev_wall_clock() -> JevClock;
pub const JEV_PAUSE_MILLIS: i64;                 // 60_000
pub const JEV_TOTAL_TIMEOUT: Duration;           // 30 s, the whole request
impl JevJudgeFailure { pub fn pauses_jev(&self) -> bool; pub fn rejects_key(&self) -> bool; }   // 401, 403
pub struct JevJudgeSetup { pub key_source: JevKeySource, pub transport: Arc<dyn JevTransport>,
                           pub failure_log: Option<JevFailureLog>, pub clock: JevClock }
pub struct JevFactJudge(/* private */);          // impl FactJudge; release_model ends a pause
impl JevFactJudge { pub fn new(local: Option<Arc<dyn FactJudge>>, key_source: JevKeySource, transport: Arc<dyn JevTransport>,
                               failure_log: Option<JevFailureLog>, clock: JevClock) -> Self; }
pub struct NativeTlsJevTransport;                // impl JevTransport: HTTP/1.0 over native-tls
pub fn jev_request_bytes(body: &[u8], bearer: &str) -> Vec<u8>;
pub struct JevDeadlineStream(/* private */);    // Read + Write over TcpStream, every step bounded by a deadline (1.34.0)
impl JevDeadlineStream { pub fn new(stream: TcpStream, deadline: Instant) -> Self; }
pub fn read_http_response(reader: &mut impl Read) -> Result<JevHttpResponse, JevJudgeFailure>;
```

The failure texts are the same in both ports: `jev judge: offline`, `jev judge: timed out`,
`jev judge: rate limited`, `jev judge: redirect refused`, `jev judge: response over the size cap`,
`jev judge: malformed answer`, `jev judge: HTTP <code>`, `jev judge: transport failure (<label>)`; none carries
the key or the request. The rules are in the specification section "Jev judge".

## Confidence floor (1.9.0, contract 2.0.0 C17)

```swift
// FactExtractionKit
public enum FactConfidenceFloor {
    public static let defaultValue: Double       // 0
    public static let reason: String             // "below_floor"
    public static func validated(_ value: Double) throws -> Double        // invalidRequest unless finite in [0, 1]
    public static func apply(_ floor: Double, to result: ShapedFactResult) -> ShapedFactResult
    public static func apply(_ floor: Double, to response: FactExtractionResponse) -> (response: FactExtractionResponse, rejected: [String])
}
```

```rust
// fact_extraction_kit::fact_confidence_floor (re-exported at the crate root)
pub const DEFAULT_CONFIDENCE_FLOOR: f64;         // 0.0
pub const BELOW_FLOOR_REASON: &str;              // "below_floor"
pub fn validated_confidence_floor(value: f64) -> Result<f64, FactExtractionError>;
pub fn apply_confidence_floor(floor: f64, result: &ShapedFactResult) -> ShapedFactResult;
pub fn apply_confidence_floor_to_response(floor: f64, response: &FactExtractionResponse) -> (FactExtractionResponse, Vec<String>);
```

A dropped template candidate adds `<template>:below_floor` (its payload's
template, else its shape id); an untyped one adds `below_floor`. A candidate
at the floor is kept, and so is one with judge source `jev` (1.32.0). The rules are in the specification section "Confidence
floor"; GeniusLocusKit stores the floor and applies it.

## Compute ladder (1.39.0)

Behaviour: FACTEXTRACTIONKIT_SPEC § The compute ladder. The ladder, its placement record (`ModelPlacement`, `ModelPlacements`), its engine refusal (`ModelEngineRefusal`) and `CoreAIModelLoad` are ModelRuntimeKit's (MODELRUNTIMEKIT_INTERFACE); this kit keeps the unit a model prefers, as its configuration spells it.

```swift
// FactExtractionKit
public enum FactComputeUnit: String, Sendable, Equatable, Codable, CaseIterable {
    case neuralEngine = "neural-engine", gpu, cpu
}
// FactExtractionKitProviders: `FactComputeUnit.modelComputeUnit` (internal) maps each unit to ModelRuntimeKit's ModelComputeUnit
extension CoreAINuExtractWorkerConfiguration {
    public var workerArguments: [String]   // Tiny engine options: mootai serve's after --
    public let preferredUnit: FactComputeUnit
    public static func preferredUnit(named name: String) -> FactComputeUnit?
}
// MootFactExtractorActivation: FactChainPreferences.extractorUnit() throws -> FactComputeUnit;
// ProcessModelRuntime.extractor(..., extractorUnit: FactComputeUnit = .gpu, ...)
```

```rust
// fact_extraction_kit::compute_placement
pub enum FactComputeUnit { NeuralEngine, Gpu, Cpu }   // serde "neural-engine" | "gpu" | "cpu"
impl FactComputeUnit { pub const ALL: [Self; 3]; pub fn as_str(self) -> &'static str;
    pub fn named(name: &str) -> Option<Self>; }
// fact_extraction_kit_providers::model_compute_unit: model_compute_unit(FactComputeUnit) -> ModelComputeUnit
```

The worker wire's responses carry `placements` and `runtimeFailure` names ten failures (`engineRefused` retired in both
ports): ModelRuntimeKit's wire (MODELRUNTIMEKIT_SPEC § The mootai wire).

## Further public surface (1.43.0)

Public types the sections above use without listing. Swift spelling first, Rust second; Rust enum
variants are the UpperCamelCase of the Swift cases. The String-backed enums (Swift raw values, Rust serde) serialize
the same strings in both ports. `FactGroundingRejection` has no wire form; `FactExtractionError` is not Codable but
crosses the worker wire as an `errorCode` string (`code` / `fromWire`, Rust `code` / `from_wire`), the case name;
mootai's `waiting` and `modelOff` decode to `unavailable` (1.47.0), and an unknown or absent code decodes to
`inferenceFailed`, in both ports. `reason` (Rust `reason()`) returns the case's text unchanged,
without the prefix Rust's `Display` adds.

Core values:

```swift
public enum FactExtractorKind: String { case foundationModel, specializedModel }        // FactExtractorModelSpec.extractorKind
public enum FactAssertionKind: String { case asserted, inferred, hypothesized }          // FactCandidate.assertionKind
public enum FactExtractionError: Error { case unavailable(String), invalidRequest(String), inferenceFailed(String),
    malformedResponse(String), needsSubdivision(String), timedOut(String) }
extension FactExtractionError { public var reason: String }   // the case's text, whatever the case
    // Rust: impl FactExtractionError { pub fn reason(&self) -> &str }
public struct FactSourceChunk { public init(text: String, span: FactSourceSpan) }
public enum FactSourceChunker {
    public static func chunks(originalSource: String, maximumCharacters: Int,
        overlapCharacters: Int = FactGroundingValidator.maximumEvidenceCharacters) -> [FactSourceChunk]
}   // Rust: fact_source_chunks(original_source, maximum_characters, overlap_characters)
public enum FactGroundingRejection { case responseIdentityMismatch, sourceDigestMismatch, tooManyCandidates, emptyField,
    fieldTooLong, invalidConfidence, evidenceNotFound, evidenceOutsideSelectedSpans, ambiguousEvidence,
    unsupportedValues, duplicate }                                                        // FactGroundingReport.rejected
public enum FactSearchProjection {                                                       // version "kgfact-search-v1"
    public static func build(subject: String, predicate: String, object: String, aliases: [String]) -> String
}
public enum CanonicalFactValueType: String { case text, date }
public enum CanonicalTemporalPrecision: String { case day, minute, second, monthDay, month, year }
public enum CanonicalFactPolarity: String { case positive, negative, unknown }
public enum CanonicalFactModality: String { case factual, quoted, hypothetical, uncertain }
public enum FactQualificationMode: String { case shadow, filter }
public enum FactQualificationDisposition: String { case shadow, positive, negative, abstained, partial, unsupported }
public struct FactQualificationLabel: Codable { public let id: String; public let text: String }
public struct FactTemplateFields: Codable {   // a template's field layout (FactTemplateDefinition.layout)
    public let fields: [String]; public let fieldTypes: [String: String]; public let requiredFields: [String]
    public let requiredAnyOf: [[String]]?; public let modelListAlias: String?; public let modelFieldAliases: [String: String]?
}
```

`SourceAttributionProof` (both ports) is described in the specification.

Providers, Swift:

```swift
public struct ClosureFactExtractor: FactExtractor {           // a FactExtractor over a closure (hosts and tests)
    public init(spec: FactExtractorModelSpec, executionIdentity: String? = nil,
                inference: @escaping @Sendable (FactExtractionRequest) async throws -> FactExtractionResponse)
}
// macOS only: CoreAITinyFactExtractorFactory (#if os(macOS)).
public enum CoreAITinyFactExtractorFactory {
    // checks an extract-all native package and returns its asset, tokenizer and revision, without loading a model
    public static func packageLocations(_ packageURL: URL) throws -> (asset: URL, tokenizer: URL, revision: String)
}
public struct TinyFactExtractorWrapper: FactExtractor, ShapedFactExtractor {   // Rust twin: RuntimeTinyFactExtractor
    public init(legacy: any FactExtractor, shaped: any ShapedFactExtractor)
}
public enum CoreAINuExtractEngineKind: String { case tiny }
public protocol NativeFactPromptGenerator: Sendable {
    func generatePrompt(_ prompt: String, budget: FactWorkBudget) async throws -> String
}
public struct NuExtractRuntimeBackendFactory: ModelRuntimeBackendFactory {
    public init(makeExtractor: @escaping @Sendable (ModelPackageDescriptor) async throws -> any FactExtractor,
                unload: @escaping @Sendable (any FactExtractor) async -> Void,
                observedMemory: @escaping @Sendable (any FactExtractor, Date) async -> RuntimeMemorySample)   // the injected closure returns promptly and never awaits inference or the child's lifecycle; the RuntimeMemorySample it returns has nil byte counts (residentBytes, workerBytes) when the sample cannot be taken without waiting
}   // Rust: NuExtractRuntimeBackendFactory { pub config: NuExtractWorkerConfig }
public struct NativeFactRuntimeBackendFactory: ModelRuntimeBackendFactory {
    public init(tiny: NuExtractRuntimeBackendFactory, classifier: CoreAIRuntimeClassifierFactory? = nil)   // with CoreAI
    public init(tiny: NuExtractRuntimeBackendFactory)                                                      // without
}
// ArcticSelectorManifest.Head: public struct Head: Decodable { public let kind: String; public let labels: [String] }
```

Providers, Rust:

```rust
// The crate-private ONNX Tiny engine is the one tiny_extraction_operation loads directly inside the mootai child.
// NuExtractRuntimeBackendFactory exposes load_in(&MootAIChild, descriptor), not a second host-selecting load.
pub struct RuntimeTinyFactExtractor;                     // new(runtime: Arc<RuntimeFactExtractor>); FactExtractor + ShapedFactExtractor
pub struct NativeTinyFactPackage { pub version: u32, pub mode: String, pub extractor_revision: String,
    pub extractor_asset: String, pub extractor_tokenizer: String }   // NativeFactPackage::Tiny; REVISION, validate()
// focused_template_router: TemplateChoice, QuestionGroup, TemplateQuestionBank::standard(), validate()
//   (the Tiny adapter's template definitions; see the specification § Provider implementation modules)
```

### Rust provider features

The providers crate has one feature, `test-support`, for its tests; every engine builds without a feature. There is
no `candle` or `gguf-metadata` feature. `tiny_extraction_operation` loads the ONNX Tiny engine inside the
mootai child. `worker_command::parse_arguments` stays crate-private for that loader;
`worker_command::check_arguments` lets the product's `mootai` binary validate the same Tiny options without loading
an engine. `NuExtractWorkerConfig::tiny_v1_5` and `worker_arguments` configure the child; they do not select a
separate worker client.

The cross-encoder judge is in every build: `cross_encoder_judge` and `cross_encoder_judge_text` need no feature, and
their ONNX Runtime (`ort`, through `onnx-runtime-lib`) and `tokenizers` dependencies are not optional.

The empty Rust `inline` feature is removed (5.0.0). No `Cargo.toml` in the tree forwards to it. AriaMcpKit's
`tiny_through_child` calls `tiny_v1_5` with its four arguments (no executable path), so no out-of-zone
integration item is open.

## Template adapter table (ADR 0325)

FACTEXTRACTIONKIT_SPEC § Base and adapters. Both ports read the conformance fixture `template_adapter_table_v1`.

| Swift | Rust | Contract |
|---|---|---|
| `TemplateAdapterRow` | `TemplateAdapterRow` | One row: the template and its pick. An adapter row carries the adapter id; a base row carries none. |
| `TemplateAdapterPick` | `TemplateAdapterPick` | `measured`, `assigned` (with its cause) or `base`. Any other value is refused when the table is read. |
| `TemplateAdapterChoice` | `TemplateAdapterChoice` | `serve(adapterID)`, `serveBase` or `unavailable(reason)`. |
| `chooseTemplateAdapter` | `choose_template_adapter` | A base row returns `serveBase` without calling the loader. No row returns `unavailable("no adapter for <template>")`; an adapter row whose adapter is not installed returns `unavailable("adapter <id> not installed")`. |

The engines route `serveBase` to the zero-adapter path: Swift `generateZero`, Rust `generate_zero`. The table has no
default-move check: `canMoveDefaultToAdapters` / `can_move_default_to_adapters` and the fixture's `default_move`
block do not exist.

## Known gaps

These are places where the code does not yet meet this interface. They stay listed here until the code is fixed.
Where the contract had to pick one port's behaviour, the gap is marked "ruling". The specification's § Known gaps
carries the same list plus the providers' clock limits and the port differences in behaviour this interface does
not describe (Arctic manifest checks, serve's refusal report, the Tiny worker's negative bound, the threshold-mode
suffix, the pinned label limit).

| Gap | Rule | Where |
|---|---|---|
| The ports advertise different Tiny adapter IDs: Swift `tiny-fact-values-v8-source-attribution-v1-calendar-v2-full-clause-v1`, Rust `tiny-fact-values-v16`. Ruling: which string is the one ID. | § Canonical payload and dispositions | Swift `TinyFactTemplateAdapter.swift:20`, Rust `tiny_fact_template_adapter/shaped_fact_extractor_for_tiny_fact_template_adapter.rs:15` |
| The Rust Tiny adapter sends one request per requested catalog shape from the start (`specialized_fact_templates::for_shape`) and never expands on `NeedsSubdivision`. A failure before any group has completed fails the request; a later failure ends it as a partial result carrying `group_failure:<shape>:<code>`. | § Tiny shape groups | Rust `tiny_fact_template_adapter.rs` (`tiny_fact_template_adapter/shaped_fact_extractor_for_tiny_fact_template_adapter.rs:34-62`) |
| When the model omits a requested relation, Swift records `missing_relation:<relation>` and treats the call as completed (every shape covered, `complete: true`); Rust records the same reason but returns a partial result (`complete: false`, the shape left unattempted, stop reason "model omitted required relations"). Ruling: whether an omitted relation leaves its shape covered. | completed calls establish coverage (§ Tiny shape groups, rejection counts) | Swift `TinyFactTemplateAdapter.swift:102-103`, `TinyFactTemplateAdapter+Parse.swift:21`, Rust `tiny_fact_template_adapter/shaped_fact_extractor_for_tiny_fact_template_adapter.rs:58,92-99` |
| A native package manifest with `"engine": null` is accepted as Tiny in Swift (read as absent) and refused in Rust. Ruling: whether null is absent. | § Native package engine selection (absent engine is Tiny) | Swift `NativeFactPackage.swift:18-19`, Rust `native_fact_package.rs` (`native_fact_package/native_fact_package_impl.rs:17-26`) |
| Both ports refuse a `nuextract2` or `nuextract3` native package, so the NuExtract 2 engine this document describes does not run, and `NuExtract2FactTemplateAdapter` does not exist. | § Operations and adapters, § Canonical payload and dispositions, § NuExtract 2 grouped native requests, § Native package engine selection | Swift `NativeFactPackage.swift:19`, Rust `native_fact_package.rs` (`native_fact_package/native_fact_package_impl.rs:17-26`) |

## Version 1.0.3 source matching

Native adapters may resolve explicit local aliases while retaining one exact
contiguous source evidence span containing the naming clause and assertion.
ISO date/time/location wrappers are removed only from the internal matching
view. Source input, persisted evidence, and Unicode/UTF-8 offsets remain original.
No public request, result, or database schema changes are introduced. GLK rejection
receipts now retain bounded reason-code counts and the accepted-candidate count;
zero-valid rejected responses still do not claim successful empty work. See the
1.0.4 completed-processing rule for mixed valid and rejected candidates.

## Tiny shape groups

The Tiny adapter sends the combined request first; only a typed capacity exhaustion
(`needsSubdivision`) can expand it once into catalog-shape groups of one to three
related relations, each retaining the unchanged full source/context. It expands only
when more than one shape was requested (an empty request means every shape). The
Rust adapter does not yet follow this rule (§ Known gaps).
Rejections or empty results do not trigger regeneration, all attempts
share the original fact budget and deadline, and a failed later group cannot
publish earlier candidates as a complete source. Groups do not consume source-chunk allowance. Malformed
JSON stays inside the typed extraction error contract on both ports.

## Native package engine selection

The Rust provider-owned `NativeFactPackage` enum discriminates the existing Tiny
version-1 package (explicit `tiny` or absent engine) from the existing NuExtract2
version-2 package. Product `fact_extraction.native_package` selection uses this
discriminator before constructing the shared-runtime provider. Legacy Tiny GGUF
settings remain supported. Unknown engines, incompatible versions and missing
assets are explicit activation failures; a requested package does not silently
select another model. NuExtract2 retains its pinned revision/FP16/backend ABI
contract. Tiny validates its supported revision and extract-all package mode;
qualification is configured separately through its own duty.

## Version 1.0.4 candidate-level acceptance

The canonical fact artifact and typed progress add optional
`rejectionReasonCounts: { string: integer }`; absent or null means an empty map.
These are bounded diagnostic codes and counts, never rejected fact rows. No
database schema change is required. Existing source identity, evidence,
canonical-value and sync acceptance checks remain in force for every saved fact.

Completed requested generation calls establish attempted processing coverage.
Missing relation keys and malformed individual rows stay in `rejectedReasons`;
they do not suppress other validated candidates. Unparseable response envelopes,
actual interruption and capacity exhaustion retain their error/continuation
contracts.
