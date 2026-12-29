---
title: FactExtractionKit Specification
version: 21.0.0
status: active
date: 2026-12-28
description: "Implemented source-grounded extraction, shape qualification and canonical-value contracts; native model quality remains unqualified. 1.37.0: the Jev gate's vault-class leg reads LocusKit operational bit 30; FactSourceAccess.vaultClass. 1.38.0: the vault-class leg also refuses a drawer that matches LocusKit's vault-import rule, marked or not. 1.39.0: per-kind quality levels; the finder package level map (level-map.json) and its two-model accept rule replace a mapped kind's bins cut. 1.40.0: an empty tB is A alone (bA == tA); a router config listing a template in two groups is refused. 1.41.0: the receipt bypass (fact_extraction.receipt_bypass, default off) admits a finder member that has no receipt, charged its installed file bytes, and logs it; finder members only. 1.42.0: the compute ladder replaces the Neural Engine rule: every fact-chain load walks neural-engine, gpu, cpu from its preferred unit, records and reports each fallback; RuntimeFailure.engineRefused is retired; fact_extraction.extractor_unit picks the Tiny's preferred unit. 1.43.0: worker protocol 6 (mootai's encode, score, health; slots and loadState). 1.45.0: the Tiny adapter IDs per port; Tiny shape groups differ by port; NuExtract 2 stated as refused by the code; the Rust-only Tiny and GLiClass helper modules; the providers' clock reads. 1.46.0: one behaviour for both ports; port differences listed in § Known gaps as code defects; version shared with the interface. 1.47.0: the mootai child (MootAIChild, both ports), one supervised mootai serve child per process for every fact-extraction and classifier model, wired in beside the worker clients; the wire codes waiting and modelOff decode to unavailable; its port differences in § Known gaps. 1.47.1: neither port resends a request after a protocol fault, stated as contract. 1.47.2: the conformance template library is 40 templates (pattern added). 1.47.3: the Tiny prompt reference names the lab file without a commit pin. 2.0.0: NuExtractRuntimeBackend.generate maps an unavailable host to unavailableBackend in both ports; the mootai child admits a judge from its own package (its judge row in § Known gaps is current state). 2.1.0: the judge registry keeps each package's template digest beside its loader (Rust) or its package (Swift) and exposes it per descriptor (Swift `judgeTemplateSHA256(for:)`, Rust `judge_template_sha256`), so a child judge load can be sent for a registered judge. 3.0.0: the mootai child is the product host; the compile-time host choice and unused public serving surfaces are retired, explicit Swift worker prefixes are required, and retained engine and port-difference contracts are restated. 3.0.1: a daemon left running by `mootx01 upgrade --no-restart` starts the new `mootai` and fails `malformedResponse` on the protocol mismatch; it does not refuse to start workers. 5.0.0: R-158's FactExtractionKit share: the parent-side classifier worker host, the worker-process Tiny initializer, the worker's replaced-binary launch check and the Rust executable field and empty feature are retired; the mootai child is the only product host; `NuExtractWorkerConfig::tiny_v1_5` takes four arguments and no executable. 5.0.1: corrects the integration wording; no API or behaviour change. 5.0.2: the finder factories type their own asset-validation failures as assetMismatch (R-169); the shared CoreAIModelLoad loader's missing-file unavailableBackend and the manager's untyped-load catch-all are unchanged; no signature change. 6.0.0: GLiClass member manifests are schema_version 2 with a required class_token_pooling, `first` or `average` (R-174); schema 1, a missing field and any other value are refused as `invalid GLiClass finder member`; Swift builds the pool rows for both modes and retains the pinned classifier's averaged scores; both ports explicitly pin the classifier to `average`; Swift reads no pooling field from config.json, while Rust keeps the pin when its config.json omits class_token_pooling or sets it null and refuses a pinned config.json that states a different mode; the multilingual encoders retain their `average` requirement; Rust takes a member's mode from its manifest and refuses a member config.json that states a different one; MAJOR, because a schema 1 package that loaded before is refused. 7.0.0: a ModernBERT GLiClass package whose `config.json` sets `extract_text_features` true, which loaded before, is refused as an unsupported package, for the pinned classifier and for finder members alike (R-223; R-225 limits the refusal to the ModernBERT family, and the multilingual DeBERTa and mT5 packages still require the flag true); both ports end a ModernBERT last label's span at the window's end and take the text features from position 0 (R-223 item 2); the public Rust `label_window` loses its `extract_text_features` parameter; the § Known gaps last-span row is deleted; MAJOR, because a package that loaded before is refused and a public parameter is removed. 8.0.0: a mootai child's kill phase has a reap deadline equal to the graceful-exit period, 5 s in both ports, counted from the SIGKILL in Swift (sent as the kill phase begins, after up to 1 s for a pipe-ended death) and from the end of the kill phase's first look in Rust (which signals only after a reap poll reads the child still running, and sends no SIGKILL after a poll error other than ECHILD, which ends the stop as an exit); a child still unreaped at it stays counted and pending and is reaped in the background (the deadline bounds a start's wait, not the reap), and a start fails at once with a typed error naming its pid and the seconds waited (Swift `MootAIFailure.previousChildNotExited`, Rust `MootAIFailure::PreviousChildNotExited`), launching no child and leaving the stop pending (ruling S-196); the lifecycle, Memory and Clocks text of § The mootai child, the death bullet of its failures and the § Known gaps mapping row are restated, and six stated gaps are added there (the Rust exit-poll error, the Swift kill window, the Rust external-reap poll-to-kill window, the Rust-only ECHILD clause, the Rust retained stop without a watcher, the Rust kill_and_reap poll after a drop); the public Rust `MootAIFailure` is exhaustive and gains the variant and loses its `Eq` derive, so an exhaustive `match` on it and any code that requires `Eq` on it stop compiling; MAJOR, because existing Rust consumer code must change. 8.0.1: the 8.0.0 entry states its released history as fact; no API or behaviour change. 8.0.2: Swift CoreAINuExtractFactExtractor.workerResidentBytes() is declared nonisolated, so the sample meets ruling S-173 by construction; no signature or behaviour change otherwise. 8.0.3: Swift MootAIChild uses a serial executor for stop waits; Rust uses a stop thread or nonblocking fallback polls; documents the executor in the code; no signature or caller change; deadlines, stop order and errors unchanged."
implementation_status: implemented_unqualified
authors: MOOTx01 maintainers
languages: [swift, rust]
spec_type: kit
---

# FactExtractionKit specification

This specification documents the implemented extraction and publication contracts.
Measured useful output is limited to the cases stated below; it does not establish
general extraction quality. The [interface](FACTEXTRACTIONKIT_INTERFACE.md) names
the public API.

## Ownership and requests

FactExtractionKit owns extraction values, source chunking, lexical grounding,
qualification routing and canonical fact normalization. FactExtractionKitProviders
owns native templates, output parsing and adapters to
[ModelRuntimeKit](MODELRUNTIMEKIT_SPEC.md). The product composes the process manager;
GLK owns derivation publication and consumers; LocusKit owns estate storage and
source lifecycle. This Kit does not write estates, download models or synchronize.

`ShapedFactRequest` carries the existing source request, `FactSourceRevision`,
catalog identity, requested shape IDs, optional language/attribution/context and
`FactWorkBudget`. Empty shape IDs explicitly request the entire catalog. Invalid
or duplicate IDs are rejected. Source spans use half-open Unicode-scalar and
UTF-8 byte offsets. Providers receive bounded source text, not a generated summary.

`FactShapeCatalog` is `fact-shapes-development-v1`, version 1, digest
`900f625b178df6bdc6268a4fc066ab50ef2ff6d6acc69ec19e95ded1b4f989ec`.
Its 14 shapes are birthday, anniversary, relationship, work, education, location,
preference, constraint, event, commitment, possession, project, assistant_info and
other. Their predicates have shared meaning across adapters. Catalog membership
and advertised capability are not evidence of extraction recall or entailment.

## Qualification and scope

`FactQualificationRequest` binds source/context, catalog, package and recipe
identity. `FactQualifier` returns scores, identity, covered spans and truncation;
`FactQualificationPolicy` separately supplies mode, profile, thresholds, languages
and permission to filter. `FactQualificationRouter` checks identity, score shape
and coverage before narrowing extraction.

Shadow mode retains extract-all. Qualified filtering may select matching shapes
or record a negative for the covered catalog/source scope. Failure, abstention,
invalid scores, unsupported language or incomplete qualification retains fallback
extraction or explicit debt. `filteredNegative` is a distinct continuation result,
not successful empty extraction. A classifier profile still requires measured
false-negative qualification before production filtering is justified.

Native classifier execution returns complete score sets. Ambiguous scores retain extract-all fallback.
Successful score production does not by itself qualify a filtering profile.

## Active native adapters

Both Tiny and NuExtract2 shaped paths render raw prompts through the product's
shared runtime manager and selected native host. Native package discrimination
selects an included engine; no provider-specific public fact query is introduced.
Typed publication is consumed through normal Q10/Q11 fact-query paths.

The active Tiny recipe is identified by one adapter ID, the same in both ports
(`FactShapeCapability.templateAdapterID`). The active NuExtract 2 recipe is
`nuextract2-fact-values-v5`. The ports advertise different Tiny IDs and both refuse
a NuExtract 2 package; both are code defects listed in § Known gaps.
Each relation requests two literal fields with task-specific names. For example,
`birthdays` requests `person` and `date`; `employment` requests `person` and
`employer`; `preferences` requests `person` and `preference`. The adapter maps
these provider keys to catalog predicates. Tiny uses empty-string template leaves
within its trained `### Template:` / `### Text:` framing. NuExtract2 uses
`verbatim-string` leaves within its Qwen chat `# Template:` / `# Context:` framing.
Neither active renderer asks the model to generate assertion, polarity, modality
or evidence metadata. The previous seven-field Tiny and six-field NuExtract2
formats remain compatibility readers; they are not the generated native recipes.

The two-field path validates values against a narrow English clause recognizer.
It requires a supported named-subject construction and predicate phrase, including
explicit negative phrases where implemented. Matching subject/object occurrence
alone is insufficient. A successful match supplies an exact original source span
as evidence, then passes through grounding and canonical normalization. No quote,
date component or relation value is generated to repair missing output.

Recognized direct clauses produce asserted candidates. Positive or negative
polarity comes from the matched phrase. A literal speaker label identifies the
source of a direct assertion and produces factual modality with that speaker as
attribution; only a supplied attribution with no speaker label produces quoted
modality. Conflicting attribution rejects the match. `I` and `My` resolve only to
a recognized source speaker label. Unattributed recognized clauses produce factual
modality. Nonempty `sourceContext`, unresolved
pronouns, questions, nested quotations and recognized uncertainty, hypothetical,
fiction or reported-speech markers conservatively prevent acceptance. Unsupported
wording also fails validation. These finite rules are not a discourse parser or
an arbitrary entailment guarantee; native capabilities advertise English text and
asserted clauses only. Public catalog membership does not promise every form is
recognized.

The v4 native adapters recognize a bounded ISO date/time wrapper with optional
location for matching; the model input and original evidence bytes are unchanged.
An alias such as `My mom` resolves only through an explicit, unique naming clause
in the same source and speaker scope. The contiguous original evidence must
contain both the naming clause and assertion within the grounding limit. A
returned alias may become its explicitly bound proper name. Competing names,
cross-speaker bindings, unnamed references, and unsupported wording remain
rejected. This adds source structure support, not general coreference resolution.

A source attribution proof compares text as UTF-8 bytes in both ports: the quote is found by its exact bytes, and the header label and speaker,
the subject or attribution and speaker, and the subject and object tokens against
the evidence tokens all compare as bytes. A precomposed and a decomposed `é` never
match. A header's colon is found by Unicode scalar in both ports:
`Alice:` followed by a combining mark is still the header `Alice`. A receiver runs the same check on a received fact (GeniusLocusKit), so the
ports accept the same proofs. The proof's grounding tokens (Swift
`SourceAttributionProof.groundingTokens`, Rust `grounding_tokens`) have one definition
in both ports (shared fixture `Tests/Conformance/grounding_tokens_v1.json`), which
the local extraction validator (`FactGroundingValidator`) uses too:
- a token is a maximal run of alphanumeric scalars: Unicode Alphabetic, or
  general category Nd, Nl or No, never private use (Swift's tables mark some
  private-use scalars Alphabetic). A combining mark such as U+0301 splits a token.
- each token is lowercased with the full lowercase mapping, and a capital sigma
  that ends a cased word becomes final sigma (U+03C2).

A subject that is only Unicode White_Space is blank and refused.

The NuExtract2 text package uses pinned revision
`5eb4a99746edc2ac44900f56a5c9431d3c03b16d`, the Qwen2 CoreAI engine on supported Apple
hosts and the Qwen2 GGUF native route on Rust. It is an F16 development package;
its name/version does not qualify a Medium tier. Tiny and NuExtract2 advertise
6,144 and 8,191 input tokens respectively; native context/output limits and runtime
rendered-byte limits remain separate checks. Unsupported host/package choices
remain ineligible rather than silently selecting another architecture.

## Grounding, values and outcomes

`FactGroundingValidator` resolves literal evidence against the original source
and validates candidate grounding. `CanonicalFactNormalizer` validates catalog
membership and canonical values; it preserves the candidate's assertion kind
and supplied polarity/modality. Neither lexical overlap nor normalization proves
semantic entailment. Confidence is a provider score, not a calibrated probability.

Canonical values retain predicate/shape identity, text or date type, temporal
precision, assertion kind, polarity, modality and attribution in the additive
typed payload. A birthday such as June 20 remains `--06-20`; absent years are never
invented. Invalid short month/day values are rejected rather than reinterpreted
as a month in an ancient year. Original subject, object and evidence stay intact.

Shaped outcomes are `completeWithResults`, `completeEmpty`, `partial`, `rejected`
and `unsupported`. Missing requested relation keys, malformed or rejected
candidates and truncated scope cannot establish successful empty completion.
An empty array may represent a successful model absence result under the active
recipe; that is not measured absence accuracy. A wholly absent native two-field row is an absence sentinel: Tiny accepts two
empty strings; NuExtract2 accepts empty/null combinations. A partly populated
row remains a rejected claim. NuExtract2 JSON decoding failures use the typed
`malformedResponse` / `MalformedResponse` error, including Foundation parser
failures on Swift; they are not successful empty results. Native context/output
exhaustion preserves `needsSubdivision` for continuation handling.

Each individually grounded and normalized fact from a fully processed source is
saved for retrieval, even when other candidates from that source are rejected.
Candidate rejection does not invalidate completed processing coverage. A finished
result with valid facts uses `completeWithResults` and retains rejection reason
counts separately in its accepted artifact. Those counts travel with that artifact
through sync. A result containing only rejected claims is never `completeEmpty`.
An omitted relation key or malformed individual candidate is a rejected model
answer, not unprocessed source; other validated facts still save. Truncation,
unparseable response envelopes and interrupted execution remain failed or
unfinished work; they do not become evidence that no facts exist. Continuation and
qualification dispositions remain distinct from model execution success. Source revision and
context identity govern reuse; source lifecycle/access remains a consumer concern.

## Qualification limits

Native Tiny Q8 product runs exercise normal publication and public fact queries.
Full-conversation NuExtract2 and full-conversation Tiny have unresolved
attribution/rejection behavior; these are remaining functional failures, not
deferred quality certification. A parser fixture with accepted literal values
does not substitute for useful native output.
Neither establishes arbitrary fact entailment, multilingual recall, iOS hardware inference
or Small/Medium/Large quality qualification.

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
`constraint` value. Tiny's template is identified by its adapter ID (§ Active native adapters).
The shared narrow English validator also recognizes explicitly named event/task
subjects, explicit qualification clauses, and direct copular `other_fact` clauses.
Question, hypothetical, quotation, unresolved attribution and polarity checks
remain enforced. These rules are not general semantic entailment.
## Template library bits (1.1.0, ADR-037)

Templates and their render rules live in the external template library (one
JSON definition per template, `schema_version` 2, § Template library v4). Each definition carries
`bit`: the template's permanent bit in `kg_facts.template_bitmap`
(LOCUSKIT_SPEC § TEMPLATE_MASK). A template keeps its bit for life; a retired
template's bit is never reassigned. A definition without `bit` does not
decode, so the library is refused.

Load validation (`FactTemplateLibrary.init(definitions:digest:)` /
`FactTemplateLibrary::new`, and the directory loaders) refuses the whole
library with a structured `FactTemplateLibraryError`, both ports:

- `invalidBit(template, bit)`: a bit outside 0–62 (bit 63 is the sign bit
  and is never assigned);
- `duplicateBit(bit, templates)`: two definitions share a bit (template names
  sorted);
- `invalidLibrary(reason)`: every structural refusal that predates the bit
  (empty library or digest, duplicate template, bad identifier, field layout,
  undecodable definition, unreadable directory).

`templateBits` / `template_bits()` is the loaded template-to-bit table.
`validate(recordedBits:)` / `validate_recorded_bits` checks a library against
the table an estate has already recorded (the union of
`fact_extractor_models.ext`, LOCUSKIT_SPEC § FACT_EXTRACTION) and refuses:

- `reassignedBit(template, recordedBit, libraryBit)`: a recorded template
  carries a different bit in the library;
- `bitHeldByAnotherTemplate(bit, recordedTemplate, libraryTemplate)`: the
  library gives a recorded bit to a different template.

A recorded template absent from the library is a retired template; its bit
stays reserved and no refusal follows unless another template claims it.
Checks run in template-name order, so the first refusal is deterministic.

`FactTemplatePayload.bit` (optional) is the producing template's bit, copied
from the definition when the selected-template extractor builds the payload
(as `parent` is). It is optional because checkpoints and accepted
`canonical-facts-v1` artifacts written before 1.1.0 carry no bit; an absent
bit records no template. The payload wire form writes `bit` only when
present. `FactTemplatePayload.confidence` and `.finderConfidence` (wire keys
`confidence` and `finder_confidence`, both optional `Double` / `f64`) are the
fact's confidence and the routing finder entry's confidence, set by the
selected-template extractor (§ Judge stage). Payloads written before them
carry neither, and the wire form omits each when absent, so such payloads
encode byte for byte as before. The storage guard (`FactTemplateProjection.validate` /
`validate_template_candidate`, § Template projection) rejects a present bit
outside 0–62.

`FactExtractor.templateLibrary` / `template_library()` defaults to nil / None;
the selected-template extractor returns its library so GeniusLocusKit can check
and record its bits at activation.

Because the payload is part of the canonical value, a template fact's
canonical identity, and so its deterministic fact ID, differs from the same
extraction made before 1.1.0; this matters only when a source is re-mined.
A selector package whose template definitions predate `bit` is refused on
load (both ports); the package must be rebuilt with bits before
selected-template extraction resumes.

The shared vector `Tests/Conformance/template_bits_v1.json` pins the
taxonomy-v2 table (34 templates, bits 0–33, ADR-037 § 2), the mask of each
bit set, and the library and recorded-bit refusal cases; both ports read the
same file.

## Template projection (1.4.0, CONTRACT C15)

A stored template fact carries its full payload plus a searchable subject,
predicate and object. That triple is data in the template library: each
definition carries a `projection` block.

```json
"projection": {
  "subject": ["subject"],
  "predicates": [
    {"predicate": "dislikes", "object": "value", "when": {"field": "qualifier", "in": ["dislike", "hate"]}},
    {"predicate": "other_fact", "object": "value"}
  ]
}
```

Since 1.6.0 the block reads the template's slots (C15 v2, § Template library
v4): by default a factoid projects subject → predicate → value and a fact
projects its actor, else its object, else its action → predicate → action.
A template's block may name other alternatives: purchase and assignment
project their object when it is filled, else the action. The 11 named
predicates keep their results (occupation `works_at` the employer in
`qualifier`, else `has_role`; education `studies_at` the school, else
`has_qualification`).

`FactTemplateProjectionRule` (`subject`, `predicates` of
`Alternative { predicate, object, when? }`, `Condition { field, values }`
with the wire key `in`) decodes it in both ports.

**Rule.** The subject is the first listed field whose value is non-empty
(untrimmed). The predicate and object come from the first alternative whose
object field is non-empty and whose `when` holds; `when` compares the field's
value lower-cased with whitespace runs collapsed (`FactTemplateProjection.normalized`
/ `template_normalized`, an absent field is "") against its list. Subject and
object then pass through `CanonicalFactNormalizer.normalizedText` /
`normalize_text`, unchanged. When no subject field or no alternative
qualifies the result is empty. The model lab's reference implementation is in
`shared/common/projection.py` `project`.

**Load validation.** Each definition's block is checked in template-name
order, after the bit and shape checks, against the definition's base `fields`,
`required_fields` and `required_any_of` (the set `withoutVariants` renders;
a variant layout is not checked separately, so a variant whose required
fields omit the last subject field can yield a fact the storage guard
refuses). The library is refused with:

- `projectionMissing(template)`: no block;
- `projectionField(template, field)`: a subject, object or `when` field (in
  block order) that is not a base field;
- `projectionPredicate(template, predicate)`: a predicate outside
  `FactShapeCatalog`;
- `projectionGuarantee(template)`: a valid fact could project to an empty
  subject or object: the subject list or the alternatives are empty, the last
  subject field is not required, or no unconditional alternative has a
  required object field and the unconditional object fields cover no
  `required_any_of` group.

An invalid library is an invalid package: extraction stays off.

**Entry points.** The payload records only its library's digest, so the
library is a parameter: `FactTemplateProjection.project(_:library:)` /
`template_projection(payload, library)` returns the normalised triple (empty
when the template is not in the library); `canonical(payload:library:)` /
`template_canonical(payload, library)` returns the canonical value, or nil /
`None` when the projection has no subject or object; the storage guard
`validate(candidate:value:source:library:)` /
`validate_template_candidate(candidate, value, source, library)` additionally
requires `payload.libraryDigest == library.digest`; GeniusLocusKit restarts
an unsettled typed checkpoint staged under another library at byte zero, so
its source is re-extracted under the active one (GENIUSLOCUSKIT_SPEC § Template
fact projection). The selected
template extractor passes its own library; GeniusLocusKit passes the active
extractor's `templateLibrary` (GENIUSLOCUSKIT_SPEC § Template fact projection).

`SelectorTemplatePackage.installedLibrary(directory:)` /
`selector_package::installed_template_library` load the library a package's
selector uses (the finder router: the package's verified library, § Finder
router package; a v1 GLiClass package and a v1 finder package are refused by
name; Arctic:
`templates/` once the manifest passes every manifest and template check
Swift's `ArcticSelectorManifest` applies: diagnostic flag, schema version,
head order and kinds, non-empty duplicate-free labels, threshold and top_k
ranges, the verified template file set and identity, and category and variant
labels equal to the templates; the Rust port's check sets differ, § Known gaps), for `mootx01
upgrade`'s re-projection.

The shared vector `Tests/Conformance/template_projection_v2.json` holds, for
each v4 template but `pattern` (39 of the 40), two gold facts converted by the model lab's reference implementation in
`shared/common/shapes.py` `to_v4` with the expected triple (lab `projection.py` plus today's
normalisation), the polarity, occupation, education, fact-subject fallback,
fixed-action and extras cases, and the load-validation cases of
§ Template library v4, over the 40 templates in
`template_projection_v2_templates/` (templates-v4, copied byte for byte; `pattern`,
a fact template with predicate `regularly_does`, comes from AI model lab commit
e3bca4d and has no gold cases).
Gold facts come from the E4 `r2_extractor.jsonl` files; the nine templates
with fewer than two there take the rest from other labelling runs, and each
case records its source. Both ports read it; `template_projection_v2.py`
beside it regenerates it from the model lab's reference implementation.

## Template library v4 (1.6.0, contract 2.0.0 C1, C1b, C15 v2)

Every template is a factoid or a fact (`shape`). Its `fields` are the
shape's slots, in order, then its `extras`:

| Shape | Slots | Required |
|---|---|---|
| factoid | `subject`, `value`, `qualifier` | `subject`, `value` |
| fact | `actor`, `action`, `object`, `when`, `where`, `outcome` | `action` |

A definition also carries `fixed` (slot → word: purchase `{"action":
"bought"}`), `extras` (the fields that fit no slot, ordinary payload fields
the extractor fills, never in the triple) and `slot_map` (slot → the v3 field
names that feed it, read only to convert stored v3 payloads). `bit`,
`parent`, `model_list_alias`, `model_field_aliases`, `variants` and
`projection` are as before; `required_any_of` still decodes, and templates-v4
carries none. `definition` is not read.

**Integer fields.** `schema_version` and `bit` decode in both ports as
Swift's `JSONDecoder` reads an `Int`: a JSON integer, or an integral number
written with a fraction or an exponent (`2.0`, `4e0`); a non-integral number,
or one outside the 64-bit integer range, makes the definition undecodable
(`invalidLibrary`). Rust carries both as `i64`. The shared vector
`Tests/Conformance/template_integer_fields_v1.json` pins it.

**Load validation**, first refusal wins, both ports:

1. A library is one schema version: definitions carrying more than one
   `schema_version` are `mixedSchemaVersions(versions)` (ascending); otherwise
   a version other than 2 is `unsupportedSchemaVersion(template, version)`
   naming the first template by name. The directory loaders read each file's
   `schema_version` and `template` before decoding it, so a v3 library is
   refused by name rather than as undecodable. schema_version 1 does not load.
2. Structure (`invalidLibrary`) and bits, as before.
3. Shape, per template in name order: `fields` is exactly the slots then
   `extras` (`shapeFields`); `required_fields` is exactly the shape's required
   set (`shapeRequired`); every `fixed` key, in key order, is a slot with a
   word that is not blank (`fixedField(template, field)`); every `slot_map`
   key, in key order, is a slot that is not fixed and has at least one source
   field (`slotMap(template, slot)`).
4. The projection block, as § Template projection.

**Fixed fields.** A fixed field is never in the extractor's prompt schema:
`render` omits it, and the row-key check in `parse` expects the other fields
only. After a row decodes, a row whose every asked value is empty or only
Unicode White_Space is skipped, then every fixed
slot is set from `fixed`, so the required-field and projection checks see
the word (purchase's required `action` is always satisfied). Grounding and
the evidence span skip fixed fields: the word need not appear in the text.
The storage guard (`validate` / `validate_template_candidate`) requires each
fixed field to carry its word exactly and grounds every other non-empty
field. The prompt layout is otherwise unchanged (the text-first layout is a
later change).

**Birthday precision** reads the birthday factoid's `value`.

**Stored v3 payloads.** `convertedFields` / `converted_fields` converts the
fields of a payload stored under a v3 library: a payload is converted when
some key is not a field of its installed template (no v3 field list is a
subset of its template's v4 fields, so the test is exact); a payload whose
keys are all fields is v4 and is left as it is. Each `slot_map` slot takes
the first source field whose value is non-empty after trimming whitespace (a
field may feed two slots: occupation's employer is both the value when no
role is given and the qualifier), each `fixed` slot takes its word, each
extra is copied when non-empty after trimming, every other key is dropped,
and values are copied untrimmed. The result equals the model lab's reference implementation in
`shared/common/shapes.py` `to_v4`. `mootx01 upgrade` runs it through the re-projection
(GENIUSLOCUSKIT_SPEC § Template fact projection). The shared vector
`Tests/Conformance/template_v4_conversion_v1.json` (written by
`template_v4_conversion_v1.py` beside it) holds two gold labels per template,
each also with its missing v3 fields present as "", the two-slot, blank
fall-through and purchase cases, and two already-v4 payloads; both ports read
it.

**Packages.** A selector package whose templates are not schema_version 2 is
refused at load with the schema-version case, so extraction stays off and
`mootx01 upgrade` skips the re-projection naming the error; the package must
be re-exported with v4 templates. Serve names it too: activation fails with
the library error (Rust reports it differently, § Known gaps). A judge package is bound to the selector
library by `template_sha256`, so a judge built against any other library,
including a v3 one, is refused with "judge template_sha256 differs from the
selector library digest".

## Arctic selector span split

The Arctic selector splits a source into spans before it scores them. Swift
`RuntimeArcticFactSelector.splitSource` defines the rule, rule version
`arctic-span-split-v2` (`RuntimeArcticFactSelector.spanRuleVersion`, Rust
`arctic_selector::SPAN_RULE_VERSION`), and the Rust `split_source` follows it
exactly. The reference is the model lab's reference implementation in `shared/common/spans.py` `split`.

1. The extractor takes the content budget `limit` from its selector. The finder
   package supplies `span_budget` (absent: 510); the standalone Arctic selector
   uses 510. The budget must be in 1...2046; any other value is an invalid request
   (R-347).
2. The split works over Unicode scalars. From `start`, `end` is the longest
   prefix `[start, end)` that encodes to at most `limit` content tokens (no
   `[CLS]` or `[SEP]`). The count is not monotone in the prefix length: a
   prefix ending inside a word can count more pieces than the whole word (a
   word over 100 characters is one `[UNK]`; "confir" is two pieces where
   "confirmed" is one). It is monotone over cuts, the ends next to an ASCII
   space, tab, `\n` or `\r` or at the end of the text, because the
   normalizer and pre-tokenizer work scalar by scalar and split there. So:
   - the search window is the first cut at or after `start + 16 * limit + 64`,
     doubled while that cut still fits;
   - a binary search over the window's cuts finds the last cut that fits;
   - the ends strictly between it and the next cut (one run without a cut) are
     scanned downward with real counts, and the first that fits wins; else
     the cut stands.
3. If `end == start`, the source cannot be split. This is an invalid request.
4. If `end` is before the end of the text, it moves back to just after the
   last scalar in `[start, end)` that is either `\n`, or an ASCII `.`, `!` or
   `?` followed by whitespace or a newline, and whose span `[start, i + 1)`
   fits the budget; a boundary whose span would be over is skipped for the
   next earlier one. The next scalar may lie past `end` but not past the text.
   Whitespace is Swift `CharacterSet.whitespacesAndNewlines`, which is Rust
   `char::is_whitespace`. CJK `。！？` are not boundaries. Without a boundary
   that fits, `end` stands, so an overlong sentence splits mid-word at an
   exact scalar offset.
5. The span is emitted with its scalar range; every span fits, because its end
   was counted in step 2 or 4. The next span starts at its end. Empty text
   yields no spans.

Literal special-token text in the source (`[SEP]`, `[CLS]`, `[MASK]`,
`[PAD]`, `[UNK]`) is ordinary text: Swift `WordPieceTokenizer` reads it as
`[`, the word, `]`, and the Rust selector reads the same `vocab.txt` through
`wordpiece_split_tokenizer`, which declares no added tokens, so it counts and
scores that text the same way rather than as special ids.

The spans concatenate back to the source. The shared vector
`Tests/Conformance/arctic_span_split_v2.json`, written from `spans.split` by
`arctic_span_split_v2.py` beside it, pins the rule, and both ports read it. Its
hand-written cases use an inline vocab; its real-vocab cases (`"vocab":
"arctic"`) read the Arctic `vocab.txt` at `tools/encoder-models/vocab/vocab.txt`,
checked against the vector's SHA-256, at budgets 510, 64 and 7.

**Stored data.** The split feeds fact extraction only; stored span vectors come
from the encoder's word windows and do not depend on it. Both selected-Tiny
recipes (the extractor spec's `schemaVersion`) carry the span rule version:
`arctic-selected-tiny-v2/<span rule>/<template digest>` for a standalone Arctic
package and `kgf-finders-selected-tiny-v2/<span rule>/<template digest>` for
the finder router (Rust joins the parts with `:`). A source extracted under another
span rule therefore re-extracts.

## Finder router (contract C16 v3, 1.19.0)

A selector routes a **record**, the source's spans, to templates
(`FactTemplateSelector` / `FactTemplateSelector` trait). It runs its models in
passes, one model per pass (`findPasses` / `find_passes`, `findPass` /
`find_pass` over every span of the record), then routes from every pass's
output (`route`): each routed entry (`FactRoutedFinding`) names the span Tiny
reads, by index, and the finding `{template, variant, confidence}` Tiny
renders, at most one per span, template and variant, in send order.
`find(spans:)` runs every pass, then routes. A selector with one model that
lists each span on its own (the standalone Arctic package below, and test
selectors) conforms through `FactSpanListSelector`: one pass, and the route is
every span's list in span order.

For a finder package (§ Finder router package) the route is Bob's bin router
(2026-10-02), identical in both ports (`FactFinderRouter` /
`fact_router.rs`: bin route `fact_router/route_bin.rs:8`, record route `fact_router/route_record.rs:7`), on integers only:

1. **Variants.** Each finder (template group: `fact`, `factoid`) has finder
   variants (fact | factoid × GLiClass | Arctic × plain | soft as exported).
   A variant's probability per span and template is the mean of its seed
   members' calibrated probabilities, summed in seed order.
2. **Record scores.** A variant's score for a template is the byte of its
   highest probability over the record's spans
   (`FactFinderRouter.recordBytes` / `record_bytes`). The **trusted span** of
   a template is the span where the trusted variant's probability is highest,
   the first on ties; Tiny reads that span for the template.
3. **Score byte**:
   `byte(p) = round(255 · (clamp(logit(p), −8, 8) + 8) / 16)`, encoded as the
   number of the 255 boundaries `p_k = sigmoid((k + 0.5) · 16 / 255 − 8)` at
   or below `p` (a `p` on a boundary rounds up). Both ports hold the
   boundaries as IEEE-754 bit patterns copied from
   `Tests/Conformance/signal_quant_v1.json` (written by
   `signal_quant_v1.py`), because each platform's `exp` differs from the
   lab's in the last bits and a byte must not.
4. **Bins.** Each template trusts one variant; the others are its
   alternatives. Each (record, template) lands in at most one bin, the
   highest it qualifies for:

   | Bin | bins mode (default) | curves mode |
   |---|---|---|
   | 1 | trusted byte ≥ its cut byte and some alternative's byte ≥ its cut byte; ordered by the trusted byte | `L_t ≥ KF`, `L_a ≥ KF` and `L_t + L_a ≥ K` for some alternative; ordered by the best `L_t + L_a` |
   | 2 | the trusted byte ≥ its cut alone; ordered by the trusted byte | `L_t ≥ K`; ordered by `L_t` |
   | 3 | the trusted byte below its cut, some alternative ≥ its cut; ordered by the best margin byte − cut byte | some alternative's `L ≥ K`; ordered by the best `L` |

   `L[byte]` is the config's table of `floor(−1024 · log2(1 − q) + 0.5)` for
   the (variant, template) confidence curve at that byte, so `L_t + L_a ≥ K`
   is `1 − (1 − q_t)(1 − q_a) ≥ TARGET` in integers; `K` and `KF` are the L
   units of the target and the floor.
5. **Fill.** Bin 1, then 2, then 3, each by its order value descending, ties
   by template index (name order), up to the config's ceiling (10). The
   ceiling is not a fill: a record with fewer candidates sends fewer. Each
   group fills on its own; the fact group's entries come first, then the
   factoid group's.
6. **Entries.** Each sent template is one entry on its trusted span; its
   confidence is the trusted variant's probability on that span.

**Quality levels (1.39.0).** Each fact kind (a finder template) has a quality
level, a Jev confidence level in {95, 90, 85, 80, 75} (`FactQualityLevel`),
90 by default; the estate sets one per kind (GENIUSLOCUSKIT_SPEC § Estate
preferences table, rows `fact_extraction.level.<kind>`). The finder package's
level map (§ Finder router package, `level-map.json`) gives, per kind and
level, a rule (`FactLevelRule`): the strong variant `strong`, its accept byte
`tA`, the backup band floor `bA` and the weak variants' accept bytes `tB`
(weak variant → byte; empty for a one-model rule). In bins mode a kind with a
rule routes by it, and the rule replaces the kind's cut bytes:

- accept when `A ≥ tA`, or when `A ≥ bA` and some weak variant's `B ≥ tB[B]`,
  where `A` and `B` are the variants' score bytes for the record;
- bins as the cut's: bin 1 when `A ≥ tA` and a weak variant passes, bin 2 when
  `A ≥ tA` alone (both ordered by `A`), bin 3 when `bA ≤ A < tA` and a weak
  variant passes (ordered by the best `B − tB`); a variant the rule does not
  name never counts;
- an empty `tB` is "A alone" (1.40.0, ruling R3 A): accept at `A ≥ tA` only,
  in bin 2, ordered by `A`. Its `bA` must equal `tA`, so the rule has no
  backup band and each A-alone rule has one form: the execution identity
  compares applied rules, and two texts of the same rule must not read as a
  move;
- the strong variant is the kind's trusted variant while the rule applies, so
  its best span is the span Tiny reads and its probability the entry's
  confidence (`FactRouterGroup.applying(levelRules:)` / `applying`);
- the fill and the ceiling (10 per record) are unchanged.

**Fallback.** A kind takes the rule at its level; when the map has none there,
the rule at the next looser level that has one (95 → 90 → 85 → 80 → 75; only
looser levels are searched); when no level at or looser than its own maps it,
the kind keeps its bins cut. A level outside the five is read as 90
(`FactLevelMap.resolve` / `FactLevelResolution`). The package load reports the
fallbacks once per extractor build, in the log (`mootx01: fact quality levels:
<report>`) and in the status read (`Fact quality levels: <report>`, the third
fact chain status line), where the report is `no level map (every kind keeps
its bins cut)`, `not applied (curves mode)`, or `fallback <kind> <asked> ->
<applied|bins cut>, …` in kind order (`fallback none` when every kind has a
rule at its level) (`FactFinderPackage.qualityLevelReport` /
`quality_level_report`).

**Curves mode** reads no level rule: the levels apply to the bins cut only,
and the report says `not applied (curves mode)`.

**Re-extraction.** The selected extractor's execution identity appends
`quality_levels:<kind>=<level|bins>,…` for the kinds whose applied rule (a
rule, or none: the bins cut) differs from the rule the default level applies
(`qualityLevelIdentity` / `quality_level_identity`), so an estate at the
default levels, or at levels whose rules equal the default's, never
re-extracts; the level map itself is pinned by the manifest, whose SHA-256 is
already in the identity. The identity is per estate, so a level change that
moves a rule re-extracts the estate's sources once.

**Jev runs as finder or as judge, never both.** The product has no Jev
finder: Jev runs only as the judge stage (§ Jev judge). A level map rule may
name only variants of its kind's router group, whose models are `gliclass` or
`arctic`, so a map naming the Jev judge (or anything else outside the router)
is refused when the package loads. Both ports test that rules name only router
variants (`kgf_level_map_v1.json` `against_router`, `kgf_finders_v2.json` case
`level_map_names_the_jev_judge`).

**The kind list moves with the router.** The fact kinds a level can be set for
are a static list (GENIUSLOCUSKIT_SPEC § Estate preferences table, the quality
level rows), as is the Jev judge's template meanings table. A finder release
whose router changes its templates must, in the same change, update
`FactQualityLevelSetting.kinds` / `KINDS` in both ports, the Jev template
meanings in both ports, and `Tests/Conformance/kgf_router_config_v2.json`,
which the kind-list tests pin against.

The threshold mode (`bins` or `curves`) is the estate preferences row
`fact_extraction.threshold_mode` when it is set, else the package router
config's `threshold_mode`, else `bins` (see "Stage switches" below); the
ceiling comes from the package's router config. The lab
reference is the model lab's reference implementation in `finders/p2_router.py` (7849f4d: `assign_bin`, `fill`,
`route`, `ByteBinCuts`, `ByteCurveCuts`); its export
`Tests/Conformance/kgf_router_parity_v2.json` (built from the Core AI members' own scores; 50 validation records per
group and five edge records: no candidates, exactly ten, more than ten, bin 3
only, ties) over `kgf_router_config_v2.json` pins every record's bins, send
list, order values and bitmaps in both modes, and both ports match it exactly.

`SelectedTinyFactExtractor` takes the routed entries one at a time (see
[Per-entry extractor](#per-entry-extractor-contract-200-c5-v2)). It refuses a
route that repeats an entry on a span, names no span of the record or carries
a confidence outside 0...1 as an invalid request. Each canonical candidate's
payload carries the confidence of the entry that routed it as
`finder_confidence` (§ Judge stage); a candidate found again by a later entry
keeps its first entry's.

**Standalone Arctic package.** An `arctic-cls-multihead-v1` package is a
span-list selector: it lists each span under its manifest policy (`ArcticSelectorManifest.findings` /
`arctic_findings`): templates whose category probability is at least
`threshold` (0.5 when the manifest states none, in (0, 1) when it does) are
ranked by probability, highest first, ties by template name; the first
`top_k` are kept (all of them without a cap; at least 1 when stated). A kept
template without a variant head is one entry; a kept template with one yields
an entry per variant at or above `threshold`, and none when no variant reaches
it. Every entry's confidence is its template's category probability, in list
order. `Tests/Conformance/arctic_selector_policy_v1.json` pins it in both
ports.

## Per-entry extractor (contract 2.0.0 C5 v2)

**Request deadline (1.19.2).** Each Tiny call runs under its work budget's deadline, or, when the budget states
none, 60 s plus 100 ms per output token the package allows (162.4 s at the 1,024-token cap), so a generation that
runs to the cap is that entry's incomplete output rather than a timed-out source. The deadline reaches the engine
and the mootai client (1.20.0): the engine stops at it between tokens, and the exchange watchdog is the time
left to it plus 10 s, so the child is never killed before the request's own deadline. The Tiny engines inside the
mootai child read the same deadline: a generation still running at it ends the source as timed out.

**The stop rule (1.20.1).** A Tiny generation ends at its first complete JSON object, and that object is the raw
output: from the first `{` to the brace that closes it, braces inside strings (and escaped quotes) not counted. What a
model would emit after it (the newline before end-of-sequence) is not content and is never generated or returned. A
generation that reaches its stop token or output cap with no complete object is a subdivision request (the entry's
`incomplete_output`). Both ports, the same rule: Swift `NuExtractFactCodec.firstJSONObject` in the Core AI engine, Rust
`onnx_tiny::first_json_object` in the ONNX Tiny engine, tested on the same strings. Both walk Unicode scalars
(Rust `char`s), as JSON is defined over them, so a quote followed by a combining mark is still a quote (1.21.0). The
acceptance harness checks the rule on each engine's real output: every raw output equals its own first complete object.

`SelectedTinyFactExtractor` makes one Tiny call per routed entry: for each
entry of the record's route, in send order, it renders, generates and parses
one template on the entry's span.

**Prompt.** `render` reproduces the model lab's reference implementation in `shared/common/tiny_prompt.py` `render` byte
for byte:

```
<|input|>\n### Text:\n{span}\n\n### Template:\n{schema}\n<|output|>
```

- The schema is one key: the template's `model_list_alias`, else its selection key.
- Its value is a list holding one object. The object has every non-fixed field under its model alias, set to "".
- It is pretty-printed with a 4-space indent and keys sorted by code point (`json.dumps(indent=4, sort_keys=True, ensure_ascii=False)`).
- Fixed fields are never asked for. Source metadata (conversation date, speaker) stays out of the prompt and in the canonical payload.
- The prefix through `### Template:\n` depends only on the span, so every entry on a span shares it.

**Parse.** The fixed no-model check sees one template per call. An entry whose output is not JSON is refused as
`<template>:incomplete_output`. One whose output is not an object holding exactly that template's key with a list
value is refused as `<template>:wrong_key`. `[]` holds nothing.

A generation that fails as a subdivision request is also that entry's `incomplete_output`: the model ran out of
output before the JSON closed, stopped early, or had no room for its output. Both engines report all three that way;
through the runtime manager they arrive as `RequestLimitExceeded`. Any other generation error fails the source,
including a malformed response, which is how worker protocol and transport faults arrive. The other entries
continue after a refused one.

Each row is refused with one named reason, checked in this order:

| Reason | Row |
|---|---|
| `wrong_fields` | not an object of exactly the prompt's aliases, or a value is not a string |
| — | every value empty or only Unicode White_Space (Swift `properties.isWhitespace`, Rust `char::is_whitespace`, the set `GroundingText` collapses): "nothing here", no fact and no refusal. A row with any non-blank value goes on to grounding unchanged |
| — | the template's fixed fields are set |
| `ungrounded` | a non-empty, non-fixed value is not copied from the span (below) |
| `missing_required` | a required field, or every field of a required-any-of group, is blank |
| `invalid_birthday_precision` | a birthday date without birthday precision |
| `field_too_long` | the projected subject or object is longer than 240 scalars |
| `evidence_too_wide` | the evidence interval is wider than 600 scalars |
| `control_in_evidence` | the evidence interval holds a control or bidi control (below) (1.21.0) |
| `invalid_projection` | the canonical value fails the storage guard |

Reasons carry the selection key as prefix (the template name for a finder router entry, which carries no variants).
Candidates are judged and deduplicated as before. The source's fact budget is checked once, over everything the
source stored.

**Grounding.** This is the P5 rule, the model lab's reference implementation in `shared/labels/labelpipe/p5_ground.py` `value_in_quote`, with the span as the
quote:
- Whitespace runs collapse to one space, and leading and trailing whitespace go. Whitespace is the Unicode White_Space property.
- Every scalar takes its full lower-case mapping, one scalar at a time: Swift `String.lowercased()` of the scalar, Rust `char::to_lowercase`.
- The value must then occur in the span as whole words: the character before the match and the character after it are not word characters.
- A word character is Unicode alphabetic, Unicode numeric, or `_`: Swift `isAlphabetic || numericType != nil`, Rust `char::is_alphanumeric() || c == '_'`.
- Neither neighbour may be a glue scalar either (1.21.0): a control (general category Cc that is not White_Space:
  Swift `generalCategory == .control && !isWhitespace`, Rust `char::is_control() && !char::is_whitespace()`), a bidi
  control (U+061C, U+200E-U+200F, U+202A-U+202E, U+2066-U+2069), ZWNJ U+200C or ZWJ U+200D. These join their
  neighbours rather than separating them, so "status" does not ground in "status\u{0} code" and "gathering" does not
  ground after an emoji's trailing ZWJ. A value whose own first or last scalar is glue does not ground either. A joiner
  inside an emoji away from the match changes nothing.

So "Russia" does not ground in "Russian", and a value starting with "$" needs a non-word character before the "$".
The rule lower-cases; it does not case-fold. The lab's `value_in_quote` uses `casefold()`, so "STRASSE" grounds
"Straße" there and not here. The parser vector pins that case.

The evidence quote is the smallest exact source interval covering the same whole-word occurrence of every
non-fixed value. An evidence quote that holds a control or bidi control is refused (`control_in_evidence`): a
terminal escape or a bidi override in a stored quote shows the reader text other than what was matched.

The glue and control checks are product hardening; the P5 rule has neither, so the lab chain stores facts from such
text and the product does not. The acceptance bundle's adversarial cases 8, 9 and 10 (control characters, bidi
controls, ZWJ sequences across a word boundary) hold no fact, and none is stored.

**Prefix reuse.**
- Swift: the Core AI Tiny engine keeps its key/value cache between calls, together with the token ids it holds. A prompt sharing a token prefix with them keeps those positions and feeds the rest, because `prefill_b` fills the cache from position 0: through `extend_b` in chunks of E when the asset has it (1.14.0, below), otherwise through `decode_b`, one position at a time. So the first entry on a span prefills the span, and each later entry continues from it. Reuse is taken only when the kept prefix is longer than the part still to feed. Every path feeds the same token ids at the same positions. The prompt's keys and values come from different kernels, though (one batched prefill, chunks, or per-token steps), so equal outputs are measured, not guaranteed: greedy decoding could differ on a near-tie. The cache is held between calls, one full cache at a time: a prefill releases the old cache before it allocates the new one, and the engine holds no cache before its first call.
  - Measured on the bundled asset (`nuextract-tiny-v1.5-v11s-8k-b1-q8`), five entries on each of two spans: identical outputs, 802 span tokens reused per later entry on a long span.
  - Wall time, in two runs: 231 s with reuse against 222 s without, then 219 s against 203 s. Feeding a schema of about 50 tokens one step at a time costs more than one batched prefill of the whole prompt.
  - Reuse saves time only once the export has a prefill that starts at an offset: that is `extend_b` (1.14.0, below).
- Rust: the ONNX Tiny reuses a prefix through `decode_b` under this rule (§ The ONNX Tiny (Rust)).

**Conformance.**
- `Tests/Conformance/tiny_prompt_v2.json` (`tiny_prompt_v2.py`, from the lab code) pins `render` for every templates-v4 template on three spans: non-ASCII text, code, and a long span.
- `Tests/Conformance/fact_parser_v2.json` (cases from `fact_parser_v2.py`, results written by the Swift port, which is ground truth) pins the parser. It has 513 one-entry cases: per template well formed, wrong key, extra alias, non-string value, ungrounded, partial word, missing required, empty row, whitespace-only row, `[]`, incomplete output and mixed rows; plus extras, the fixed field, an invalid birthday date, and the grounding, evidence and length edges.
- Both ports run both files. The Swift reuse tests drive the decoder with a stub model. The real-model test runs when `MOOTX01_TINY_COREAI_ASSET` and `MOOTX01_TINY_TOKENIZER` are set.

## NuExtract export receipt, fixed prefill shape and host lifetime (1.11.0)

**The export receipt.** The optional `export-receipt.json` sits beside the Core AI
`.aimodel` directory or beside the graphs in the ONNX Tiny's package directory (§ The
ONNX Tiny (Rust)). The complete receipt (`NuExtractExportReceipt`) has this form:

```json
{"schema_version": 1, "precision": "q4", "prefill_tokens": 1024, "measured_peak_bytes": 1095761920}
```

- `schema_version` is 1. Another value is refused.
- `prefill_tokens`: the one prefill shape the engine runs. A positive integer.
- `measured_peak_bytes`: the process peak measured at export for this engine at that shape. A positive integer
  within Int64.
- `precision`: the Core AI asset's weight precision. The product loads `q8` and `q4` (the converter's `--bits 8` and
  `--bits 4` assets). It is declared by the export and not verified against the asset's weights: it selects nothing
  at load and feeds the package identity. An ONNX Tiny receipt omits it; the graphs' bytes are part of the
  package identity.
- `weights_id` (optional, 1.16.0): the checkpoint the weights were exported from, `<name>@<sha256>`
  (MODELRUNTIMEKIT_SPEC § Weights ID). When present it is the Tiny descriptor's
  `checkpointRevision` (otherwise `fact_extraction.model_version`), so new weights are a new package. A malformed
  value is refused. When an extractor's receipt carries it, `mootx01 models install` requires it to equal the
  models manifest's `weights_id` (INSTALLER_INTERFACE § Model packages); a receipt without it installs, as a package
  with no receipt does (ADR 0161, ADR 0199). Status: until mootx01's mx-ff-develop-reds change is on develop, the Rust
  install refuses an extractor receipt that states no `weights_id`.
- Other keys are ignored, so an export may record more than the product reads. A repeated key keeps its first value
  in both ports.
- Integers must be JSON integers within range. A fraction or exponent (`1024.0`, `1e3`), a string, a boolean, a
  negative number, or a value past Int64 is refused. Both ports apply the same rule.
- The JSON must be UTF-8 with no byte-order mark, no NUL byte and no trailing comma (serde's rule; Swift checks the
  spelling before `JSONSerialization`, which alone accepts all three).
- The file is opened once without following a link or blocking on a FIFO, and its type and size are checked on the
  open handle: a regular file of at most 64 KiB, read with that bound.
- The strict reader reports a missing receipt as `unavailable` and invalid data as `invalidRequest`.
  For loading, `NuExtractReceiptFields` treats a missing, unreadable or unparsable receipt or a schema other
  than 1 as no fields. Each usable field stands on its own: a bad or absent field does not discard the others.
  A symlink, non-regular file or oversized receipt is tampering: the strict reader reports `invalidRequest` with
  the reason `NuExtract receipt tampered: …`, and every loader refuses it as `unsupportedPackage`, never
  `assetMismatch`. The judge descriptor also refuses a tampered receipt as `unsupportedPackage`; one with an
  unavailable receipt still loads.

**One fixed prefill shape.** Core AI keeps a compiled program for every input shape it sees and does not release it.
Padding each prompt to the next multiple of 128 tokens gave 16 shapes from 128 to 2,048 tokens, and the process held
6,262 MiB (the Python Core AI runtime; every footprint figure here is `/usr/bin/footprint` phys_footprint, whose MB
are MiB). One fixed 1,024-token shape stays flat: about 1,045 MiB in that runtime, and 1,210 to 1,532 MiB through the
product engine over the same 10 entries, with a 1,641 MiB process peak, for the 4-bit stand-in on its 8,192-token
asset. It gave the same parsed facts on 198 of 200 entries. The longest per-entry prompt in allsrc2 is 808 tokens.
- Swift: `CoreAINuExtractEngine` pads every prompt to exactly the shape (padding masked out, logits read at the last
  real token). A shape larger than the model cache refuses the asset.
- Rust: the ONNX Tiny pads every prompt the same way. Its `prefill_b` graph's P must equal the
  receipt's `prefill_tokens` when supplied (§ The ONNX Tiny (Rust)).
- Both ports refuse a prompt longer than the shape with `needsSubdivision("prompt exceeds the fixed prefill shape")`
  / `NeedsSubdivision`, after the existing context check, before any inference. The extraction workflow answers
  needs-subdivision as it does today.
- The engines never read the receipt file. A readable receipt's hash joins the package identity. At load,
  readable bytes of a listed receipt must match that hash or the load fails (`assetMismatch`). The worker
  configuration takes `prefill_tokens` if available, else the fixed width P of `prefill_b`'s `[1, P]` input,
  else 1024. The parent passes that width to `mootai serve` after `--` as `--prefill-tokens`.
  The child also takes `--extractor-unit` (the Tiny's preferred unit, `gpu` when absent; § The compute
  ladder).
- A reused prompt is a prompt no longer than the shape. Reuse feeds the rest at the real positions, through
  `extend_b` when the asset has it, else `decode_b` (1.14.0).

**Admission charge.** The NuExtract package's `estimatedPeakBytes` is the receipt's `measured_peak_bytes`, in both
ports (Swift `ProcessModelRuntime.tinyDescriptor`, Rust AriaMcpKit `tiny_descriptor`). It replaces
`installed * 3 + 512 MiB`. The receipt is a file on disk, not an authority, so a peak below the package's installed
bytes is charged the installed bytes, with one log line; a missing, unreadable or unparsable receipt, or one with no measured peak, is charged
the installed bytes too (no lab floor), and only tampering refuses (§ NuExtract export receipt). A charge past the process budget is refused
(`resourceDenied`, 1.17.0). The receipt is a package asset (`export-receipt.json`), so its bytes are part of the
package identity: another measured peak is another package. The finder members and the judge are charged the same
way (§ Measured-peak receipts of finder members and judges, 1.17.0). The standalone Arctic selector
(`arctic-cls-multihead-v1`, not the shipped chain) and LLMLingua are charged the measured peak in the receipt beside
their model asset (§ Measured-peak receipts beside a model asset); the span encoder's external allocation keeps its
estimate.

**Host lifetime.** The product hosts the Tiny in its supervised mootai child in both ports (MODELRUNTIMEKIT_SPEC
§ The mootai child; § The Tiny extractor over the child).
Idle exit, recycling and the end of the child return its memory; unloading a hosted model does not promise that
Core AI returns its allocations before that process exits.

`CoreAINuExtractInlineFactExtractor` is the Swift engine actor `TinyExtractionOperation` runs inside the mootai child host that registers it, not an
alternative product host selected at compile time. It loads its engine once and never unloads it; the backend that
holds it does unload, and that unload releases the Tiny's load claim (below):
- Core AI does not return an unloaded engine's memory to the process. Six load-run-unload cycles in one process grew
  from 129 MiB to 4,457 MiB, about 650 MiB a cycle, and `MallocLargeCache=0` made no difference.
- The actor keeps its engine for its hosting process. The product's parent does not pin a second in-process Tiny
  with a zero-byte, no-deadline reservation; it accounts for the package through the Tiny's child.
- A process holds one live Tiny at a time, through a process-wide load claim: a Tiny load while another is live is
  refused `resourceDenied`. Unloading the Tiny's backend (the one `CoreAITinyPackage.tinyBackend` returns to the
  model worker program) releases the claim, once, but not the engine's memory, which stays until the process exits
  (ADR 0084). So a compile ahead that loads the Tiny frees the claim for the next load when its job unloads that
  backend (§ Models in the mootai child, Compiled at install). The actor takes the claim on its first load and gives it back only when that
  load fails or its backend is unloaded. Concurrent first calls share that one load and its result or error; a failed
  load releases the claim, and a later call loads again. An actor that is dropped without an unload keeps the claim until the process
  exits, so a process that drops and remakes the actor never loads a second engine beside the first one's memory.
- Rust's child loads the ONNX Tiny engine directly through `tiny_extraction_operation` (`TinyEngine::load`); it has no
  alternate compile-time-selected Tiny host. The measured leak above is Core AI's.

The Swift actor's no-engine test seam answers with `FactExtractionError.unavailable`: a raw-template request at its
`runtime()` guard (`init(spec:run:)` carries no native configuration), an extraction request at its `run` seam.
`NuExtractRuntimeBackend.generate` maps every `unavailable` to `RuntimeFailure.unavailableBackend` on both request
bodies, and the Tiny client's `inferenceFailed("mootai request cancelled")` to `cancelled`. The Swift tests cover both bodies. The Rust port tests the equivalent unavailable-host mappings on the
mootai host: both bodies report `UnavailableBackend` when the child cannot launch. The Rust mootai host tests also
cover the invariants from § Package checks after a load: after a fresh child launch, an asset failure stops hosting
the extractor and fails that generation and every later one with `AssetMismatch`, even after the original bytes are
restored, and an identity failure refuses with `UnsupportedPackage` for that generation and every later one.

## Models in the mootai child (1.28.0, 1.30.0)

**Where they run.** One process-wide supervisor runs a separate mootai child for each model
(MODELRUNTIMEKIT_SPEC § The mootai child). This kit supplies its loaders and operations to ModelRuntimeKit's host
(`FactExtractionHostRegistration` / `fact_extraction_host_registration`): the judge, the finder members (Arctic and
GLiClass with `member_manifest.json`), the standalone Arctic selector, and the Tiny extraction operation
(`TinyExtractionOperation` / `tiny_extraction_operation`). The child, its wire and the package receipt are
ModelRuntimeKit's (MODELRUNTIMEKIT_SPEC). The product installs the supervisor
(`ProcessModelRuntime.installMootAIChild`, `mootaiChild`). Its
factory (`ProcessModelRuntime.ProductNativeFactory`) loads hosted packages through
`mootai.child.backend(descriptor:judgeTemplateSHA256:)`; `ProcessModelRuntime.tinyFactory` constructs
`CoreAINuExtractFactExtractor(child:...)` over that same supervisor. With no supervisor installed, the Tiny and every package this
kit's registration matches are `unavailableBackend` in both ports (an unvalidated judge is `unsupportedPackage`); the Rust
product loads in process only a non-Tiny package no kit's registration matches, which is not a second selectable Tiny
host. The Rust registration serves the finder members and standalone selector in every build.

**What this kit's loaders serve.** The registration matches a finder member (`gliclass-coreai` listing
`member_manifest.json`, or `arctic-finder-member-coreai`; Rust `gliclass-onnx` with a member manifest, or
`arctic-finder-member-v1`), a judge (backend ABI `fact-judge-v1`) and the standalone Arctic selector
(`arctic-template-selector-coreai`; Rust `arctic-cls-multihead-v1`); the Tiny extractor runs from the child's start
options (§ The Tiny extractor over the child). Rust matches `arctic-finder-member-v1` and loads it only on the ONNX
form (§ Finder router package, **Rust ONNX Arctic member**), with ONNX Runtime initialized only through
OnnxRuntimeLib. A member folder without `model.onnx` is refused as `assetMismatch`. Rust has no candle Arctic member
(ADR 0030). Rust refuses a member folder that holds
`selector.aimodel` as `unsupportedPackage`, before it loads; its refusal
text (`arctic finder member is the Core AI form (selector.aimodel); this port does not run it (Swift on coreai
only)`) is discarded by the host registration, so callers see only `unsupportedPackage`. Swift alone runs the Core AI
form (`arctic-finder-member-coreai`). A GLiClass member is routed by its manifest's `runtime` the same way:
Rust loads only `gliclass-onnx`, on the ONNX form (§ Finder router package, **Rust ONNX GLiClass member**), and
Swift runs only `gliclass-coreai`. Rust has no candle GLiClass member (ADR 0030): a member manifest naming any other
runtime, `gliclass-candle` included, is an invalid GLiClass finder member under the loading port's runtime rule
(§ Finder router package, **Validation**). That package-load refusal comes first. A Rust runtime load of a GLiClass
descriptor whose architecture is not `gliclass-onnx` is `unsupportedPackage`, a form this port does not run, as a
`selector.aimodel` Arctic member folder is. A `gliclass-onnx` member without `model.onnx` is
an invalid finder member. Rust loads the standalone selector on ONNX Runtime only, from a package folder holding
`model.onnx` (§ Finder router package, **Rust ONNX standalone selector**); a folder without it is `assetMismatch`.
Swift runs only the standalone selector's Core AI form (`selector.aimodel`). The finders, the judge and the selector
use `classify`. A judge is read
again from its directory against the library digest the parent sends before the loader builds it. The manager hashes
a package's files before the load and again after it returns (§ Package checks after a load); the parent awaits the
child's load, so both checks cover the child's read.

**Failures through the manager.** Through the manager a child's `inferenceFailed` is reported as this kit's
in-process path reports a failed model: the finders as `FactExtractionError.unavailable("finder member:
inferenceFailed")`, the judge as `FactExtractionError.inferenceFailed("judge model: inferenceFailed")`, and the
standalone selector's `find` as the manager's `RuntimeFailure.inferenceFailed`, which it rethrows. While the child's
breaker is open, the finders and the judge report `unavailable`, so the source waits. A failed load keeps its typed
reason: the manager rethrows the `RuntimeFailure` the factory's load threw
unchanged, in both ports (`assetMismatch`, `unsupportedPackage`, `inferenceFailed` and the rest). The finder factories
type their own asset-validation failures as `assetMismatch`: the descriptor's file-coverage check (including a missing
asset), the GLiClass tokenizer, the Arctic standalone and member manifests, the Arctic template library's bytes and
digest, and the WordPiece vocabulary. A finder member graph whose input set, shape or type is neither of its id forms
(the Arctic `main_l<L>` forms, the GLiClass `embed_l<L>` forms) fails the load as `assetMismatch`. In Rust, the host
registration refuses a `selector.aimodel` Arctic member folder as `unsupportedPackage`, since Rust loads no Core AI
member graph. In Rust, `load_prompt_tokenizer` and the Arctic standalone selector's template bytes
and digest map the same way. `OnnxArcticSelector::load` reports an invalid manifest, vocabulary or output
layout as `assetMismatch` and passes model-file failures through unchanged.

ModelRuntimeKit's Swift `CoreAIModelLoad` loader, which this kit's Core AI loads use, throws `RuntimeFailure.unavailableBackend` at once, before any rung,
when the model file is absent; The Tiny and the cross-encoder judges also use this loader and can receive that failure. The manager's
unchanged catch-all maps thrown non-`RuntimeFailure` Swift load errors to `unavailableBackend`, including errors thrown
by Core AI compilation or `loadFunction` that the factory does not type. An absent (nil) GLiClass function is already
typed `unavailableBackend`; an absent (nil) standalone Arctic `main` function is `unsupportedPackage`; a missing member
graph is `assetMismatch` (R-347). The native factory also throws
`unavailableBackend` when no classifier factory is configured. A file changed during the load is `assetMismatch`.
A `RuntimeFailure` passes the manager unchanged: one the child's backend throws crosses by name and is rethrown as
that case (a reserved GLiClass marker reaches the finders as in process). The native extractor then reports a load
reason as `unavailable` (§ The Tiny extractor over the child).

**The compute ladder.** This kit loads its models on ModelRuntimeKit's compute ladder (MODELRUNTIMEKIT_SPEC § The
compute ladder) and records each placement into ModelRuntimeKit's `ModelPlacements`. Preferred units: the Tiny
extractor and the Arctic selector prefer the GPU; finder members prefer the Neural Engine. Under the
engine-refusal rule `.wait`, a refused Neural Engine rung ends the load with ModelRuntimeKit's `ModelEngineRefusal`,
nothing loads on a later unit in that model's child, and the host reports the model waiting: the child names it `resourceDenied` (`errorCode` `waiting`), and the native extractor, the finders and the judge report it as `unavailable`, so the source waits. The model then goes on GPU-first in a fresh child (MODELRUNTIMEKIT_SPEC § The mootai child, Refusals), and no other model is touched. This is the Neural Engine's rule. It covers Swift's Core AI engine rung and, on macOS, the Rust ONNX NPU rung, which is Core ML on the engine (CORPUSKIT_SPEC § The Neural Engine rule). On Windows and Linux a Rust ONNX NPU rung that fails is a failed rung, not an engine refusal, and the walk goes on to the GPU rung (MODELRUNTIMEKIT_SPEC § The compute ladder).

- **Preferred units, by setting.** `FactComputeUnit` is this kit's configuration spelling of a preferred unit
  (`neural-engine`, `gpu`, `cpu`); `model_compute_unit` (Rust) and the Swift loads map it to ModelRuntimeKit's unit.
  The estate row `fact_extraction.extractor_unit` moves the Tiny's preferred unit to the Neural Engine (§ Stage
  switches). The cross-encoder judge prefers the manifest's `start_chip` unit (the Neural Engine when absent) in
  both ports.
- **Swift (Core AI).** The loads run through ModelRuntimeKit's `CoreAIModelLoad`. The engine rung runs under
  `CorpusEngineCompileGuard` (CORPUSKIT_SPEC § The Neural Engine rule), which the product sets as
  `CoreAIModelLoad.engineGuard`: a compile Core AI quietly placed elsewhere after an engine refusal is discarded and
  counted as a refused rung, and an engine load that throws the purge signature, at the model open or at a function load inside the rung
  (MODELRUNTIMEKIT_SPEC § The compute ladder), is cleared and compiled ahead by `mootai`, never loaded again in the
  same request.
- **Rust (ONNX Runtime).** The cross-encoder judge, the Arctic selector, the Arctic members, the GLiClass members and
  the ONNX Tiny run on ONNX Runtime, initialized only through OnnxRuntimeLib (`onnx_runtime_lib::initialize`). Each
  session is built through ModelRuntimeKit's walk (`walk_under_rule`) from the preferred unit above (the judge its
  `start_chip`, the selector `gpu`, a member `neural-engine`, the Tiny `fact_extraction.extractor_unit`, whose two
  graphs are one load: § The ONNX Tiny (Rust)), through the NPU, the GPU and the CPU, each rung registering OnnxRuntimeLib's
  provider lists for its unit (MODELRUNTIMEKIT_SPEC § The compute ladder, **Rust ONNX sessions**). The placement
  records the unit the session loaded on, such as `cross-encoder judge`, requested `neural-engine`, loaded `gpu`
  with the NPU rung's refusal as the reason. If `default_cache_dir` fails, the NPU and GPU rungs are absent
  with the directory error as their reason. The CPU rung needs no directory. On macOS a compile pinned to
  either affected unit tries it and reports the failure rather than reporting nothing to compile.
  Only on Windows and Linux does the judge write a VitisAI configuration file and pass the manifest's
  `vitisai` options (ONNXRUNTIMELIB_SPEC § 8; ADR 0053). Each of `experiment_features` is added to the `vaiml_partition` pass's
  `vaiml_config.experiment_features` in the session's `config_file`, and each `provider_options` entry is passed as a
  VitisAI provider option. No other provider uses them. FactExtractionKit writes the session's `config_file` itself,
  so a `provider_options` entry named `config_file` is refused at load, and the refusal names the key. J-v23's ONNX form
  needs no `vitisai` block: under RyzenAI 1.9.0 it compiles whole on the NPU, as one subgraph, with or without
  RyzenAI's undocumented `PartitionBarrier`, and its package carries none.
- **Failure.** A load that exhausts the ladder throws the last failed rung's error, ending off, with two exceptions
  (MODELRUNTIMEKIT_SPEC § The compute ladder, Rust ONNX sessions). A Rust ONNX walk with no failed rung, in which
  every rung it tried was absent, is `unavailableBackend`. And a walk inside a serving child's compile-ahead capture
  that skipped a rung for a missing compiled entry waits on the compile ahead it queued, even when a lower rung then
  failed, its reason naming each rung (`gpu: compiled entry missing; compiling ahead; cpu: <failure>`), unless a lower
  rung failed on the asset itself (in Swift, a file Core AI reports as not a model, `assetMismatch`, since Swift
  refuses a missing asset file before the walk, as `unavailableBackend`; in Rust, an ONNX Runtime invalid-model
  failure, the model file missing or not a model, or the ONNX Tiny's graphs failing its geometry check, § The ONNX Tiny
  (Rust), The ladder). That walk tries no further rung and ends off with that failure, since the compile
  loads the same asset, while every missing unit stays queued for its compile (ADR 0117, ADR 0149). Built, in both
  ports, the Tiny's refused geometry included. A walk outside any capture
  queues nothing and ends on its failure. The serving Swift Tiny records its load step's failure as the model's load state;
  the claim refusal, a cancellation, and a run failure other than an engine refusal record nothing. Nothing is
  retried within a load, and the next load walks the ladder afresh from the preferred unit. In every runtime the ladder covers loading only; a
  failure at inference is the inference's failure.

Placement is the load path, not a proof: a stack sample of the process (`ANERegionCallOpHandler` for the engine,
Metal frames for the GPU) is the proof.

**Stale compiled entries.** `mootx01 models install` and `mootx01 upgrade` remove the Core AI cache entries of every
asset of an installed finder or judge package (INSTALLER_INTERFACE, Model packages), so a refused cached program is
compiled afresh rather than reused; a child's death and parent-process sentinel recovery clear one package's entries by
the same rule (MODELRUNTIMEKIT_SPEC § The mootai child). The standalone selector is configured by path, not
installed as a package, so install has none of its entries to clear; a child's death clears them.

**Compiled at install (ADR 0058).** After that clear, `mootx01 install`, `mootx01 upgrade` and `mootx01 models
install` compile every installed finder, judge and extractor package on each unit of its ladder (§ The compute ladder)
that the machine has, in both engines (MODELRUNTIMEKIT_SPEC § The model worker program, Models compile at install, not
on first use). A model's first use therefore loads from the cache rather than compiling. A package's ladder there
starts at the package's own preferred unit (§ The compute ladder: the Tiny's is the GPU), because the compile reads no
estate's settings (ADR 0089). Each unit compiles pinned to that unit, with no fallback, so a unit off the package's
ladder, as the neural engine is for the Tiny, reads `nothing to compile` (MODELRUNTIMEKIT_SPEC § The model worker
program, `mootai compile`). Status: so a Swift Tiny whose `fact_extraction.extractor_unit` is `neural_engine` finds
its engine entry missing at its first load and runs on the GPU; the compile ahead of its engine unit is refused while
the child holds that live GPU Tiny (below), and no `mootai compile` names the engine unit, so under that setting the
Swift Tiny does not reach the engine. That is open. On Windows the install first
makes the NPU providers ready (ONNXRUNTIMELIB_SPEC § 7). A load at use never compiles inside a request. A unit whose
entry is missing, as after a child's death clears one, is compiled ahead by `mootai` while the model runs lower or
waits (MODELRUNTIMEKIT_SPEC, same paragraph). The Swift Core AI Tiny compiles ahead only in a `mootai` process
(`mootai compile`, or the serving child), never in the parent, under the process's Tiny load claim (§ NuExtract
export receipt, fixed prefill shape and host lifetime, Host lifetime; ADR 0084). Each unit's compile load takes the
claim and its unload releases it, so `mootai compile` compiles every unit of the Tiny's ladder in its one short-lived
process, one unit after another, and never holds two live engines; the process keeps about 650 MiB per unit compiled
until it exits. In a serving child that holds a live Tiny, a compile ahead of another Tiny unit is refused by the claim
(`resourceDenied`, recorded as that compile's outcome), and the unit is compiled by the next `mootai compile`, or ahead
in a child that holds no live Tiny. The serving child compiles a Tiny unit ahead from the extractor configuration it
was started with (`CoreAINuExtractWorkerConfiguration`: the asset, tokenizer, model version and prefill shape its
serving load reads, which the parent checked against the package before it started the child), so the compile takes no
package descriptor and the child's start options gain none. The Tiny engine's load in the child (`TinyHostedEngine`,
on an `extraction` or `shapedPrompt` request of `TinyExtractionOperation`) runs inside ModelRuntimeKit's missing-entry
capture, and each unit it finds missing is queued on the child's compile-ahead queue (`ModelCompileAheadQueue.shared`)
under the Tiny's model name `nuextract`, the name its load state, memory owner and requests carry. That job compiles
the unit pinned, through ModelRuntimeKit's compile by model name, with a load that makes an engine from the same
configuration under the process's Tiny load claim and unloads it, which releases the claim; its outcomes name
`nuextract`, so the host's check after the compile matches the Tiny's record. A compile the claim refuses is the
outcome `failed("resourceDenied")` (MODELRUNTIMEKIT_SPEC § The model worker program, mootai; ADR 0107). In
`mootai bench`, which holds the Tiny it measures live, no compile runs during the bench, in both ports: in Swift the
compiles its first load queues are refused the same way, and in Rust, which has no Tiny load claim, the bench loads
the Tiny outside any compile-ahead capture, so its walk skips a missing entry with `not compiled at use` and queues
nothing (MODELRUNTIMEKIT_SPEC § The model worker program, Models compile at install, not on first use; ADR 0142).
The other way round, while a compile ahead holds the claim, a request's Tiny load is refused by the claim, and the
child answers that request `waiting` at once (MODELRUNTIMEKIT_SPEC § The mootai child, Answers), which this kit reads
as `unavailable`, so the work stays in the caller's queue and is sent again. No request waits on the compile, and none
is held to its deadline: at use only the model waits (MODELRUNTIMEKIT_SPEC § The model worker program, What a Core AI
compile reports). That refusal is not recorded as the Tiny's failure, so nothing stays waiting on it, and the
first request sent after the compile has released the claim loads (ADR 0109). The Rust Tiny compiles ahead in the
serving child too: its load there runs inside ModelRuntimeKit's `compile_ahead::load_at_use` under the model name
`nuextract`, on the child's shared compile-ahead queue, and the compile closure that load passes compiles a missing
unit pinned. On macOS its NPU and GPU rungs read Core ML's compiled entry, and a walk skips a missing one, so without
the capture nothing would compile that unit (ADR 0142). Off macOS no rung of it reads a compiled entry (below).
Status: in Rust, only Core ML on macOS has a compiled entry to check (ModelRuntimeKit's `onnx_compiled_entry_from_default`, which
reads Core ML's entry through `coreml_entry` for the NPU and GPU rungs). Off macOS no rung reads an entry, so the NPU and GPU rungs (VitisAI, the Linux NPU providers) are
not compiled ahead and compile at their first load, until ModelRuntimeKit reads a provider's own compile cache
(MODELRUNTIMEKIT_SPEC, same paragraph); this paragraph is what they build to.

## The Tiny extractor over the child (1.47.0)

Swift `CoreAINuExtractFactExtractor.init(child:...)` and Rust
`MootAINuExtractClient` (built by `NuExtractRuntimeBackendFactory::load_in(&child, descriptor)`) send the Tiny's
extraction and shaped prompt to the child as model `nuextract` (`TinyExtractionOperation.model` /
`EXTRACTOR_MODEL`). Each request sets the extractor in the child's hosting first (a change restarts the
child between requests) and registers its memory owner. A `RuntimeFailure` from the child (the breaker's included) reaches the Tiny extractor as `unavailable("mootai: <wire name>")`, so the work stays queued; a cancellation reaches it as `inferenceFailed("mootai request cancelled")`, which `NuExtractRuntimeBackend` maps back to a cancellation for raw-template and extraction requests in both ports, so `RuntimeFactExtractor` answers it as below.
`RuntimeFactExtractor` maps a `RuntimeFailure` from register, reserve, load or run the same way in both ports:
`unavailableBackend`, `resourceDenied`, `assetMismatch`, `unsupportedPackage` and `inferenceFailed` are `unavailable`,
so the work stays queued (`resourceDenied` as `"runtime capacity denied"`, the others as
`"model runtime: <wire name>"`); a cancellation is `inferenceFailed("runtime request cancelled")`;
`requestLimitExceeded`, `malformedOutput`, `deadlineExceeded` and `reservedMarker` keep their typed errors
(`needsSubdivision`, `malformedResponse`, `timedOut`, `invalidRequest`). Load counting for § Package checks after a load
reads the child's launches. Unloading or shutting the extractor down stops hosting it (only while the hosting is its
own configuration), drops its memory owner and stops a child left hosting nothing. Cancelling the current request
does nothing over the child. The factory's `load_in` checks the descriptor's engine files and not the worker
executable, which the child names.

**Error answers.** An error answer of the child that names no `RuntimeFailure` reaches this kit as the child's own
failure with its wire code (MODELRUNTIMEKIT_SPEC § The mootai child, Answers), and this kit maps it to a
`FactExtractionError` by `FactExtractionError.fromWire` / `from_wire`: `waiting` (the Neural Engine refused the
model) and `modelOff` (the child hosts no such model) decode to `unavailable`, as `unavailable` does, so the work
stays queued; an unknown or absent code is `inferenceFailed`. A start the child refuses (a previous child still
unreaped) reaches a caller of the Tiny extractor as `FactExtractionError.unavailable` with its text, in both ports.
On the native runtime path (`RuntimeFactExtractor`) the text is lost: `NuExtractRuntimeBackend.generate` maps the
`unavailable` to `unavailableBackend`, and the caller sees `unavailable("model runtime: unavailableBackend")`.

A `resourceDenied` that the manager gives the native extractor (`RuntimeFactExtractor.generatePrompt` / `generate_prompt` and `extract`, both ports), whether an engine refusal ends a load or a run or the process budget does not admit the request now, reaches its caller as `FactExtractionError.unavailable("runtime capacity denied")`, so the work stays queued; a finder member's refusal is `unavailable("finder member: resourceDenied")` in both ports.

## KGFact acceptance tolerances (1.30.0)

The KGFact acceptance harness (`make kgf-acceptance`; runbook and every check in HARNESS_REFERENCE §11) passes a port
when its rows pass. The tolerances it states:

- finder labels within 0.01 of the reference; judge P(true) within 0.01; chain correct within 0.5 points; per-span
  latency and peak memory within 2x of the bundle's;
- the near-tie rule, beside which its tolerance is recorded: `NEAR_TIE_GAP` = 0.1 (the model lab's reference implementation in `extractor/tiny_near_tie.py`). A routed entry whose generation differs from the reference's is a greedy near-tie when
  the top-2 logit gap at its first differing token, measured on the reference Tiny asset, is under `NEAR_TIE_GAP` and
  both sides' tokens are those two; a judged fact absent, or judged by the port only, on such an entry is excused, and
  chain correct outside 0.5 points passes only when the lab's facts on the near-tie entries bring it within. A
  difference without that evidence fails.

## Prefix reuse through `extend_b` (1.14.0)

The Core AI Tiny asset may carry a third function beside `prefill_b` and `decode_b`, over the same `cache_k` /
`cache_v` states:

`extend_b(input_ids [1, E], attention_mask [1, MAX], start [1], position [1]) -> logits`

It writes the E tokens' keys and values at cache positions `start ..< start + E`, attends to the cache positions the
mask admits and causally among the new tokens, and returns the logits of token `position` of the chunk. The lab
converter (the reference generator, `shared/coreai/convert-tiny.py`) exports it with eager attention.

- **Swift.** When the asset has `extend_b` and the decoder keeps a prefix, the rest of the prompt is fed in chunks of
  E, the last one right-padded. The mask admits positions `< start`, `start` is the chunk's first cache position, and
  `position` is the last real token's index within the chunk. The last chunk's logits give the first generated token.
  - E is read from `extend_b`'s `input_ids` descriptor, never a constant. The engine checks the function's geometry
    at load: Int32 `input_ids [1, E]` with `0 < E < MAX`, `attention_mask [1, MAX]`, `start [1]` and `position [1]`;
    cache states equal to `decode_b`'s; and `logits` equal to `decode_b`'s (one row). An asset whose `extend_b` has
    any other geometry is refused (`unavailable`). An asset without the function loads it as nil (checked on the
    shipped v11s asset).
  - A chunk writes all E positions, so a chunk that would end past the cache (`start + E > MAX`) is never sent. From
    that point on, the rest goes through `decode_b`.
  - The step mask is unchanged: `tinyStepMask` admits positions `< position`. The slots a short chunk pads past its
    last real token are never admitted before `decode_b`, or the next chunk, overwrites them. The decoder records
    only the real tokens as cached.
  - An asset without `extend_b` keeps the `decode_b` feed. That includes the shipped v11s asset. The capability check
    is in the engine, and there is no setting.
  - `extend_b` is a fixed-shape graph, so it adds one compiled program next to the fixed prefill shape.
- **Rust.** The ONNX Tiny package has no `extend_b`; it reuses a prefix through `decode_b` (§ The ONNX Tiny (Rust)).

**Measured.** Swift `CoreAITinyPrefixReuseIntegrationTests` live test on the GPU unit, run with `--no-parallel`. Asset:
the 4-bit `tiny-receipt/q4-s42-best` export, which has `extend_b` (E = 128), MAX 8,192, and a receipt with prefill
1,024. Prompts: 10, five templates on each of two spans; 8 entries reuse a prefix (60 and 802 tokens). Each figure is
the mean over the 10 prompts of a second, warm pass of one engine. Other GPU jobs (model training) were running at the same time.

| Path | Outputs equal to full prefill | Prompt feed per prompt | Whole generation per prompt |
|---|---|---|---|
| Full prefill | (reference) | 0.574 s | 4.26 s |
| Reuse through `decode_b` | 10/10 | 7.05 s | 10.71 s |
| Reuse through `extend_b` | 10/10 | 0.543 s | 4.64 s |

- The prompt feed is one call with one output token: the prompt, then a single `decode_b` step. The call then ends
  without a complete JSON object on every path, so the prompt-feed runs are timings, not an output comparison.
- Through `extend_b` the prompt feed is 5% faster than a full prefill and 13 times faster than the `decode_b` feed.
- Run path after path, whole generations were 9% slower through `extend_b`. That gap was the other GPU jobs' load
  drifting between the runs. Interleaved prompt by prompt in one warm process (`TinyReuseTimingTests`, a full
  prefill and an `extend_b` reuse of each prompt in turn, the order alternating by round, three rounds after a
  warm-up), reuse through `extend_b` is faster. The median per-prompt ratio of `extend_b` to full prefill is 0.982
  over all 30 pairs and 0.983 over the 24 reused pairs. Mean whole generation is 4.44 s against 4.51 s per prompt.
  On the reused pairs the feed ratio is 0.969 and the median output-step ratio 1.001, so the `decode_b` steps after
  `extend_b` cost the same as after a prefill. All three functions have the same cache-state layout.
- Process footprint (`/usr/bin/footprint`, MiB): a fresh process running the `extend_b` path first peaked at 2,115
  MiB. The receipt records 1,883 MiB, measured on prompts that share no prefix, so `extend_b` never ran. A fresh
  process running full prefills first peaked at 1,835 MiB. The admission charge is the receipt's peak, so the receipt
  of an asset with `extend_b` must be measured on prompts that reuse a prefix through it. The receipt does not record
  how it was measured, so the engine cannot check this.

## The ONNX Tiny (Rust)

The Rust port runs the NuExtract-tiny on ONNX Runtime, from a package of two fixed-shape graphs (ADR 0078). It
replaced the candle Tiny, whose engine and `fact_extraction.gguf` key went in the same change (ADR 0030). Swift keeps
the Core AI asset. Neither port reads the other's form.

**The package.** One directory, named by `fact_extraction.onnx_asset`:
- `prefill_b.onnx` and `decode_b.onnx`, each with its weights in the external file beside it (`prefill_b.onnx.data`,
  `decode_b.onnx.data`). Each graph carries its own copy of the weights.
- `tokenizer.json`, named by `fact_extraction.tokenizer`.
- Optional `export-receipt.json` (§ NuExtract export receipt, fixed prefill shape and host lifetime), in the package directory
  beside the graphs. It carries no `precision`: the graphs' bytes are part of the package identity.
- Any other file (the export's own `export.json`) is not read.

**The two graphs.** The engine reads every size from the graphs at load and uses no constant:

| Graph | Inputs | Outputs |
|---|---|---|
| `prefill_b` | `input_ids` Int32 [1, P], `attention_mask` Int32 [1, P], `position` Int32 [1], `cache_k` and `cache_v` Float16 [L, 1, KV, MAX, D] | `logits` Float32 [1, V], `present_cache_k` and `present_cache_v` (the shape of `cache_k`) |
| `decode_b` | `input_ids` Int32 [1, 1], `attention_mask` Int32 [1, MAX], `cache_pos` Int32 [1], `cache_k` and `cache_v` | the same as `prefill_b` |

- `prefill_b` writes the keys and values of cache slots 0 to P-1 and keeps the rest of the cache from its input. A
  padded slot is written as zeros. `position` is the index of the last real token, and `logits` are that token's.
- `decode_b` writes one token's keys and values at slot `cache_pos`. Its mask is 1 on the filled slots before
  `cache_pos` and 0 on every other slot; the graph attends the new token itself.
- The `present_cache_k` and `present_cache_v` of one call are the `cache_k` and `cache_v` of the next. The engine
  holds one cache, and its first call starts from a cache of zeros.
- At load the engine checks both graphs: exactly these inputs and outputs, with these types; the same cache shape in
  all eight cache inputs and outputs; the same `logits` width in both; and `0 < P <= MAX`. Any other geometry refuses
  the package (`assetMismatch`).
- E-v1 (the first ONNX Tiny package): P 1,024, MAX 2,048, L 24, KV 2, D 64, V 151,936.

**One fixed prefill shape.** As in Swift, every prompt is padded to P, the padding masked out. If the receipt supplies
`prefill_tokens`, it must equal P or the package is refused (`assetMismatch`). A prompt longer than P is
`NeedsSubdivision("prompt exceeds the fixed prefill shape")`, before any inference. A generation that reaches slot MAX
with no complete JSON object has no room for its output, and is that entry's `incomplete_output` (§ Per-entry
extractor).

**Prefix reuse.** The engine keeps its cache between calls, with the token ids it holds, under Swift's rule (§ Per-entry
extractor, Prefix reuse): a prompt that shares a token prefix with them keeps those slots and feeds the rest through
`decode_b`, one token at a time, and reuse is taken only when the kept prefix is longer than the part still to feed.
The package has no `extend_b`.

**The ladder.** The two sessions are one model. A rung's load opens both graphs on that rung (MODELRUNTIMEKIT_SPEC
§ The compute ladder: a rung's load is the whole load the caller needs), and a rung where either graph fails is a
failed rung. Graphs that open but fail the load's geometry check (The two graphs; One fixed prefill shape) fail on the
asset itself, `assetMismatch`: the check reads the graphs and the receipt, which are the same on every unit. The check
states that failure class itself, and the pair walk passes each check's class through unchanged, so a
compile-ahead capture's walk ends off on it and tries no further rung, while every missing unit stays queued
(MODELRUNTIMEKIT_SPEC § The compute ladder, Rust ONNX sessions; ADR 0149, ADR 0156). The walk is ModelRuntimeKit's `walk_under_rule` (**Rust ONNX sessions**), from the unit
`fact_extraction.extractor_unit` names: `gpu` when absent, and `neural_engine` starts at the NPU rung. The child takes
that unit and P as the Swift child does (`--extractor-unit`, `--prefill-tokens`), and its `tiny_extraction_operation`
loads this engine. A walk with no rung, every rung it tried absent, answers the host `Failed` with the walk's reasons,
inside a compile-ahead capture or outside one (`mootai bench`), so the Tiny is `off` with them, as the Swift Tiny is
(MODELRUNTIMEKIT_SPEC § The compute ladder, Rust ONNX sessions; ADR 0145). An ONNX Runtime that does not initialize
ends the load before the walk in the no-rung failure, its reason the runtime's status, as the judge's does, so the host
gets `Failed` with that status (ADR 0147). The model worker program's loader, `OnnxTinyPackage::tiny_backend`,
answers the same: it returns the walk's `WalkFailure` and registers through ModelRuntimeKit's
`mootai_wire::walk_backend_loader`, which maps it as `TinyEngine`'s path does. So there a walk with no rung and a
runtime that does not initialize answer the host `Failed` with the walk's reasons or the runtime's status, and an engine
refusal under the Wait rule leaves the Tiny `waiting` (MODELRUNTIMEKIT_SPEC § The compute ladder, Rust ONNX sessions;
ADR 0151, ADR 0156).

**Parity.** A package is handed when its next-token probabilities are within 0.01 of the source checkpoint's at every
compared position (the largest absolute difference). Greedy agreement, where the top token matches, is reported and is
not a gate: inside the bar a near-tie can change the top token. A whole generation that differs from the reference is
judged by the near-tie rule (§ KGFact acceptance tolerances). E-v1, on ONNX Runtime 1.28.0's CPU provider: 20 prompts,
1,230 positions, largest difference 0.00795, the same top token at 1,229 of 1,230.

**Receipt and charge.** The receipt follows § NuExtract export receipt (schema 1, `prefill_tokens`,
`measured_peak_bytes`, `weights_id`), with no `precision`. The admission charge is its `measured_peak_bytes`, measured
through this kit's ONNX Tiny live test: three fresh runs, the larger of the footprint peak and the installed bytes, as
for J-v24-fp16-onnx (§ Measured-peak receipts of finder members and judges). A Tiny with no receipt, an
unparsable one, or one without `measured_peak_bytes` loads and is charged its installed bytes, with no lab floor
(ADR 0161; § NuExtract export receipt, Admission charge). With no receipt `prefill_tokens`,
the Tiny takes the fixed P of its own `prefill_b` input, else 1024. The models manifest names no precision, and
install writes no `fact_extraction.coreai_precision` (ADR 0199). The Core AI Tiny's precision comes from
`fact_extraction.coreai_precision`, else from a dash-separated `q8` or `q4` segment of its `.aimodel` name, the
last one winning (`e-v22-q8-m8192` is q8); with neither, the package is `unsupportedPackage`, with a reason naming
`fact_extraction.coreai_precision`.

**Status.** The Rust child loads this package: `--onnx-asset` names it, and the model worker program's loader is
`OnnxTinyPackage::tiny_backend` (§ NuExtract export receipt, fixed prefill shape and host lifetime, Host lifetime).
`mootai compile` compiles it from `OnnxTinyPackage::descriptor`, and the install compiles it so (§ The compute ladder,
Compiled at install). That descriptor charges a receipt with no `measured_peak_bytes` the installed bytes, as activation
does, so E-v1 as handed compiles.

## Finder router package

`fact_extraction.selector_package` points at a `kgf-finders-v2` package (the
finder router) or a standalone `arctic-cls-multihead-v1` package, and the
manifest's `architecture` picks the selector. A `gliclass-template-selector-v1`
package, the single GLiClass selector of contract 1.x, is refused with the
reason "GLiClass selector package v1 (gliclass-template-selector-v1) is
refused: the two finders replace it; install a kgf-finders-v2 package"; a
`kgf-finders-v1` package, the per-template gates of contract C4 v2, with
"finder package v1 (kgf-finders-v1) is refused: the finder router replaces its
gates; install a kgf-finders-v2 package" (Rust serve writes both to stderr).
Any other architecture, or any package rule broken, refuses the package, and
fact extraction stays off.

**Package.** One directory:

| Entry | Contents |
|---|---|
| `selector_manifest.json` | `schema_version` 3, `architecture` `kgf-finders-v2`, `template_sha256`, `template_files_sha256`, `template_identity_format` (`filename-tab-sha256-newline-v1`), `router_config_sha256`, optional `level_map_sha256` (1.39.0), optional `finder_loop_sha256` (§ Finder loop), optional `diagnostic_only`, `finders` | <!-- external -->
| `router_config.json` | project 2's router config (`router-config-v2.json`), with each `seed_folders` entry cut to its bare folder name, the member subdirectory in this package; pinned by `router_config_sha256` as shipped |
| `level-map.json` | present exactly when the manifest pins it by `level_map_sha256` (1.39.0): the per-kind quality level rules (`FactLevelMap`); absent, no kind is mapped and every kind keeps its bins cut |
| `finder_loop.json` | read only when the manifest pins it by `finder_loop_sha256`: the finder loop's parameters (`FactFinderLoopParameters`, § Finder loop); unpinned, it is not read, even when present, and the package has none | <!-- external -->
| `templates/*.json` | the flattened v4 library |
| `vocab.txt` | the Arctic vocabulary, for the span split |
| one subdirectory per seed member | a GLiClass or Arctic member |

`finders` holds exactly `factoid` and `fact`, each with `labels` (canonical,
sorted order), `label_texts` and `variants` (variant id → its seed members'
plain subdirectory names, in seed order). A variant's kind is its `model` in
the router config.

**Ids.** Every template, variant, group and seed directory name is an id:
one or more of `a`-`z`, `0`-`9` and `_`, checked byte by byte
(`FactRouterID` / `is_router_id`), so both ports compare ids the same way and
no two ids name one directory on a case-insensitive volume. **Repeated
keys.** A key repeated in any object of `selector_manifest.json` or <!-- external -->
`router_config.json` refuses the file (`FactJSONKeys` /
`json_has_duplicate_keys`), because Foundation keeps a repeated key's first
value and serde_json its last. A key the scan cannot decode refuses the file
too, in both ports. **Integers** in the router config are whole
numbers of magnitude below 9·10^15 in both ports.

**Router config** (`FactRouterConfig`): `schema_version` 1;
`threshold_mode` (`bins` or `curves`, `bins` when absent); `ceiling`, an
integer of at least 1; `groups` with one entry per finder, each with
`variants` (`id`, `model` `gliclass` or `arctic`; ids distinct across groups),
`templates` (strictly sorted, at most 63; a template is listed in one group
only, and a config listing one in two groups is refused, "invalid finder
router", checked after every group validated and before the curves-mode
check; 1.40.0, ruling R4 A; in a package the per-finder label check would
also refuse such a group, so the router config's own tests in both ports are
the gate), `trusted` (template → one of the
group's variants), `cut` (variant → template → `byte`, 0...255) and,
optional, `curves` (`K`, `KF` in 1...65535, and `L_table`: variant → template
→ 256 non-decreasing integers in 0...65535; `FactRouterCurves`). A `curves`
object that is present but malformed refuses the config ("invalid finder
router") in either mode. The curves mode requires every group's `curves`: when
the effective mode is curves and a group has none, the config is refused with
`invalidRequest("finder router curves mode needs groups.<group>.curves")`,
naming the first such group in name order (both ports; the Rust package load
passes the message through). It never falls back to bins. Every other field
(probabilities, logistic curve parameters, seed runs, notes) is provenance and
is not read. A group of one variant has no alternatives and routes bin 2 only.

**Level map** (`FactLevelMap`, 1.39.0): `schema_version` 1; `kinds`, an object
of kind → level → rule, where a kind is an id, a level one of 95, 90, 85, 80,
75 written as its digits (`"90"`), and a rule exactly `strong` (a variant id),
`tA` and `bA` (integers 0...255, `bA ≤ tA`) and `tB` (an object of variant id
→ integer 0...255, never naming `strong`; empty for "A alone", which requires
`bA = tA`, 1.40.0); an optional
`provenance` of any value, not read; no other key. A kind may list no level
(it is unmapped). Bytes are score bytes (item 3 above), as the router config's
`cut.byte`; project 2 converts its probabilities with `byte(p)`. The map is
read with the router config's text rules (well formed for both parsers, no
repeated key) and checked against the router config: every kind a template of
some group (one group: the router config refuses a template in two), every
variant a variant of that group. **Schema version.** The A-alone rule kept
`schema_version` 1: it only accepts texts the earlier reader refused, every
map that reader accepted keeps its meaning, no map or reader had been
released, and a reader without it refuses an A-alone map rather than
misreading it. Any broken rule refuses the
package with "invalid finder level map", checked after the router config; so
does a `level-map.json` present without a pin, or a pinned one that is missing
or does not match its SHA-256 (an unpinned map would route unverified). The
shared vector `Tests/Conformance/kgf_level_map_v1.json` (written by
`kgf_level_map_v1.py`) pins the parse, the refusals, the fallback and the rule
at the edges of `tA`, `bA` and `tB` in both ports.

**Placeholder.** Until project 2 delivers the shipped table (after the finders
are retrained on Jev answers), the placeholder
`Tests/Conformance/kgf_level_map_placeholder.json` maps every kind at level 90
to its bins cut: the strong variant is the kind's trusted variant with `tA` its
cut byte, `bA` 0, and every alternative weak at its cut byte. At the default
level it routes the router fixture (`kgf_router_parity_v2.json`) exactly as
the bins cut does, in both ports; a stricter level falls back to it, a looser
one to the bins cut, which is the same rule. A package that ships no
`level-map.json` routes the same way. The release package and its
`models.json` entry carry the map only when one is exported into the package.

**Stage switches** (the served estate's preferences rows
`fact_extraction.judge` and `fact_extraction.threshold_mode`, and, read after
them, the quality level rows `fact_extraction.level.<kind>`, where a value
that names no level is refused with `fact_extraction.level.<kind> must be 95,
90, 85, 80 or 75` and leaves fact extraction off, GENIUSLOCUSKIT_SPEC
§ Estate preferences table; the package paths `selector_package` and
`judge_package` stay in `config.json` `fact_extraction`; both ports, read in
one order: `selector_package`, `judge_package`, a judge package without a
selector, `judge`, then `threshold_mode`, so a configuration breaking two
rules names the same one in each; Swift `ArcticSelectorConfiguration`, Rust
AriaMcpKit `fact_chain_settings`):

| Key | Values | Default | Precedence |
|---|---|---|---|
| `threshold_mode` | `bins`, `curves` | absent: the package router config's `threshold_mode`, `bins` when that is absent too | the setting overrides the package (`FactRouterConfig.init(data:thresholdMode:)` / `FactRouterConfig::parse(bytes, setting)`); the config records the effective `mode`, its `modeSource`/`mode_source` (`setting`, `package` or `default`) and the `packageMode`/`package_mode` the package alone gives |
| `judge` | `on`, `off` | absent: the judge package manifest's `default_switch`, `off` when it declares none or no judge package is installed | the setting overrides the package; the judge stage runs only when the effective switch is `on` and `judge_package` is set (see "Judge stage"); the source (`FactSettingSource`: `setting`, `package`, `default`) is reported by `mootx01 status` |
| `extractor_unit` (1.42.0) | `gpu`, `neural_engine` | absent: `gpu` | no package says; read after `threshold_mode` and before the quality levels; the Tiny's preferred compute unit (§ The compute ladder), handed to the mootai child in the Tiny's options as `--extractor-unit` (`gpu`, `neural-engine`); the ladder still applies, so a refused engine falls to the GPU, then the CPU, except under the engine-refusal rule `.wait` (§ The compute ladder); process-wide, taking effect at the Tiny's next load; joins the Tiny's execution identity as `unit` only when not `gpu`. Rust's ONNX Tiny starts `neural_engine` at the NPU rung (§ The ONNX Tiny (Rust)). `mootx01 status` gives it no line of its own, but an invalid value makes every fact chain line unavailable |

Any other value is refused with `invalidRequest` naming the key
(`fact_extraction.threshold_mode must be bins or curves`,
`fact_extraction.judge must be on or off`,
`fact_extraction.extractor_unit must be gpu or neural_engine`),
which leaves fact extraction off.
A `config.json` must be text both parsers read alike, or it is `fact
extraction configuration must be an object`: valid UTF-8 with no byte-order
mark and no control byte but tab, line feed and carriage return, no comma
before a closing `}` or `]`, containers nested at most 64 deep, every number
literal within 17 significant digits, 24 digit characters, at most 17 digit
characters and an exponent of at most 4 characters (sign included) when it
has an exponent, and an exponent and effective decimal exponent of at most
300 either way (outside those the two parsers give different accept or
refuse verdicts: Foundation reads `-1e400` as -infinity and refuses
167-digit integers, `1e-1000`, long runs of leading fraction zeros, `1e+0300`
and some long literals with an exponent that serde_json reads; inside them,
generated sweeps of a few hundred thousand literals found no verdict
difference). Foundation's `JSONSerialization` also rounds some accepted
literals of 19 or more digits one ulp away from the correct value, so Swift
reads the floats in these files through `JSONDecoder`, which rounds correctly
as serde_json does (`default_cut` in the judge manifest, and the Arctic
selector manifest's `threshold`, already decoded that way); zero written with
an exponent (`0e1`) is refused, since `JSONDecoder` refuses some of its forms;
and a strict
parse of the whole text (Swift `FactJSONKeys.wellFormed` with
`JSONSerialization`, Rust `json_is_well_formed` with a serde_json `Value`;
Foundation reads UTF-16, whose NUL bytes are valid UTF-8, a BOM and a trailing
comma, serde_json refuses nesting past 128, and `JSONDecoder` skips an unknown
field's value without checking its grammar). It is the check the settings and
package manifests both ports read call before any decoder: `config.json`,
`judge_manifest.json` through `FactJudgeDefaults`, and, first in the selector
architecture read every selector path and status start from
(`SelectorTemplatePackage.architecture` / `selector_package_architecture`:
"selector manifest is not JSON", then "selector manifest repeats a key", since
a repeated `architecture` would pick different selectors, then "selector
manifest names no architecture"), the finder package load
(`selector_manifest.json`), the router config parser <!-- external -->
(`router_config.json`) and the judge package load, which reads
`FactJudgeDefaults` before its struct decode so a manifest that is both
malformed and wrong in another field names the same refusal in both ports. One that repeats a key in any object is
refused before any key is read (`fact extraction configuration repeats a key`), because Foundation keeps
a repeated key's first value and serde_json its last, so the two ports would
read different switches; one that cannot be read is `fact extraction
configuration is unreadable`, and one that does not parse `fact extraction
configuration must be an object` (Swift `ArcticSelectorConfiguration`, Rust
AriaMcpKit `read_fact_config`). A package key must name an existing absolute
directory in both ports.
The selected extractor's execution identity gains the effective mode only when
the setting makes it differ from the package's own (it appends
`:threshold_mode:<mode>` to the identity; Rust spells the separator differently, § Known gaps), so switching the mode re-extracts and a setting that changes
nothing never does. The Arctic selector has no router; the threshold setting
does not apply to it, and `mootx01 status` says so (`curves (setting; no
finder router)`). `mootx01 status` prints each switch with its effective value
and source (INSTALLER_INTERFACE, `mootx01 status`).

A member subdirectory holds `member_manifest.json` beside its model files:

| Member | `member_manifest.json` | Swift files | Rust files |
|---|---|---|---|
| GLiClass | `schema_version` 2, `architecture` `gliclass-finder-member-v1`, `runtime` (`gliclass-coreai` / `gliclass-onnx`), `labels`, `max_labels`, `sequence_length`, `temperature`, `class_token_pooling` (`first` or `average`, required), `text_features` (`true` or `false`; absent means `false`; § GLiClass runtime, **Text features**) | `selector.aimodel`, `tokenizer.json` | `gliclass-onnx`: `model.onnx` and the external weights file beside it, `tokenizer.json` |
| Arctic | `schema_version` 1 or 2, `architecture` `arctic-finder-member-v1`, `heads` (exactly one multilabel `categories` head), `head_hidden_size`, `temperature`; schema 2 requires `sequence_lengths` | `selector.aimodel` and exactly one tokenizer file: `vocab.txt` (WordPiece) or `tokenizer.json` (the pinned XLM-R Unigram asset `LLMLinguaXLMTokenizer` reads); a member holding both or neither, or a `tokenizer.json` that is not the pinned form, is refused as `invalid Arctic finder member` | ONNX form: `model.onnx` and the external weights file beside it, and exactly one tokenizer file under the same rule as Swift |

For either Rust member, external weights are the distinct `external_data` locations in `model.onnx`.
Each must be a single filename beside the graph. Package validation rejects an undecodable file listing,
a missing weights file or an `inputs` or `id_split` mismatch as an invalid member of that kind.

Both ports decode an Arctic member's `output` when present. Each head's `columns` must be exactly two
integers, the half-open range `[start, end)`. A malformed block is `invalid Arctic finder member`.
The shared decoder treats absent or null `output` as none and does not check gaps, overlaps or widths.
The ONNX loader requires the block and checks the `categories` columns as described below.

Other member manifest keys, such as the lab's `top_k`, are ignored; the
per-record send cap is the router config's `ceiling` (S-442 item 3).

An Arctic member whose manifest or files break these rules is `invalid Arctic finder member`, and its class follows
where it is read. When the finder package is validated (`FactFinderPackage`), it refuses the package: Swift throws
`invalidRequest`, and Rust's package load returns the same text. When a backend loads the member in the mootai child,
it is `assetMismatch` in both ports (Swift `CoreAIArcticSelectorFactory`, Rust `OnnxArcticMember::load`), as the finder
factories type their own manifest failures (5.0.2; ADR 0097).

**Rust ONNX Arctic member.** The ONNX loader requires these three manifest keys:
- `inputs`: the graph's inputs in order, each a name and dtype.
- `id_split`: how a token id reaches the graph. Each id is split into three
  float16 digits `input_high`, `input_mid` and `input_low` in base 64, so that
  `id = (high * 64 + mid) * 64 + low`, beside a float16 `attention_mask`.
- `output`: one output's `name` and total `width`, then each head in column
  order with its `name`, `width` and `columns` `[start, end)`.

The member decides on the `categories` head's columns only. For the FA forms
that is `[0, 20)` of a 48-wide `logits`. The checkpoint's other heads may follow
in the output, and the member reads none of them. A manifest whose `output` has
no `categories` head, or whose `categories` width is not the head's label count,
or whose graph inputs and outputs are not the ones the manifest names, is
refused as `invalid Arctic finder member`. The form has one length, 512
(schema 1), and pads every span to it.

**Rust ONNX GLiClass member.** A `gliclass-onnx` member's manifest adds `inputs`
and `id_split`, read as the Arctic ONNX form reads them. The graph takes Float16
`input_high`, `input_mid` and `input_low` (base 64), `attention_mask` [1, L],
`label_pool` [1, `max_labels`, L] and, exactly when the member's `text_features`
is true, Float16 `text_mask` [1, L], where L is `sequence_length`. `label_pool`
is built on the host from the class-token positions under the member's
`class_token_pooling`, as the Core AI form's encode input is (§ GLiClass
runtime). `text_mask` is the mask **Text features** defines: 1 from the window's
`<<SEP>>` through its last real token, 0 at every other position, one mask per
window. The graph returns one `logits` output [1, W], with W at least the
label count. The member reads the first label-count columns and none after
them. A graph whose inputs are not the ones the manifest names, or whose
`logits` is narrower than the label count, is an invalid finder member. The
form has one length and pads every window to it. Its `reference.json` is the
single-length form described below for a handed Arctic member. It is checked the same way,
against `probabilities` on exactly the receipt's `reference_spans`, and gated at
0.01 when the receipt's `parity.within_bar` is true. A package over its bar loads
with its gap recorded (below, **A finder package over its bar loads, and its gap
is recorded**). The gap to the lab's model (`parity.vs_lab`) is reported, not
gated.

The Arctic member reads no variant head, because the library is flattened: its
manifest's `heads` holds `categories` alone, even where the ONNX form's output
carries more. Schema 1
uses `[512]` and ignores a `sequence_lengths` key. Schema 2 requires a non-empty,
strictly increasing list of integer literals at least 3; there is no size
allow-list. Other schemas and invalid lists are refused as "invalid Arctic finder
member" (R-347).

**Core AI member graphs (1.13.0).** A member's `selector.aimodel` is the fp16
Neural Engine export (fp16 weights and math, finite additive -1e4 masks):

| Member | Entrypoints | Inputs | Output |
|---|---|---|---|
| Arctic | `main_l<L>` for each listed L | Int16 `input_ids` [1, L] (vocabulary 30,522) with Float16 `attention_mask` [1, L], or Float16 `input_hi` and `input_lo` [1, L] (`id = hi * 256 + lo`, `TokenIDSplit.hiLo`) with Float16 `attention_mask` [1, L]. Each `main_l<L>`'s form is read from that graph's own inputs (no manifest key), so lengths may differ. Any other input set, shape or type fails the load as `assetMismatch` | fp16 `categories` [1, ⌈n/32⌉·32] (n labels): the labels, then zeros |
| GLiClass | `embed_l<L>`, then `encode_l<L>` (L = `sequence_length`) | embed: one form, read from the asset's input names (no manifest key): either Int32 `input_ids` and `segment_ids` [1, L], which the Neural Engine refuses, so this lookup runs off the engine; or Float16 `input_hi` and `input_lo` (`id = hi * 256 + lo`, `TokenIDSplit.hiLo`) with Float16 `segment_ids` [1, L], which the engine accepts. Any other input set, shape or type fails the load as `assetMismatch`; encode: its fp16 `embeddings` [1, L, H] (H, the encoder's hidden size, is the embed output's last dimension), Float16 `attention_mask` [1, L], fp16 `label_pool` [1, `max_labels`, L], and, exactly when the member's `text_features` is true, Float16 `text_mask` [1, L]. An encode input set other than that one fails the load as `assetMismatch`, naming the inputs the graph declares and the inputs the manifest calls for | fp16 `logits` [1, ⌈n/32⌉·32] (n = `max_labels`): the labels, then zeros |

The Swift Arctic backend loads and checks the outputs of every listed graph at
initialization and reads each graph's id form from its inputs; a missing graph is an asset-mismatch refusal (R-347).

Outputs are padded to a multiple of 32 values (the engine's output
alignment); the runtime reads the first label-count values and refuses
another width or type as an inference failure. Both member factories prefer the
Neural Engine by default; each Swift factory accepts a compute unit at load
(`computeUnit`, nil meaning the form's own). Loading follows the compute
ladder from the preferred unit, subject to the process's engine-refusal policy;
a missing asset fails at once. Core AI can place a graph whose
types the unit refuses elsewhere without reporting it, and exposes no
engine-only load and no query of where a graph landed, so placement is
proven by a stack sample. The fp16 live check (`ArcticFP16LiveIntegrationTests`, env `MOOT_ARCTIC_FP16_MEMBER`)
reports `loaded_on` as the unit the member's `selector.aimodel` load succeeded on (`ModelPlacements`), the same for
every length, and requires the Neural Engine. That is the load path; a stack sample stays the placement proof. The lab export (the model lab's reference implementation in
`shared/coreai/export_finders.py`) exports every seed run of every variant the router
config names and records, per group, the reference spans whose send lists
(each span a one-span record, bins mode) differ between the Core AI seed means
and the lab's.

The standalone `arctic-cls-multihead-v1` package's Swift graph (`selector.aimodel`) is a float32 graph with
Int32 inputs and one `main`; the engine refuses those types, so it loads on
the GPU.

**Rust ONNX standalone selector (ADR 0042).** Rust runs a standalone `arctic-cls-multihead-v1` package on ONNX
Runtime only, initialized through OnnxRuntimeLib, with the Arctic ONNX member's input form (`OnnxArcticSelector`).
Beside `selector_manifest.json` and `templates/`, its folder holds:
- `vocab.txt`, the WordPiece vocabulary Swift's standalone selector reads;
- `model.onnx`, with its external weights file beside it when the export writes one;
- Optional `model.onnx.export-receipt.json`, the measured peak (§ Measured-peak receipts beside a model asset);
  a symlink, directory or FIFO at this path is `unsupportedPackage`;
- `reference.json`, the lab's run of the same package (**Parity**, below).

The folder may also hold the Swift form's `selector.aimodel` and that asset's receipt; each port reads only its own
asset. A folder without `model.onnx` is refused as `assetMismatch`. Rust reads no `model.safetensors`, `config.json`
or `tokenizer.json`. The checkpoint the lab exports in this form is FA-v12 (48 columns).

- **Manifest.** `schema_version` 1, `architecture`, `template_sha256`, `heads` (each with `labels` and `kind`),
  `threshold` and `top_k` are read as before. The manifest adds the ONNX member's `output` block (the output's `name`
  and total `width`, then each head's `name`, `width` and `columns` `[start, end)`) and `sequence_lengths`, which
  must be `[512]`. `head_hidden_size` is not read.
- **Inputs.** Float16 `input_high`, `input_mid` and `input_low`, each token id split into base-64 digits so that
  `id = (high * 64 + mid) * 64 + low`, and Float16 `attention_mask` (1 for a real token, 0 for padding), each
  [1, 512]. There is no token type input: the graph holds the zeros. The ids are `[CLS]`, the span's WordPiece ids
  and `[SEP]`, padded to 512 with the `[PAD]` id.
- **Output.** One output, named by `output.name`, of shape [1, `output.width`]. It holds every head's
  pre-activation logits, computed inside the graph, each head in the columns the `output` block gives it and each
  head's columns in its `labels` order. The block lists the heads in column order, and the host reads that order
  from it; no head order is fixed beyond it (ADR 0045). FA-v12 lists the checkpoint's own head order: `categories`
  [0, 20), the variant heads, then `main_category`, `validity`, `invalidity_reason` and `followup`, 48 in all.
- **Refusals at load.** The package is refused as a broken standalone manifest is (`assetMismatch` through the
  manager) when `output.heads` omits a head, adds one or names one twice, when a head's `width` is not its label
  count, when the column ranges, in the order the block lists them, do not run back to back from 0 to
  `output.width`, or when the graph's inputs or output are not the ones named here.
- **Scoring.** The host applies each head's activation to that head's columns: a sigmoid per column for
  `multilabel`, a softmax over the head's columns for `categorical`. There is no temperature. The span list then
  follows the standalone policy (§ Finder router, **Standalone Arctic package**), which does not change, and
  `arctic_selector_policy_v1.json` still pins it.
- **Parity.** `reference.json` takes the single-length form a handed Arctic member uses (below): `length` 512 and
  `spans`. Each span carries its `input_ids` and `probabilities`, an object that gives each head's probabilities
  in its `labels` order, keyed by head name. Rust's probabilities must be within 0.01 of every one of them, on every
  span. This is a gate, because it compares the port with the lab's run of the same package.

The
sequence lengths are C4 v2's: factoid 1088, fact 1152. Integer fields at both
levels (`schema_version`, `max_labels`, `sequence_length`,
`head_hidden_size`, and package `span_budget`) read as § Template library v4 reads them: an integral
number written `2.0` is an integer, a non-integral one refuses the manifest.
Arctic `sequence_lengths` entries instead require integer literals: `512.0`
and `512.5` both refuse the member.

**Validation**, first refusal wins, each reason naming its family:

1. "invalid finder package manifest": unreadable (including a missing
   `router_config_sha256`), not well formed for both parsers
   (`FactJSONKeys.wellFormed` / `json_is_well_formed`: a byte-order mark, a
   trailing comma, nesting past 64; checked before the decoder), a key
   repeated in an object, `schema_version` not 3, another `architecture`,
   `diagnostic_only` true, `span_budget` of the wrong type or outside 1...2046,
   or finders other than exactly `factoid` and `fact`;
2. the template identity ("selector template …": file set, per-file SHA-256
   and the digest of the sorted `name\tsha\n` lines), then the library's own
   validation;
3. "invalid finder router": `router_config.json` unreadable, its SHA-256 not
   `router_config_sha256`, the config breaking its rules (not well formed for
   both parsers, checked before the decoder; a repeated key; a
   name that is not an id, a value out of range; a template listed in two
   groups), or its groups not exactly the two finders; then "invalid finder
   level map" (**Level map** above); then, only when `finder_loop_sha256` is
   there, "invalid finder loop parameters" or the parameters' own refusal
   (§ Finder loop);
4. per finder in name order (`fact`, then `factoid`):
   - "invalid finder labels": empty, not strictly sorted, `label_texts` keys
     other than the labels, or a text empty or holding a reserved GLiClass
     marker;
   - "finder labels differ from templates": the labels are not exactly the
     library's templates of the finder's shape;
   - "invalid finder router": the router group's templates are not the
     labels;
   - "invalid finder members": variant ids other than the router group's, a
     variant with no seed, or a directory name that is not an id, is used
     twice in the package, or exists as a link (resolving anywhere but the
     package's own child of that name, a sibling seed included);
   - then each seed member in variant (config) and seed order, "invalid
     GLiClass finder member": the member manifest is unreadable or breaks its
     rules (schema version 2, so a schema 1 manifest is refused; architecture;
     the loading port's runtime; non-empty sorted labels; `max_labels` equal to
     the label count; positive `sequence_length` and `temperature`; a
     `class_token_pooling` of `first` or `average`, so a missing field or any
     other value, `First` and `null` included, is refused, with no default;
     a `text_features` that is present and not a JSON bool, `null` included),
     its labels are not the finder's,
     or `max_labels` is not the finder's label count, or its `tokenizer.json`
     is unreadable or does not name the two boundary tokens (§ GLiClass
     runtime, **Prompt**); then "invalid finder labels": one of the finder's
     label texts holds either of that member's two boundary tokens, compared
     on Unicode scalars (bytes in Rust); or "invalid Arctic
     finder member": the member manifest is unreadable or breaks its rules
     (schema version, architecture, the one multilabel `categories` head with
     distinct non-empty labels, `head_hidden_size` at least 1, positive
     `temperature`, and schema 2 `sequence_lengths`), its labels are not the
     finder's, or its largest listed length is less than `span_budget` + 2.
     Neither port reads a member's `config.json`: Core AI runs the lab's
     exported graphs (R-347), and the Rust ONNX form has the one length 512.
     The standalone Rust selector reads no `config.json`: its graph has the one
     length 512 (**Rust ONNX standalone selector**).

Member files are hash-checked as 1a's package is: the activation builds one
runtime descriptor per member over every file the member holds, and the
manager checks each file's SHA-256 before it loads. The `package` section
of `kgf_finders_v2.json` (written by `kgf_finders_v2.py`) holds one case per
rule; both ports run it in the integration group, since each case writes and
loads a package in a temporary directory (Swift
`FactFinderPackageIntegrationTests`, Rust
`tests/integration/fact_finder_package_integration.rs`, run with
`GROUP=integration`).

**Split.** The Arctic span split over the package's `vocab.txt` (section
"Arctic selector span split") takes the selector's budget. The optional
`selector_manifest.json` `span_budget` defaults to 510 and is in 1...2046; <!-- external -->
the standalone selector uses 510. The manifest SHA-256 in the execution
identity covers the budget; the span rule version remains `arctic-span-split-v2`.

**Members.** GLiClass: every `<<` in the span becomes `< <`, left to right
and non-overlapping, as Python `str.replace` does, so `<<<` becomes `< <<`;
the members were trained on that form. The span then goes into one GLiClass
prompt over the finder's label texts in canonical order, at the member's
shape; each probability is `sigmoid(logit / temperature)`. A span that still
holds `[CLS]` or `[SEP]`, or the member's own boundary tokens where its
tokenizer's are not those two (§ GLiClass runtime, **Prompt**), is an invalid
request. Arctic: the span as written,
over the categories head; each probability is `sigmoid(logit / temperature)`
with the member's temperature. For n content tokens, including `[CLS]` and
`[SEP]` gives t = n + 2; the smallest listed L >= t is selected. No such L
refuses the request as `requestLimitExceeded` in both ports (Rust's text:
"selector input requires source splitting"). The finders report it to their
caller as `needsSubdivision`, the mapping `RuntimeFactExtractor` gives
`requestLimitExceeded`, in both ports; never as `unavailable`, so the work
does not stay queued to fail again. IDs are padded to L with the
`[PAD]` id, the attention mask is 1 for real tokens and 0 for padding, and Rust
uses zero token type IDs. A Swift member that carries `tokenizer.json`
tokenizes the span with it: `<s>` and `</s>` take the places of `[CLS]` and
`[SEP]` in t, padding uses `<pad>` (id 1), and a span that holds the literal
text of `<s>`, `<pad>`, `</s>`, `<unk>` or `<mask>` is refused
(`RuntimeFailure.reservedMarker`). The span split still counts over the
package's `vocab.txt`, whichever file the member carries. The standalone Arctic selector uses length 512 and
budget 510 (R-347). The standalone Arctic selector's `find` refuses a
source whose selector ids, `[CLS]` and `[SEP]` included, number more than 512 as an invalid request with the text
`selector source exceeds 512 tokens`, before any scoring or register, in both ports (Swift
`RuntimeArcticFactSelector.find`; in Rust, the ONNX standalone selector's `find`).
512 ids are accepted. After the 512-id window, the selector's `find` reports a
runtime failure to its caller by kind (ADR 0031), in both ports:

| Runtime failure | The caller sees |
|---|---|
| `requestLimitExceeded` | `needsSubdivision` |
| `resourceDenied`, `unavailableBackend`, `unsupportedPackage`, `assetMismatch` | `unavailable` |
| `deadlineExceeded` | `timedOut` |
| `malformedOutput` | `malformedResponse` |
| `reservedMarker` | `invalidRequest` |
| a cancellation, `inferenceFailed` | `inferenceFailed` |

Rust maps each row to its `FactExtractionError`. Swift maps the refusals the
same way and rethrows a cancellation or `inferenceFailed` as the
`RuntimeFailure` itself. Unlike `RuntimeFactExtractor`, which reports
`inferenceFailed` as `unavailable`, the selector keeps a failed run distinct:
GeniusLocusKit's source run retries `inferenceFailed` and `timedOut`, while
`unavailable` stops that provider (GENIUSLOCUSKIT_SPEC; Swift `runSources`, Rust
`run_sources`).

A handed fp16 Arctic member's `reference.json` holds
`labels`, `temperature` and `lengths`, one entry per listed L with its
`spans`. Each span carries `probabilities`, the lab's run of the same exported
package, and `probabilities_fp32`, the lab's float32 model. The member's
probabilities must be within 0.01 of `probabilities` at every length; this is
a gate, because it compares the port with the lab's run of the same package, as
the finder bar of § KGFact acceptance tolerances does. The export's gap to the
lab's model is the file's `fp16_vs_fp32` and the package receipt's `parity`
(bar 0.01, `gate` false). It is reported, not gated, and is not measured
again.

A member with one length may hand the single-length form instead: a top-level
`length` (one integer) and `spans` beside `labels` and `temperature`, in place
of `lengths`. Its spans carry `input_ids` and `probabilities`, and may carry no
`probabilities_fp32`. The gate is the same: within 0.01 of `probabilities` on
every span, at that length. The lab leaves out spans that do not fit the
length. Where the package's `package_receipt.json` records `reference_spans`,
the check scores exactly that many spans. Otherwise it scores every span in the
file. Either way it skips none.

**A finder package over its bar loads, and its gap is recorded.** Some handed finder
packages miss the 0.01 bar themselves, and the lab hands them anyway (Bob,
2026-12-11: "it goes, with the gap recorded"). The receipt and its `parity` are read from the lab copy by the
parity tests; a member shipped with no receipt (FAL-v8 and FAW-v3, the FA-v28 and FA-v29 Core AI members) loads,
and its gap is the lab copy's. FA-v28 and FA-v29 are not 1.2.0 defaults and have no `models.json` entry or required
row; they ship with the finder tier setting. This rule applies only to a
member that hands the single-length `reference.json` form, whose spans carry one
set of `probabilities`. A member that hands the multi-length form (above, with
`probabilities_fp32` beside `probabilities`) is always gated at 0.01 against
`probabilities`, whatever its receipt says. That file's `probabilities` are the
lab's run of the same exported package, and its receipt's `parity` measures the
export against the lab's model, not that run. The Arctic Core AI members FAW-v3,
FAS-v4 and FAL-v8 are this case: their receipts read `within_bar` false, and they
stay gated. For a single-length member, the package receipt says which case
applies:
- **Receipt `parity.within_bar` true.** The lab's own run of the package met the
  bar, so the 0.01 gate above holds for the port. A port more than 0.01 away is
  a port defect.
- **Receipt `parity.within_bar` false** (FGL-v3 at 0.02127, FGW-v1 at 0.06433).
  The package's own form is already outside the bar, so a 0.01 gate cannot hold
  for any port. The member loads. The check reports the port's largest gap beside
  the receipt's `parity.own_reference.max_abs` and gates nothing.
- **Receipt with no `parity.within_bar`.** Gated as before.
- **A member inside a router export, with no `package_receipt.json`.** The
  router's `export.json` records that member's gap for each runtime, as
  `members.<member id>.runtimes.<runtime>.<runtime>_vs_lab_max_abs_probability`.
  For example, `fact_gliclass_fg_v35_s42` in the FAW-v3 router has
  `runtimes.coreai.coreai_vs_lab_max_abs_probability` 0.0163. A gap above 0.01
  reads as `within_bar` false; one at or below 0.01 reads as true. A member with
  no such entry is gated as before. A router member that carries its own
  `package_receipt.json` follows that receipt.

The receipt's `parity.gate` is the lab's own setting and is false for every
finder package; moot does not read it.

**Loading.** Each seed member is one selector pass and one runtime
descriptor, charged its measured receipt (§ Measured-peak receipts); each
classification leases the member for one request. A batch prefetch runs the
passes one at a time over every record (§ Stage-ordered prefetch), so each
member loads once per batch.

**Recipe.** `kgf-finders-selected-tiny-v2` plus the span rule version and the
template digest, so switching selector kinds or span rules re-extracts. The
execution identity covers the Tiny package, the manifest's SHA-256 (which pins
the router config) and `vocab.txt`'s (the split), and every member descriptor
in pass order, so changing any of them re-extracts. The shared vectors are
`kgf_finders_v2.json`, `kgf_router_config_v2.json`,
`kgf_router_parity_v2.json`, `signal_quant_v1.json`,
`gliclass_selector_v1.json` (rewrite,
markers, scoring) and `gliclass_prompt_ids_v1.json` (prompt ids and windows),
all in `Tests/Conformance/`.

## Finder loop

The finder loop finds a memory's fact targets by scoring windows of its words,
keeping each kind's score peaks, shrinking each peak, merging the shrunk spans
into blocks and packing the blocks into extractor payloads (C7 form). The
contract source is ai-model-lab's `docs/reference/loop-finder-handover.md` at <!-- external -->
c49590de (S-477, R-347 item 2). Both ports implement it the same way (Swift
`FactFinderLoop` and `FactFinderLoopParameters` in FactExtractionKitProviders;
Rust module `fact_finder_loop` of the providers crate). Every step is pure: scores and token counts come from the caller's
closures, and the loop does no I/O.

**Not switched on.** The loop is built and proven against the lab's vectors,
but the product does not call it. Switch-on waits for aimodel's stage (b) and
the F8 pick. Nothing checks `window_tokens` against a member's own window
until then.

**Parameters** (`FactFinderLoopParameters`, built from the bytes of a
PARAMS.json-shaped JSON object). The 13 blanks are one validated set read from <!-- external -->
the package, never constants (S-113 (5)). Every blank is required, with no
default, and no value is written in the sources:

| Blank | Type | Ruling |
|---|---|---|
| `reference_commit` | string | S-107 (1) |
| `window_tokens` | integer ≥ 1, finder tokens | S-105, S-106 |
| `step_words` | integer ≥ 1 | Q-625-SETTING |
| `peak_mode` | `height` or `zscore` | Q-625-SETTING |
| `peak_height`, `peak_prominence`, `peak_z` | number | Q-625-SETTING |
| `shrink_sides` | `left`, `right` or `both` | Q-625-SETTING |
| `trim_words` | integer ≥ 1 | Q-625-SETTING |
| `drop_rule` | `step` or `peak` | Q-625-SETTING |
| `drop` | number ≥ 0 | Q-625-SETTING |
| `payload_budget` | integer ≥ 1, extractor tokens | S-77 (3), S-101 |
| `max_targets` | integer ≥ 1 (N) | S-109 (1) |

Refusals are `invalidRequest`, with the same text in both ports, prefixed
"invalid finder loop parameters: ". The first failing check wins, in the lab's
order (`lab/loop_handover.py:38-66`): <!-- external -->

1. not well formed for both parsers (`FactJSONKeys.wellFormed` /
   `json_is_well_formed`), a repeated key, or not a JSON object: "not a
   well-formed JSON object";
2. "unknown blanks: a, b" (the unknown names in code-point order) and
   "unfilled blanks: x (ruling), …" (the missing or null blanks in the table's
   order, each with its ruling); when both apply, "unknown blanks: …;
   unfilled blanks: …" after one prefix;
3. `window_tokens`, `step_words`, `trim_words`, `payload_budget`,
   `max_targets`, in that order: an integer literal (no fraction, no exponent,
   not a boolean, so `10.0` and `true` are refused) of at least 1, else
   "<name> must be an int at least 1";
4. `reference_commit` a string with a character outside Python's
   `str.isspace` set, else "reference_commit must be a non-empty string";
5. `drop`, `peak_height`, `peak_prominence`, `peak_z`, in that order: a JSON
   number (integer or float, not a boolean), else "<name> must be a number";
6. `drop` at least 0, else "drop must not be negative or NaN";
7. `peak_mode`, `shrink_sides`, `drop_rule`, in that order: "peak_mode must be
   one of height, zscore", "shrink_sides must be one of left, right, both",
   "drop_rule must be one of step, peak".

**Package hook.** The finder package's manifest may pin `finder_loop.json` by <!-- external -->
an optional `finder_loop_sha256` string (§ Finder router package). Without the
pin the file is not read, even when present, and the package has no loop
parameters (Swift `finderLoop` nil, Rust `finder_loop` None), so every package
that loaded before loads unchanged. This differs on purpose from the level
map, which refuses an unpinned file. With the pin, a file that is unreadable or
whose SHA-256 (lowercase hex of its bytes) is not the pin is refused with
"invalid finder loop parameters"; otherwise the parameters' own refusal passes
through unchanged (Rust `load` returns it as the bare text). A
`finder_loop_sha256` that is not a string is the manifest refusal "invalid
finder package manifest". The step runs after the level map and before the
per-finder checks; the quality-level copy of a package keeps its parameters.

**Algorithm.** Text offsets count Unicode scalars, and kinds compare and sort
in code-point order. `eps` is 1e-9 and the payload joiner is " ... " (Swift
`FactFinderLoop.eps` / `.joiner`, Rust `EPS` / `JOINER`).

- *Words*: the maximal runs outside space, tab, LF and CR.
- *First wave*: from word 0, each window is the widest span from its start
  whose text holds at most `window_tokens` finder tokens (found on the running
  sum of the words' counts, then narrowed while the joined text counts more; a
  single over-width word stays). The next start is `step_words` later; the wave
  stops at the window that reaches the last word. The first wave is scored in
  one call.
- *Peaks*: per kind (a missing score is 0.0), a local maximum is a run of equal
  values above both neighbours, taken at its middle. In `height` mode a peak
  needs score ≥ `peak_height` and prominence ≥ `peak_prominence` − eps; in
  `zscore` mode a population standard deviation above 0 and a z-score ≥
  `peak_z` − eps, with plain left-to-right sums. Peaks are listed in kind
  order, then window order.
- *Shrink*: each peak trims `trim_words` words per step from the left, the
  right, or the left and then the right (`shrink_sides`). A step is rejected,
  ending that side, when the score falls by at least `drop` − eps from the
  previous kept span (`step`) or from the peak (`peak`). All live peaks' asks
  go to the score closure together, once per round, in peak order. A closure
  that answers another count than it was asked is refused with
  `invalidRequest("finder loop scores differ from the windows asked")`.
- *Blocks*: one target per shrink result, sorted stably by kind, start and
  end; a target of the same kind that starts at or before the previous block's
  end merges into it.
- *Left out*: for the blocks whose kind the caller leaves out, kind → its
  target count; those blocks are not packed.
- *Packing* (C7 form): next-fit, one kind per payload. A kind change closes the
  open payload; so does a block whose addition would flag it. A payload is
  flagged `oversize` when its input tokens exceed `payload_budget` (S-108) and
  `over_targets` when its targets exceed `max_targets` (S-110); the two flags
  are bits of one bitmap. A block flagged on its own is emitted alone. Nothing
  is dropped.

**Vectors.** `Tests/Conformance/finder_loop_vectors_smallest3.json` (the lab
run's three smallest cases, copied byte for byte and pinned by its SHA-256
`006a2bff31daeed4c4124df89383371cda92270c86b65d3209e4f9113059ec8a` in both
ports) is replayed through `run` with closures over the recorded inputs only,
and every field compared; `finder_loop_params_r5.json` is the run's <!-- external -->
PARAMS.json, which must parse to the vectors' `params`. Both tests read the committed files and run in the integration group. <!-- external -->
The package hook's tests write packages and run in the integration group. The
full 40-case replay is opt-in in the integration group: `MOOT_FINDER_LOOP_RUN`
names the lab run folder, whose `vectors/vectors.json` is streamed one case at <!-- external -->
a time; Swift skips the test when the variable is unset, and the ignored Rust
test refuses to run without it.

## GLiClass runtime

The Swift (`CoreAIRuntimeClassifierFactory`, Core AI) and Rust
(`OnnxGliclassBackendFactory`, ONNX Runtime) runtimes serve the finders' GLiClass members
only (ADR 0002). A member's manifest is required: a GLiClass descriptor that
lists no `member_manifest.json` is refused as an unsupported package. The ports
follow these rules alike. Rust also checks cancellation and the request
deadline around every window, where Swift leaves the deadline to the manager and
checks task cancellation per window:

- **Shape.** A member runs at its manifest's `max_labels`, `sequence_length`,
  `temperature`, `class_token_pooling` and `text_features`. Each port's exported
  graph carries its head, so neither port reads a member's `config.json`. Each
  port's check is its graph's input set, which holds `text_mask` exactly when
  `text_features` is true: Swift's encode inputs (§ Finder router package, the
  GLiClass graph row) and Rust's ONNX inputs (§ Finder router package, **Rust
  ONNX GLiClass member**).
- **Text features.** A member whose `text_features` is true scores each label
  against the window's text tokens, not against one pooled row. The text tokens
  are the positions from the window's `<<SEP>>` through its last real token
  (the closing boundary token included, padding excluded). The head is
  GLiClass's cross-attention scorer: each label's pooled row attends over the
  text tokens' projected features, and every other position is masked out of
  its keys. Its definition is the GLiClass library's: `CrossAttnScorer`, fed
  the text tokens through the model's text projector, with the checkpoint's
  own weight names. Both ports run it inside the exported graph and feed the
  graph's `text_mask` input, Float16 [1, L]: 1 at
  those positions, 0 at every other. Each
  window has its own `<<SEP>>`, so each window has its own mask. The parity
  reference for both ports is the probabilities in the lab copy of the member's
  `reference.json`, compared within 0.01 by the member parity tests; `reference.json`,
  `package_receipt.json`, `form_record.json` and `lab_scores.json` are lab evidence those tests
  read, a shipped package omits them, and no load reads or checks them. The member follows its package
  receipt's `parity.within_bar`. When it is true, the comparison is gated at
  0.01. When it is false, the member loads and the comparison is reported beside
  the receipt's `parity.own_reference.max_abs`: FGW-v1 is over the bar in both
  forms, Core AI at 0.0232 and ONNX at 0.0643 (§ Finder router package, **A finder
  package over its bar loads, and its gap is recorded**), as the Arctic member's
  `probabilities` are. The gap to the lab's model (`parity.vs_lab`, 0.0294 for
  FGW-v1's Core AI form) is reported, not gated.
- **Graph (Swift).** A member prefers the Neural Engine for its fp16
  `embed_l<L>` / `encode_l<L>` pair (section "Finder router package"), unless the
  factory names a unit. The embed can run on the engine only in the Float16
  hi/lo form; an Int32 embed runs off it.
- **Refusals.** No labels, or more labels than the descriptor allows, is
  refused by the runtime manager before the backend runs, as `inferenceFailed`
  (MODELRUNTIMEKIT_SPEC § Request and feature boundary); package load fixes a
  finder's labels, so no finder call reaches it. Text over 131,072 UTF-8 bytes
  is `requestLimitExceeded` (a finder member's 64 KiB descriptor limit applies
  first, with the same kind), which the finders report to their caller as
  `needsSubdivision`, never `unavailable`, as for an over-length Arctic span
  (§ Finder router package, **Members**). Source or label text
  holding exactly `<<LABEL>>`, `<<SEP>>`, `[CLS]` or `[SEP]`, or the member's
  own two boundary tokens (**Prompt**), is
  `reservedMarker`, compared on Unicode scalars (bytes in Rust). Plain `<<` is
  ordinary text. The package load refuses a label text holding the fixed four
  as "invalid finder labels" (§ Finder router package, **Validation**), and,
  at each GLiClass seed member, a label text holding that member's two
  boundary tokens, read from its `tokenizer.json`, with the same refusal. The
  member load takes no label texts and checks none. An unloaded backend is `unavailableBackend`, checked after
  the request is validated and windowed. Fact-extraction callers report
  `reservedMarker` as an invalid request.
- **Prompt.** `<open><<LABEL>>t1…<<LABEL>>tN<<SEP>>text<close>`, tokenized as
  the member's HF `tokenizer.json` does. `<open>` and `<close>` are the two
  special tokens of the file's `TemplateProcessing` `single` template, around
  its one sequence: `[CLS]` and `[SEP]` for the ModernBERT English members,
  `<bos>` (id 2) and `<eos>` (id 1) for the multilingual mmBERT member (FG-v35,
  FGW-v1). The `<<LABEL>>` and `<<SEP>>` ids, and the padding id, are the
  file's added tokens `<<LABEL>>`, `<<SEP>>` and its pad token (`[PAD]` or
  `<pad>`), never constants: 50368, 50369 and 50283 for the English members,
  256000, 256001 and 0 for FGW-v1. Added tokens are split out of the raw text
  first, leftmost and then longest, each to its id. `lstrip` / `rstrip` absorb
  the adjacent whitespace. The rest follows the file, which has one of two
  shapes, and a file of neither shape fails the load as `assetMismatch`:
  - **Byte-level BPE** (the English members): the NFC normalizer, then the
    normalized added tokens, then byte-level BPE. Swift reproduces the
    reference ids of `gliclass_prompt_ids_v1.json` against the tokenizer
    fixture `gliclass_tokenizer_v1.json`.
  - **Metaspace BPE** (FGW-v1): the normalizer is exactly `Replace` (`" "` to
    `▁`); the pre-tokenizer is exactly `Metaspace` (`▁`, prepend scheme
    `always`, split true); the model is `BPE` with `byte_fallback` true,
    `fuse_unk` true, an `unk_token` in the vocabulary, no `dropout`, no
    `continuing_subword_prefix` and no `end_of_word_suffix`. Each piece is
    merged by merge rank; a character with no vocabulary entry becomes its
    UTF-8 bytes as the `<0xNN>` byte tokens. Swift reproduces the `input_ids`
    of the member's `reference.json`.

  Rust encodes with the `tokenizers` crate over the member's file, with the
  file's own truncation and padding cleared.
- **Long input.** Prompts longer than the window limit, the sequence length,
  are windowed. The label block and specials go into every window. The source
  ids are cut into slices of `capacity = length − overhead`, overlapping by
  `min(32, capacity / 4)`. More than 32 windows, or no room beside the label
  block, is `requestLimitExceeded` (**Refusals**).
- **Pooling.** A label's span is `[start, end)`: `start` is the label's
  `<<LABEL>>` position, and `end` is the next label's position. The last label's
  `end` is the window's `<<SEP>>` position for a member with `text_features`
  true, whose text features are the text tokens (**Text features**). For a
  member with `text_features` false it is the window's end, and its text
  features come from position 0, inside the exported graph in both ports. A
  label's pool row is one of two modes:
  - `first`: weight 1 at `start`, weight 0 at every other position.
  - `average`: weight 1/(end - start) at every position of the span, 0 elsewhere.

  Both ports build these rows on the host and feed them to the graph's
  `label_pool` input.

  A member's mode is the `class_token_pooling` in its `member_manifest.json`
  (§ Finder router package), and a member has no default mode in either port.
  The `pooling` section of `kgf_finders_v2.json` gives expected
  pool rows, pooled rows and scores, including a synthetic `first` member; both
  ports compare them exactly.
- **Scores.** Each window's logit becomes `sigmoid(logit / temperature)`, and
  each label keeps its maximum over windows.

## Judge stage

The KGFact chain is selector → Tiny → judge (contract 2.0.0 C17). The judge is
a spam filter: it scores every candidate the parser accepted and never decides.
Its confidence becomes the stored fact's confidence. Whether a fact is stored
is the estate's confidence floor (§ Confidence floor); after storage, every
extracted fact is provisional until the user accepts or declines it
(GENIUSLOCUSKIT_SPEC, LOCUSKIT_SPEC). The model judges are the cross-encoder
judges (§ Cross-encoder judge): `cross-encoder-judge-v1`, which both ports run
(Swift on `coreai`, Rust on `onnx`), and `cross-encoder-judge-v2`, which both
ports run too (Swift on `coreai`, Rust on `onnx`, ADR 0043). The Bonsai judges are retired in both ports (ADR 0033):
neither port knows `bonsai-heads-v1` or `bonsai-lora-v1`, so a package naming
either is refused as "unsupported judge architecture", like any other unknown
kind, and fact extraction is off by the invalid-package rule (§ Switch). No
release shipped a Bonsai package, so no estate needs an upgrade step for it.
Each judge tier is its own judge package with its own id; the estate
runs whichever package `fact_extraction.judge_package` names, and which package
is the default is not ruled (S-464 item 7, S-494 item 5). The test-only stub
judge `stub-judge-v1` runs the stage, its switch and its package contract
without a model.

**Contract.** `FactJudge` (Swift protocol, Rust trait) judges one
`FactJudgeCandidate`: the filled payload's `template`, `variant` (none for the
flattened finder library) and `fields`. The span text and the source's access
posture (`FactSourceAccess`, § Jev judge) are passed alongside. The judge never
sees the projected triple. It returns a `FactJudgment` (1.33.0):

| Case | Meaning |
|---|---|
| `local(confidence)` / `Local { confidence }` | an on-device judge's confidence in [0, 1]; the estate's floor decides |
| `jev(pTrue, cut)` / `Jev { p_true, cut }` | the Jev judge's p(true) in [0, 1] and the cut of the candidate's template group; kept at or above the cut, dropped below |
| `unjudged` / `Unjudged` | no judge decided; the parser's confidence stands |

The on-device judges (the runtime judge, the cross-encoder judges, the stub)
answer
`local` and never read the access posture, because nothing leaves the device;
each also exposes its raw confidence as `score(candidate, spanText)` /
`score(candidate, span_text)`, which the judge runtime backend serves.

**Stage.** `SelectedTinyFactExtractor` scores each parsed candidate that will
be stored, in parse order:

- The candidate's `FactCandidate.confidence` is the judge's confidence. With
  the judge stage off (switch off or absent, package installed or not) it stays the parser's fixed 0.5. Both are provisional
  once stored.
- The payload carries the same value as `confidence`, and the confidence of
  the entry that routed the span to the template (contract C16 v3) as
  `finder_confidence` (§ Template library v4, payload fields).
- Deduplication runs first: a repeat of a stored candidate from a later entry
  is neither stored nor sent to the judge, and the stored one keeps its first
  span's confidences.
- A `local` verdict drops nothing here: the floor decides later. A `jev`
  verdict below its cut is not stored, with the reason
  `<template>:below_jev_cut` (`SelectedTinyFactExtractor.belowJevCutReason` /
  `BELOW_JEV_CUT_REASON`) in candidate order, before that span's parse
  refusals (both ports, pinned by one expected list); at or above it the
  candidate is stored with p(true) as its confidence and judge source `jev`
  (`ShapedFactCandidate.judgeSource` / `judge_source`, encoded only when `jev`,
  so a local candidate encodes as before). An `unjudged` verdict keeps 0.5.
  A judge that returns a value
  that is not finite or lies outside [0, 1], and any judge error but
  `unavailable`, fails the source with `inferenceFailed` (message prefixed
  `judge: `). It is never a subdivision request. `unavailable` (the judge's
  runtime cannot run it now: no memory, a deadline) is passed on as
  `unavailable("judge: …")`, so the source waits and is tried again, as for a
  finder member (1.17.0). Swift task cancellation propagates unchanged.

**Switch.** The effective judge switch is the served estate's
`fact_extraction.judge` preferences row (`on` or `off`; GENIUSLOCUSKIT_SPEC
§ Estate preferences table, set with `mootx01 preference`) when it is set,
else the installed
judge package manifest's `default_switch`, else `off`; an explicit setting
always wins. `fact_extraction.judge_package` names the package, an absolute
directory read beside `selector_package` (Swift `ArcticSelectorConfiguration`
`judgeState`, Rust AriaMcpKit `runtime/fact_chain_settings.rs:24`). The
default is data, never a package name: a package whose manifest declares
`default_switch: "on"` (the chosen judge) runs once installed, one that
declares nothing (the cross-encoder packages, `default_switch` below) stays off. `mootx01 models install`
writes `judge_package` and never `judge`. The manifest's defaults are read
(`FactJudgeDefaults.declared` / `FactJudgeDefaults::declared`) only when the
setting leaves them a say: absent, or `on` (for its `default_cut`); with the
setting `off` the manifest is not read for the switch.

- Effective switch off, package installed or not: the stage is off, every
  candidate keeps confidence 0.5 (no judge score is written), and the
  extractor's execution identity is the judge-off formula byte for byte. An
  estate that ran the judge before this switch existed, with a package that
  declares no default, re-extracts once, because its identity no longer
  carries the judge.
- Switch `on` with `judge_package`: the judge package identity (the SHA-256
  of `judge_manifest.json`) is folded into the execution identity (Swift
  appends `:judge:<identity>`; Rust appends it to the hashed identity text),
  so turning the judge on or changing it re-extracts. The cut is the estate's
  `fact_confidence_floor` (GENIUSLOCUSKIT_SPEC, Fact review); while the estate
  sets none, the package's `default_cut` applies in its place: the selected
  extractor carries it as `defaultConfidenceFloor` / `default_confidence_floor`
  (a `FactExtractor` member, nil / `None` by default and without a judge), and
  GeniusLocusKit reads it only when the floor key is absent.
- Switch `on` without `judge_package`:
  `invalidRequest("fact_extraction.judge on needs fact_extraction.judge_package")`;
  fact extraction is off.
- `judge_package` not an absolute path to an existing directory (both ports check it), the package
  invalid, or `judge_package` present without `selector_package` (the judge is
  checked against the selector's templates, so it cannot stand alone): fact
  extraction is off, the same rule as an invalid selector package, whatever
  the switch says.

**Package.** `judge_manifest.json` carries:

| Field | Rule |
|---|---|
| `schema_version` | 2, an integer literal, read by the same rule in both ports (1.16.0): a float token (`2.0`) is "judge manifest is invalid"; a negative or over-range integer is "unsupported judge manifest schema_version". Schema 1 carried a keep/discard `threshold`; it is refused rather than read with the threshold ignored |
| `architecture` | a supported judge kind: `stub-judge-v1` (tests only), `cross-encoder-judge-v1` or `cross-encoder-judge-v2`; any other, the retired `bonsai-heads-v1` and `bonsai-lora-v1` included, is "unsupported judge architecture" in both ports. Both ports know every kind; each refuses by name a runtime it does not run (`runtime`) |
| `runtime` | the runtime the model files are for: `coreai` (Swift, every model judge) or `onnx` (Rust, every model judge); `candle` is a known runtime no port runs. Required for a model judge (a cross-encoder), checked before `prompt_format`; absent for the stub, which has no model files. A package is valid only in the port that runs its runtime for its architecture; a known runtime the port does not run for it is refused by name, "judge package is for the <runtime> runtime; this port runs <the port's runtime>": Swift says "this port runs coreai" for `candle` and `onnx`; Rust says "this port runs onnx" for `coreai` and `candle`. Any other runtime is "unsupported judge runtime" in both ports |
| `prompt_format` | a non-empty named format id. A model judge's must be its own rendering for its architecture and runtime (the table below the field table), else "judge prompt_format is not the architecture's own"; the stub ignores it |
| `max_tokens` | a model judge's longest text, an integer literal (not `1024.0` or `1e3`) in 1...2047 (the lab's text cap), stated by every model package, so both ports refuse the same texts. For `cross-encoder-judge-v1` on `coreai` it is the Core AI asset's fixed `input_ids` length, which Swift checks when the asset compiles. For the cross-encoder it is the length every pair is cut to; `cross-encoder-judge-v1` pads every pair to it, and `cross-encoder-judge-v2` pads to the smallest of its `rungs`, the last of which is `max_tokens`. Absent for the stub |
| `files` | a model judge's role → package-relative path map with exactly its roles (table below); absent for the stub. A path is `/`-separated with no empty, `.` or `..` component and no backslash. A Core AI asset role names a directory (the `.aimodel`) holding at least one pinned file; every other role names a pinned file |
| `template_sha256` | equals the installed selector package's library digest (`SelectorTemplatePackage.installedLibrary` / `installed_template_library`), so the judge and selector agree on the templates |
| `default_switch` | optional: `on` or `off`, the judge stage's state when `fact_extraction.judge` is absent. Any other value or type is "judge manifest default_switch must be on or off" in both ports. Because the manifest now carries switch data, a key repeated anywhere in it, or text not well formed for both parsers (`FactJSONKeys.wellFormed` / `json_is_well_formed`: a byte-order mark, a trailing comma, nesting past 64), is "judge manifest is invalid" in both ports. The cross-encoder packages write none, so they stay off until the estate sets the switch (S-475 item 4) |
| `default_cut` | optional: a JSON number in 0...1 (not a string or a boolean; -0 reads as 0 in both ports), the confidence floor while the estate's `fact_confidence_floor` is unset and the stage runs. Out of rule is "judge manifest default_cut must be a number from 0 to 1" in both ports. A cut alone does not turn the stage on |
| `files_sha256` | every other regular file in the package, keyed by `/`-separated relative path, with its lowercase SHA-256; the manifest itself and the install record `model-package.json` (1.16.0) are excluded; the pin for `export-receipt.json` is optional |
| `start_chip` | optional string, model judges only: `gpu`, `neural_engine` or `cpu`; absent means `neural_engine`. Any other value, including a non-string, is refused at load with "judge manifest start_chip must be gpu, neural_engine or cpu", after the roles check, before the `cross-encoder-judge-v2` fields below, and before the package files are hashed. The cross-encoder judges (v1, v2, on Core AI in Swift and on ONNX Runtime in Rust) prefer that unit on the compute ladder; a process that starts `cross-encoder judge` GPU-first moves a `neural_engine` preference to the GPU. The stub loads no model and does not read it (S-665). Rust refuses the same values at the same point (`judge_start_chip.rs`, used by `fact_judge_package`; both ports check it), and refuses `coreai` packages by runtime first. The loader never reads `package_receipt.json` (S-644) | <!-- external -->
| `vitisai` | optional, read on `onnx` model judges only. These are the VitisAI settings the lab measured the form with, and MOOT applies them when the session registers VitisAI (§ The compute ladder). The shape is an object with exactly `experiment_features`, an array of non-empty strings, and `provider_options`, an object whose values are strings. Any other shape is refused at load with "judge manifest vitisai must be experiment_features and provider_options", after `start_chip` and before the `cross-encoder-judge-v2` fields. Absent means VitisAI gets no extra settings |
| `scores_columns` | `cross-encoder-judge-v2` only, and required there: the width of the asset's scores output (`scores` on `coreai`, `logits` on `onnx`), an integer of at least 1, else "judge manifest scores_columns must be a positive integer" |
| `labels` | `cross-encoder-judge-v2` only, and required there: how many of the leading scores columns are the classifier's logits, an integer in 1...`scores_columns`, else "judge manifest labels must be an integer from 1 to scores_columns" |
| `support_index` | `cross-encoder-judge-v2` only, and required there: the logit column whose softmax is P(true), an integer in 0..<`labels`, else "judge manifest support_index must be an integer below labels" |
| `rungs` | `cross-encoder-judge-v2` only, and required there: the input lengths the asset has functions for, a non-empty array of integers, each at least 1, strictly ascending, the last equal to `max_tokens`, else "judge manifest rungs must be ascending positive integers ending at max_tokens". An `onnx` asset has one input length, so on `onnx` `rungs` is exactly `[max_tokens]`, else "judge manifest rungs must be [max_tokens] on onnx" |
| `asset_sha256` | `cross-encoder-judge-v2` only, and required there: the fingerprint of the `model` asset (below), else "judge manifest asset_sha256 does not match the model asset" |

A model judge's own `prompt_format` is fixed by its architecture and runtime
(S-578 item 2), in both ports:

| `architecture` | `runtime` | own `prompt_format` |
|---|---|---|
| `cross-encoder-judge-v1` | `coreai` | `cross-encoder-nli-chunkmax-v1` |
| `cross-encoder-judge-v1` | `onnx` | `cross-encoder-nli-chunkmax-v2` |
| `cross-encoder-judge-v2` | `coreai` | `cross-encoder-nli-chunkmax-v2` |
| `cross-encoder-judge-v2` | `onnx` | `cross-encoder-nli-chunkmax-v2` |

Every other pairing is "judge prompt_format is not the architecture's own".
The runtime is checked first, so a package for a runtime the port does not run
gets the runtime's refusal whatever its format.

The `cross-encoder-judge-v2` fields are read only for that architecture, in
both ports. Each integer among them (`scores_columns`, `labels`, `support_index`
and every element of `rungs`) must be an integer literal: a float token such
as `3.0` or `1e1` is refused with that field's own text. They are checked in
the table's order, and the first broken one is the refusal. The asset
fingerprint `asset_sha256` is computed from the manifest's own pins, not from
the files: take every `files_sha256` entry under the `model` role's directory;
for each, write one line, its path relative to that directory, a NUL (U+0000),
its pinned lowercase SHA-256 hex, and a line feed (U+000A); sort the lines by
the UTF-8 bytes of the relative path; the fingerprint is the lowercase hex
SHA-256 of the lines' UTF-8 text, joined with nothing between them. The
shipped `coreai` packages satisfy it. On `onnx` the `model` role names a file,
and the fingerprint is that file's pinned SHA-256, which is the asset SHA-256
the model lab's handed record names.

No judge architecture's manifest defines a `threshold` or a `provisional`
field (S-464 items 5, 6): the cut the export was measured at is
`default_cut`, and a tier's provisional mark is the status of its package's
row, not manifest data.

Any rule broken means the package is invalid, with the rule's reason. A
symbolic link or other non-regular entry refuses the package. Unlike the
selector manifest, which pins only `templates/` (`template_files_sha256`),
the judge manifest pins all model files. Only the export receipt may be unpinned. Files are hashed as
streams, so a model file of a gigabyte is never read into memory to be hashed.

| Judge | `coreai` roles (Swift) | `onnx` roles (Rust) |
|---|---|---|
| `cross-encoder-judge-v1` | `model` (the `.aimodel` asset), `tokenizer` | `model` (`model.onnx`, a file), `tokenizer`; no `config` | <!-- external -->
| `cross-encoder-judge-v2` | `model` (the `.aimodel` asset), `tokenizer` | `model` (`model.onnx`, a file, with its external weights file beside it under the name the graph records), `tokenizer`; no `config` | <!-- external -->

**Loading (1.17.0).** Both ports validate every rule and read the tokenizer
when the package loads, and load the model for the judge's first call: Swift
compiles its Core AI asset on its first chunk scored, Rust builds the
cross-encoder's ONNX Runtime session through ModelRuntimeKit's walk when the
judge's backend loads, before any chunk is scored (§ Cross-encoder judge;
ADR 0083). A failed load is kept, so every later call fails the source at once.
A Wait engine refusal is not a failed load: the judge reports it as
`unavailable`, so the source waits (§ The compute ladder).
A valid manifest over files that are not a model fails the source at the first
call in both ports. The product's judge loads through the runtime manager
(§ Measured-peak receipts of finder members and judges), once per backend load.
A Swift build without Core AI refuses a model package after its manifest and
files validate. The Rust cross-encoder needs no feature: it is in every build.

**Stub judge.** `stub-judge-v1` reads `stub_judge_table.json`:
`{"default_confidence": c, "entries": [{"template", "fields", "confidence"}]}`.
An entry is keyed by its template and its non-empty fields as sorted
`name=value` pairs; a candidate with no entry gets `default_confidence`. A
table that does not decode, or repeats a key, is an invalid package.
Confidences are not range-checked at load; one outside [0, 1] fails the
source at judge time. The stub loads through the real activation path, so the
switch and manifest are exercised end to end.

**Cross-encoder judge (S-464, S-475, S-476, S-578).** A cross-encoder judge
is an NLI sequence classifier (DeBERTa-v2/v3): it reads a premise, a chunk of
the span, and a hypothesis, the claim, and the judge returns one P(true) in
[0, 1] for the fact (Swift `CrossEncoderJudge`, Rust
`cross_encoder_judge::CrossEncoderJudge`, both answering `local`). Two
architectures carry it. `cross-encoder-judge-v1` is a model that emits P(true)
itself; Swift runs it on `coreai` and Rust on `onnx`. `cross-encoder-judge-v2`
is a model that emits the classifier's scores, from which the host takes
P(true); Swift runs it on `coreai` and Rust on `onnx`. The model lab ships four int4
packages: J-v23 int4 and J-v30 int4 as `cross-encoder-judge-v2` on `coreai`,
and J-v23 int4 and J-v30 int4 as `cross-encoder-judge-v1` on `onnx`. It also
ships four fp16 packages: J-v23 fp16 and J-v24 fp16 as
`cross-encoder-judge-v2` on `coreai` (`start_chip` `neural_engine`,
`default_cut` 0.5874 and 0.5722, no `default_switch`), and J-v23 fp16 and
J-v24 fp16 as `cross-encoder-judge-v2` on `onnx` (`default_cut` 0.5874 and
0.5722, no `start_chip` or `default_switch`; their fields are under **Rust,
`cross-encoder-judge-v2` on `onnx`** below). The four int4 packages
render `cross-encoder-nli-chunkmax-v2` at `max_tokens` 512; their
`default_cut` is 0.84 for both J-v23 int4 packages, 0.6 for J-v30 on `coreai`
and 0.59 for J-v30 on `onnx`. Each is its own package with its own id, and
each carries its own `tokenizer`: the two J-v23 int4 packages carry the same
file, the two J-v30 int4 packages carry the same file, and J-v23's and J-v30's
differ. Swift also runs `cross-encoder-judge-v1` on `coreai`, rendered
`cross-encoder-nli-chunkmax-v1`, which none of the int4 packages uses.

- **Swift, `cross-encoder-judge-v1` on `coreai`.** Swift runs the `model` asset
  through Core AI, loaded preferring the manifest's `start_chip` unit, then the units below it
  on the compute ladder as reported fallbacks (§ The compute ladder; recorded as `cross-encoder
  judge`). The asset has two functions at the package's `max_tokens` M:
  `embed_l<M>` (`input_ids` int32 [1, M] → `embeddings` float16 [1, M, H]) and
  `encode_l<M>` (`embeddings`, `attention_mask` float16 [1, M] → `p_true`
  float32 [1]). The embed output is fed to encode as it is, under the shared
  Core AI execution gate. Any other function name, input set, shape or scalar
  type is `invalidRequest` `cross-encoder judge asset is not embed_l<M>
  input_ids -> embeddings, encode_l<M> embeddings, attention_mask -> p_true`.
  The asset emits P(true) itself: the softmax over the classifier's logits, at
  the entailment column, is inside the graph. Every pair is padded to M.
- **Swift, `cross-encoder-judge-v2` on `coreai`.** The same load, unit
  preference and placement name. For every rung R of the manifest's `rungs`
  the asset has `embed_l<R>` (token ids → `embeddings` float16 [1, R, H]) and
  `encode_l<R>` (`embeddings` float16 [1, R, H], `attention_mask` float16
  [1, R] → `scores` float16 [1, `scores_columns`]). `embed_l<R>` takes its ids
  in one of two forms, read from its inputs (no manifest key) and the same on
  every rung: `input_ids` int32 [1, R] (the int4 packages); or `input_hi` and
  `input_lo` float16 [1, R], with hi = id / 256 and lo = id % 256 made on the
  host (ModelRuntimeKit `TokenIDSplit.hiLo`; ADR 0026), the fp16 packages,
  whose Neural Engine graph takes no int32. H is read from the asset, not
  pinned (J-v23 1024, J-v30 768, J-v24 768). Any other function set, input
  set, shape or scalar type, or rungs whose id forms differ, is
  `invalidRequest` `cross-encoder judge asset is not embed_l<R> input_ids ->
  embeddings or embed_l<R> input_hi, input_lo -> embeddings, encode_l<R>
  embeddings, attention_mask -> scores for each rung`, when the asset
  compiles. A token id outside 0...524_287 on a hi/lo asset is
  `inferenceFailed` `cross-encoder judge token id is outside 0...524_287, the
  hi/lo form's range`. Each chunk's pair, n tokens with its specials, is fed at the
  smallest rung R with R ≥ n (`CrossEncoderJudgeMath.rung(for:rungs:)`: with
  rungs [64, 128, 256, 512], n = 64 is fed at 64 and n = 65 at 128); its
  `embed_l<R>` output is fed to `encode_l<R>` as it is, under the shared Core AI
  execution gate. The chunk's P(true) is the softmax over `scores[0..<labels]`,
  shifted by the largest of them and computed in Double, at `support_index`
  (`CrossEncoderJudgeMath.probability(scores:labels:supportIndex:)`); the
  columns past `labels` are not read. A pair whose length is not one of the
  asset's rungs is `inferenceFailed` `cross-encoder judge pair length is not a
  rung`; an embed that returns no `embeddings` is `inferenceFailed`
  `cross-encoder judge embed returned no embeddings`; a `scores` output that is
  missing or is not `scores_columns` float16 values is `inferenceFailed`
  `cross-encoder judge output is not scores_columns scores`. The shipped
  packages declare `scores_columns` 32, `labels` 3, `support_index` 0 and
  rungs [64, 128, 256, 512] at `max_tokens` 512.
- **Rust, `cross-encoder-judge-v1` on `onnx` (R-357).** Rust runs `model.onnx` <!-- external -->
  on ONNX Runtime, initialized only through OnnxRuntimeLib
  (`onnx_runtime_lib::initialize`), with a session built by the product's
  pinned `ort` crate on the compute ladder from the manifest's `start_chip`
  unit: the NPU, the GPU, then the CPU, each rung registering OnnxRuntimeLib's
  provider lists for its unit, and its placement is the unit the session
  loaded on (§ The compute ladder; `onnx_cross_encoder::OnnxCrossEncoder::load`).
  A walk that ends on a failed rung is `invalidRequest`
  `cross-encoder judge: <reason>`. A runtime that does not initialize ends the
  load before the walk in the no-rung failure, its reason the runtime's status
  (ADR 0114). A refused walk (a Neural Engine refusal, or the GPU barred after
  one: § The compute ladder) and a no-rung ending, every rung the walk tried
  absent or the runtime not started, are `unavailable`
  `cross-encoder judge: <reasons>`, the reasons being the walk's or the
  runtime's, as for every Rust ONNX loader (§ The compute ladder, Failure). The session's inputs must be exactly
  `input_ids` and `attention_mask`, both int64, in either order, and its
  outputs exactly `p_true`, float32
  (`cross_encoder_session_signature::check_session_signature`), else
  `invalidRequest` `cross-encoder judge model is not input_ids, attention_mask
  -> p_true` (`NOT_THE_JUDGE_SIGNATURE`), and no placement is recorded. Every
  pair is padded to `max_tokens` (the model's fixed [1, 512]). The chunk's
  P(true) is the `p_true` output: the softmax over the classifier's logits, at
  the entailment column, is inside the graph. A run that fails, or a `p_true`
  that is missing or not one value, is `inferenceFailed` `cross-encoder judge:
  <reason>`. The model seam is `CrossEncoderScorer::p_true`
  (`cross_encoder_scorer`, re-exported from `cross_encoder_judge`), one padded
  pair's ids and mask in, its P(true) out. The providers crate has no engine feature: the cross-encoder, the
  finders, NuExtract, GLiClass and Arctic all build in every build.
- **Rust, `cross-encoder-judge-v2` on `onnx` (ADR 0043).** Rust runs `model.onnx` with the v1 judge's <!-- external -->
  ONNX Runtime initialization, session build on the compute ladder, placement and load failures (above): a walk that
  ends on a failed rung is `invalidRequest`, and a refused walk or a no-rung ending, a runtime that does not initialize
  included, is `unavailable`, with the walk's or the runtime's reasons. The session takes the input form the Rust ONNX finder members and the
  standalone selector take (§ Finder router package, **Rust ONNX Arctic member**): float16 `input_high`, `input_mid`
  and `input_low`, each token id split by the shared base-64 token-id split so that
  `id = (high * 64 + mid) * 64 + low` (MODELRUNTIMEKIT_SPEC, **Token ids on the engine**), and float16
  `attention_mask`, each [1, `max_tokens`]. It returns one output, `logits`, of `scores_columns` values, float16 or
  float32 (both are read). Any other
  input set, name or shape, or any other output, is `invalidRequest` `cross-encoder judge model is not input_high,
  input_mid, input_low, attention_mask -> logits`, kept as the v1 signature refusal is, and no placement is
  recorded. A token id past the split's range is `inferenceFailed` `cross-encoder judge: inferenceFailed`: the
  split's own failure, under the judge's prefix. Every pair is padded to
  `max_tokens`, its one rung. The chunk's P(true) is the softmax over `logits[0..<labels]`, shifted by the largest of
  them and computed in f64, at `support_index`: the rule Swift's v2 uses. The columns past `labels` are not read. A
  run that fails, or a `logits` output that is missing or is not `scores_columns` values, is `inferenceFailed`
  `cross-encoder judge: <reason>`. The model seam stays `CrossEncoderScorer::p_true`, so the chunking, the length
  rule and the maximum over chunks are the same for both architectures. J-v23 fp16 and J-v24 fp16 on `onnx` each declare
  `scores_columns` 4 (its `logits` width), `labels` 3, `support_index` 0 (entailment, the model's label 0) and
  `rungs` [512] at `max_tokens` 512.
- **Who takes the softmax.** The v1 model holds the softmax in both ports; only
  the v2 asset leaves it to the host. That follows the architecture, not the
  port.
- **Tokenizer.** Both ports accept exactly the one `tokenizer.json` shape the <!-- external -->
  packages carry and refuse any other, and an unreadable file, with
  `invalidRequest` `cross-encoder judge tokenizer is invalid`, when the
  package loads:
  - the model is `Unigram` with `byte_fallback` false, an `unk_id` inside the
    vocabulary, and every entry a `[piece, score]` pair with a non-empty piece
    and a finite score;
  - the normalizer is exactly `Sequence` [`Replace` (Regex `\s{2,}|[\n\r\t]`
    to `" "`), `NFC`, `Strip` (left false, right true)] and the pre-tokenizer
    exactly `Metaspace` (`▁`, prepend scheme `always`, split true), bare or as
    a one-step `Sequence`; each is compared as a whole JSON object, so no other
    key is allowed and a JSON bool never equals a number;
  - the post-processor is `TemplateProcessing` whose `pair` is
    `[CLS] A [SEP] B [SEP]` (the type ids are not read), with `[CLS]` and
    `[SEP]` each one id in its `special_tokens`;
  - every added token is special, not normalized, and has no `lstrip`,
    `rstrip` or `single_word`; `[PAD]` is among them, and its id pads the feed;
  - no vocabulary or added-token id lies outside Int32, and no two vocabulary
    pieces share an id.

  Encoding is HF `tokenizers`' `encode(text, add_special_tokens=False)`. The
  added special tokens are split out of the raw text first, the longest match
  first, and each maps to its id, so a literal `[CLS]` in a span is that token.
  Each section between them is normalized (a run of two or more Unicode
  white-space characters, and each `\n`, `\r` and `\t`, becomes one space;
  then NFC; then trailing white space is stripped). Its spaces become `▁`, a
  `▁` is prepended unless the section starts with one, and it is split before
  each `▁`; an empty section gives no tokens. Each piece is segmented by
  Unigram Viterbi over the vocabulary scores: a character no piece covers is
  unknown, scored at the lowest vocabulary score minus 10, and adjacent
  unknowns fuse into one `unk_id`. Swift implements this by hand
  (`CrossEncoderTokenizer`; its Unigram part mirrors ModelRuntimeKit's
  `LLMLinguaXLMTokenizer`). Rust runs the `tokenizers` crate over the same
  file with the file's own truncation and padding cleared, so every count is
  the lab's.
- **Rendering `cross-encoder-nli-chunkmax-v1` and `cross-encoder-nli-chunkmax-v2`**
  (Swift `CrossEncoderJudgeText` and `CrossEncoderPromptFormat`, Rust
  `cross_encoder_judge_text` and `CrossEncoderPromptFormat`). Each id fixes the
  chunk size, the stride (none), the overlap (none), the claim text and the
  sentence splitter; changing any of them would need another id (S-476 item 2).
  The two formats differ only in the sentence splitter; everything else below
  is shared.
  - The hypothesis is the lab's claim text (`claim`):
    `json.dumps({"fields": …, "template": …}, sort_keys=True)` with Python's
    default `ensure_ascii=True`: every field, empty or not; no variant; keys
    sorted; `", "` and `": "`; and each string is escaped as Python's `ensure_ascii` escapes it: `"` and
    `\` escaped, `\b \f \n \r \t` by name, every other character outside
    U+0020...U+007E as lowercase `\uxxxx`, and one above U+FFFF as its UTF-16
    surrogate pair.
  - The premise is the span text as given, cut into sentences
    (`splitSentences(_:format:)` / `split_sentences(text, format)`; Swift's
    one-argument `splitSentences(_:)` is chunkmax-v1): the text is split into
    lines at U+000A only; each line is cut into pieces; each piece is stripped
    as Python strips and dropped when empty; a `"\n"` item stands between
    lines; when nothing but `"\n"` items is left there are no sentences.
    - chunkmax-v1 cuts a line after `.`, `!` or `?` at a run of one or more
      Python white-space characters (`(?<=[.!?])\s+`, Python's `str.isspace`).
    - chunkmax-v2 cuts there too, and also after U+3002 `。`, U+FF01 `！`,
      U+FF1F `？` or U+FF1B `；` at a run of zero or more white-space
      characters (`(?<=[.!?])\s+|(?<=[。！？；])\s*`). The white space at a cut
      is dropped and each ender stays on its sentence. U+FF0E `．` and every
      other full-width mark is not a cut. So `四。終わり` is [`四。`, `終わり`];
      `甲。　乙` (U+3000 after the ender) is [`甲。`, `乙`]; `a。。b` is
      [`a。`, `。`, `b`]; `問？答！済；了` is [`問？`, `答！`, `済；`, `了`];
      `x．y` and `a.b` (no white space after `.`) are one sentence each.
  - The sentences are packed into premise chunks (`packChunks` /
    `pack_chunks`) greedily, in order, joined with one space. A chunk closes
    before a sentence that would take it past 400 tokens (`chunkTokens` /
    `CHUNK_TOKENS`, counted without specials), so a sentence of more than 400
    tokens is a chunk of its own. No sentences give one empty premise.
  - Each chunk's pair is `[CLS]` premise `[SEP]` claim `[SEP]`, with only the
    premise cut from the right until the pair fits `max_tokens` (HF
    `truncation='only_first'`); the claim is never cut (`pairIDs` /
    `pair_ids`).
  - The model feed is the pair's ids right-padded with the `[PAD]` id, and an
    attention mask of 1 for each real token and 0 for padding: to
    `max_tokens` for `cross-encoder-judge-v1` (Swift writes the mask as
    float16; Rust writes the ids and the mask as int64), and to the chunk's
    rung for `cross-encoder-judge-v2` (the mask float16; on `onnx` the ids
    go in as the three float16 digit planes).
  - The judge's P(true) is the maximum of its chunks' P(true), scored in
    order. Each chunk's P(true) must be finite and in [0, 1], else the source
    fails as `inferenceFailed` `cross-encoder judge: P(true) is not a
    probability`.

  The model lab's reference implementation of the rendering is in
  `shared/common/checker_text.py` (`split_sentences`, the chunkmax-v2 <!-- external -->
  splitter, and `pack_chunks`; the 400-token chunk is its
  `CHECKER_KINDS['nli']`), and the lab copy of each package's `reference_vectors.json` states <!-- external -->
  it in its `rendering` block. `reference_vectors.json`, `run_b_scores.jsonl`, `package_receipt.json` and `ship_record.json`
  are lab evidence that the validation tests read from the lab copy; a shipped judge omits them, and no
  load reads them. Every mention of them below means the lab copy, in the folder `MOOT_JUDGE_LAB_DIR` names.
  With `MOOT_JUDGE_LAB_DIR` unset, only those lab-evidence checks are skipped; the int4 cross-encoder judge case
  still runs in both ports against the shared Conformance fixture.
- **Length rule (S-476 item 3).** The claim's tokens without specials, plus
  the pair's 3 specials, are counted before any chunk is built and before any
  model work. When that count is at least `max_tokens`, no premise token
  fits, and the source fails as `inferenceFailed` with the same reason in
  both ports: `cross-encoder judge: claim is <n> tokens with the pair's
  specials, leaving no premise token in the package's max_tokens <m>` (Swift
  `CrossEncoderJudgeText.lengthRefusal`, Rust
  `cross_encoder_judge_text::length_refusal`). A long span is never refused:
  it is chunked.
- **Loading and trust.** Reading the package checks the tokenizer (both
  ports) and, for `cross-encoder-judge-v2`, the manifest's fields and asset
  fingerprint (both ports), and loads no model. Swift compiles the asset on the
  first chunk it scores, once per activation, and keeps a failed compile. Rust
  builds the ONNX Runtime session through ModelRuntimeKit's walk when the
  judge's backend loads, before it scores any chunk, and keeps it; a
  failed session build or a session whose inputs and outputs are not its architecture's
  gives `invalidRequest`. A runtime that cannot start is a no-rung walk: the host sees
  `unavailableBackend` and the in-process judge reports `unavailable`. A Wait engine refusal during
  that build is not kept: the judge reports it as `unavailable` and the source
  waits (§ The compute ladder; ADR 0083). The pinned files are hashed
  again before the model is read: Swift on the judge's first call
  (`VerifiedFactJudge`), Rust just before the session is built. The pins sit
  in the package they cover, so they catch corruption, not a hostile author:
  on the Rust side a package is operator-trusted.

**Cross-encoder vectors.** `Tests/Conformance` holds byte copies of the <!-- external -->
packages' `reference_vectors.json`, each with 20 cases and 4 `extra_cases`: <!-- external -->
the span, the claim, each chunk's text and exact `input_ids`, and the lab's
P(true). Most cases and one extra case need more than one chunk, and the
extra case `extra:claim-over-limit` is marked `over_limit` (no chunks, no
P(true)). Each copy pins one rendering over one tokenizer:

| Copy | Package | Pins |
|---|---|---|
| `cross_encoder_judge_v1.json` | J-v23, `cross-encoder-judge-v1` | chunkmax-v1: the claims, sentences, chunks and pair ids with the J-v23 tokenizer, each pair padded to 512 | <!-- external -->
| `cross_encoder_judge_j_v23_int4_coreai.json` | J-v23 int4, `cross-encoder-judge-v2` on `coreai` | chunkmax-v2 with the J-v23 tokenizer, each chunk at its rung of [64, 128, 256, 512]; the P(true) the Core AI package must give | <!-- external -->
| `cross_encoder_judge_j_v30_int4_coreai.json` | J-v30 int4, `cross-encoder-judge-v2` on `coreai` | chunkmax-v2 with the J-v30 tokenizer, each chunk at its rung; the P(true) the Core AI package must give | <!-- external -->
| `cross_encoder_judge_j_v23_int4_onnx.json` | J-v23 int4, `cross-encoder-judge-v1` on `onnx` | chunkmax-v2 with the J-v23 tokenizer, each pair padded to 512; the P(true) the ONNX package must give | <!-- external -->
| `cross_encoder_judge_j_v30_int4_onnx.json` | J-v30 int4, `cross-encoder-judge-v1` on `onnx` | chunkmax-v2 with the J-v30 tokenizer, each pair padded to 512; the P(true) the ONNX package must give | <!-- external -->

`cross_encoder_tokenizer_v1.json` is a byte copy of the J-v23 <!-- external -->
`tokenizer.json`, the same file in every J-v23 package. The J-v30 <!-- external -->
`tokenizer.json` (16 MB, the same file in both J-v30 packages) is not <!-- external -->
committed, so the two J-v30 copies' ids are checked only when
`MOOT_CROSS_ENCODER_JUDGE_V30_ONNX` or `MOOT_CROSS_ENCODER_JUDGE_V30_COREAI`
names a J-v30 package folder, with that folder's tokenizer. The tests pin each
copy's SHA-256.
`cross_encoder_tokenizer_edges_v1.json`, written by <!-- external -->
`cross_encoder_tokenizer_edges_v1.py` beside it from HF `tokenizers` and the <!-- external -->
lab's `checker_text` functions, holds edge strings' ids and their chunkmax-v1 <!-- external -->
sentence and chunk results. `cross_encoder_tokenizer_edges_v2.json`, written <!-- external -->
by `cross_encoder_tokenizer_edges_v2.py` beside it from the same tokenizer and <!-- external -->
the lab's chunkmax-v2 `split_sentences`, holds the chunkmax-v2 sentence and
chunk results of edge strings with the CJK enders; its ids and pair ids are
the v1 edges file's. Both ports' integration tests check against these files
exactly: the claim renderings, the tokenizer ids, the sentences and chunks,
and each chunk's text and pair ids (Swift also each v2 chunk's padding to its
rung). They also check the length refusal with a scorer that fails if called,
and the maximum over the chunks with a fake scorer; no model is loaded.

**Real cross-encoder packages.** The tests that score a shipped package read
it from outside the repository, so they are in the integration group
(R-365). Each reads its package folder from an environment variable and
returns without checking anything when the variable is unset:
`MOOT_CROSS_ENCODER_JUDGE_V23_COREAI` (Swift, J-v23 int4 on `coreai`),
`MOOT_CROSS_ENCODER_JUDGE_V30_COREAI` (Swift, J-v30 int4 on `coreai`),
`MOOT_CROSS_ENCODER_JUDGE_V23_FP16_COREAI` (Swift, J-v23 fp16 on `coreai`, placed on the Neural Engine),
`MOOT_CROSS_ENCODER_JUDGE_V24_FP16_COREAI` (Swift, J-v24 fp16 on `coreai`, placed on the Neural Engine),
`MOOT_CROSS_ENCODER_JUDGE_V23_ONNX` (Rust, J-v23 int4 or J-v23 fp16 on `onnx`, told
apart by the manifest's `asset_sha256`),
`MOOT_CROSS_ENCODER_JUDGE_V24_ONNX` (Rust, J-v24 fp16 on `onnx`) and
`MOOT_CROSS_ENCODER_JUDGE_V30_ONNX` (Rust, J-v30 int4 on `onnx`). The
`onnx` packages also need `ORT_DYLIB_PATH`, the ONNX Runtime library: with a
folder set and `ORT_DYLIB_PATH` unset, the Rust test fails. Rust also reads the
tokenizer of either J-v30 folder (`MOOT_CROSS_ENCODER_JUDGE_V30_ONNX` first,
else `MOOT_CROSS_ENCODER_JUDGE_V30_COREAI`) to check both J-v30 copies' ids. Each first checks which
package its folder holds. The fp16 checks need the lab copy under `MOOT_JUDGE_LAB_DIR`;
without it the int4 checks use the shared Conformance fixtures. The lab's `reference_vectors.json` has <!-- external -->
the SHA-256 of its committed copy for an int4 package and the SHA-256 the test pins for an fp16 one
(J-v23 fp16 on `onnx`: `34d9e7a1…`), and a Rust fp16 `onnx` folder's manifest names its model by the
SHA-256 the test pins, in `asset_sha256` and the model's `files_sha256` (J-v23 fp16 `c57341a2…`, J-v24
fp16 `692e20f7…`; J-v24 fp16 on `onnx` pins its model only). Each then loads the package through
`FactJudgePackage` with the selector digest given explicitly. It scores every
case twice; the two values must be identical and each within 0.01 of the
lab's P(true) (§ KGFact acceptance tolerances; S-494 item 4), and the
over-limit case is refused.

**Vectors.** `Tests/Conformance/fact_judge_stage_v2.json` holds the spans, the
Tiny raw outputs, the stub table, and the expected stored facts (template,
fields, `confidence`, `finder_confidence`), rejected reasons and outcome with
the judge off and on, at floors at, between and above the confidences, with
confidences outside [0, 1]; the floor values `FactConfidenceFloor` accepts;
untyped floor cases; and the package-validation cases. Both ports run it.

### Jev judge (1.33.0)

An optional cloud judge: TypeSafe's
`jev-latest`, asked one noul per candidate. Measured on 5,366 truth-labelled
facts it ranks true over false facts at AUC 0.888 (chat) and 0.847 (meetings)
on the fact group, against 0.495 and 0.476 for the on-device judge. Off by
default: it runs only when the served estate's preferences hold a key
(`fact_judge_jev.key`) and the switch is `on` (`fact_judge_jev.switch`;
GENIUSLOCUSKIT_SPEC § Estate preferences table). The host then wraps the judge
stage in `JevFactJudge` (Swift FactExtractionKitProviders, Rust
`fact_extraction_kit_providers::jev_fact_judge`) over the local judge, when one
is on, and only with a live key source: a host that cannot read the estate's
rows live builds no Jev judge, so no key is ever held that turning the switch
off could not stop. The local judge's package identity stays the only judge input to the
execution identity, so turning Jev on or off never re-extracts (the departure
from determinism this allows is recorded in the Jev nondeterministic judge decision of 2026-10-06). The judge
reads the key in force before each request (`keySource` / `JevKeySource`; the
host's reads the estate's rows, `FactChainPreferences.liveJevKey` /
`live_jev_key`), so turning the switch off or clearing the key stops requests at
once in a running server; turning it on takes effect when the server next
builds its fact extractor. Any future judge that sends text off the device MUST
check `permitsLeavingDevice` / `permits_leaving_device` before it builds a
request, as `JevFactJudge` does.

For each candidate, in this order:

1. **Gate.** `FactSourceAccess` carries the source drawer's adjective
   sensitivity and exportability raw values, its capture-time sensitivity
   (provenance bits 30-35, 1.34.0) and its vault-class flag (the host reads the
   raw bit fields, so an unknown value is refused, never read as its default).
   Text may leave the device only when exportability is public (32), both the
   adjective and the capture-time sensitivity are normal or elevated (0 or 16;
   any other value, one between the tiers included, refuses; the capture-time
   value is read because the adjective can be relabelled after capture, as
   every other gate that lets drawer text out reads it) and the source is not
   vault-class (`vaultClass` / `vault_class`, set by the host when LocusKit
   operational bit 30 is set, which vault import writes on every drawer it
   captures and the `mootx01 upgrade` vault-class step writes on drawers
   imported before, or when the drawer matches LocusKit's vault-import rule,
   `VaultImportRule` / `vault_import_rule`: channel `importedFile` and an actor
   that is not the JSON or palace importer; rulings J2 A, V1 A and R1 A,
   1.38.0). The rule leg refuses an unmarked vault drawer: a row synced from an
   older peer, one imported before the upgrade step ran, and one on a
   PostgreSQL estate, which gets no repair step. Bit 18, the reserved locked
   zone, is not read.
   `ShapedFactRequest.sourceAccess` /
   `source_access` holds it; it is not encoded, and a request built without a
   source holds `localOnly` / `LOCAL_ONLY`, which refuses. The gate runs before
   anything is built, in every judge: a refused candidate, and one whose
   template has no meaning here (`birthday`), goes to the local judge.
2. **Request.** Built as the lab's `run_jev_judge.py` built it, byte for byte
   in both ports (the shared fixture string in both test suites): sorted-key
   JSON `{"model":"jev-latest","questions":{"stated":{"criteria":{...},
   "instructions":...,"type":"noul"}},"state":{"fact":<claim>,
   "template meaning":"<template>: <meaning>","text":<span text>}}`, where the
   claim is `<template>: <field> = <value>; ...` over the non-blank fields in
   name order, and the 38 template meanings are the lab's (`JevTemplateMeanings`
   / `JEV_TEMPLATE_MEANINGS`).
3. **Transport.** One `POST https://api.typesafe.ai/v1/systemone` with
   `Authorization: Bearer <key>`, through `JevTransport` (protocol / trait).
   Swift's product transport is `URLSessionJevTransport`; Rust's is
   `NativeTlsJevTransport`, a hand-built HTTP/1.0 client over the `native-tls`
   crate already in the tree: the one fixed host and path, one request per
   connection with `Connection: close`, no chunked body (a response naming
   any `Transfer-Encoding` is refused), the name lookup bounded at 10 s on a
   helper thread, each resolved address tried in turn, the connect and every
   read and write after it (the TLS handshake included, through
   `JevDeadlineStream`) at 10 s a step and never past the whole request's 30 s
   deadline
   (`JEV_TOTAL_TIMEOUT`, Swift's resource limit), a 16 KiB header cap and a
   64 KiB body cap, reading stopped once `Content-Length` bytes arrived (so a
   connection closed without a TLS close notice, or kept open, still gives its
   answer), certificate and hostname checks at the `native-tls` defaults, and
   no redirect followed. Tests use a stub transport and canned bytes; no test
   makes a network call.
4. **Answer.** p(true) is `answers.stated.noul` of a 200 answer, a finite
   number in [0, 1]. Every failure (offline, timeout, 429 rate limit, a 3xx,
   any other status, a body over the cap, a malformed or out-of-range answer,
   any other transport error) sends that candidate to the local judge, never
   dropping or blocking it; with no local judge it stays `unjudged`. A
   failure that names the service or the path to it (offline, timeout, 429,
   a transport failure) pauses Jev for 60 s (`pauseSeconds` /
   `JEV_PAUSE_MILLIS`): every candidate in that time goes to the local judge
   without a request, so a dead or throttling endpoint costs one timeout a
   minute, not one per fact; the end of a batch (`releaseModel` /
   `release_model`) ends a pause. A 401 or 403 refuses the key: nothing more
   is sent with it until the estate holds another key. The pause and the
   refusal live in memory, per extractor: a rebuilt extractor or a restarted
   server sends one more request with a key the service refused. The host logs each
   kind of failure once per extractor. No failure, log line or
   description carries the key (`JevKey`: visible ASCII only, trimmed, its
   description, `Debug`, `dump` and mirror redacted).
5. **Cut.** By template group (`JevJudgeCuts` / `jev_cut`), from the decider
   train sets by Youden's J (lowest p on a tie): actions (`event`,
   `work_event`, `routine`, `commitment`, `schedule`) 0.89; states (`issue`,
   `item_state`, `tool_behavior`, `project_status`, `decision`,
   `rule_policy`) 0.76; every other template, factoids included, 0.75.

A stored Jev-decided fact sets KGFact operational bit 16 (`isJudgedByJev`;
LOCUSKIT_SPEC). The estate floor does not apply to it (§ Confidence floor).

## Confidence floor

The estate-wide confidence floor (contract 2.0.0 C17) is set by the user from
the moot command line (`mootx01 facts floor [VALUE]`) and stored in the
estate (GENIUSLOCUSKIT_SPEC § Fact review). The default is 0, which keeps
every candidate. `FactConfidenceFloor` (Swift) / `fact_confidence_floor`
(Rust) owns the rule:

- `validated` / `validated_confidence_floor`: a floor is a finite number in
  [0, 1], both ends included; anything else is `invalidRequest`.
- `apply(_:to: ShapedFactResult)` / `apply_confidence_floor`: drops every
  canonical candidate whose confidence is below the floor (one at the floor is
  kept; one the Jev judge decided, judge source `jev`, is kept whatever its
  confidence, because it already passed its group's cut, 1.33.0), drops the same candidates from the response, and appends
  `<template>:below_floor` per dropped candidate (its payload's template, else
  its shape id) after the result's own reasons, in candidate order. A result
  whose every candidate was dropped and whose outcome was
  `completeWithResults` becomes `rejected`; any other outcome is kept.
- `apply(_:to: FactExtractionResponse)` /
  `apply_confidence_floor_to_response`: the same for an untyped response,
  with one plain `below_floor` reason per dropped candidate.

The extraction duty applies it when a source's facts are staged, so a floor
raised later never deletes a stored fact, and a dropped fact is never shown
for review. The duty counts each dropped candidate as a rejected candidate.

## Package checks after a load (1.16.0)

A file verified before a model load must be the file the model read. The checks, both ports:
- The runtime manager verifies a package's assets before its factory loads it and again after it returns
  (MODELRUNTIMEKIT_SPEC § Package identity and loading).
- The mootai child loads the Tiny, possibly more than once (idle reap, request cap). The NuExtract runtime
  backend counts the child's launches (Swift `CoreAINuExtractFactExtractor.loadGeneration()`, Rust
  `MootAINuExtractClient::launches()`) and, after a generation that started a new child, verifies the descriptor's
  identity and assets (`validateAssets`, which checks the identity first). A file difference stops hosting the
  extractor and fails that generation and every later one with `assetMismatch`; an identity failure does the same with
  `unsupportedPackage`. Each later request returns the same refusal before any inference or child launch.
  `RuntimeLoadCounting` on the Swift engine actor counts its compile. The Rust runtime factory exposes only the
  mootai route (`load_in`), with no separate worker client.
- A model judge verifies its pinned files again before its model is read, on every load (1.18.0). A reload
  after an idle unload is such a load, so a file changed after the package was read is never loaded. Reading a
  package loads no model in either port, so activation and `models install` hold no uncharged copy. On a difference the judge refuses with "judge package
  files changed before the model loaded", the model is not loaded, and the next load checks again. The ports check
  at different times, surface the refusal under different codes and keep it differently (§ Known gaps).
- A package placed by `mootx01 models install` is also verified against its install record before any descriptor
  is built (MODELRUNTIMEKIT_SPEC § Installed packages). For a Swift extractor whose `.aimodel` sits inside one top
  folder, the record is read from the directory above that folder.

## Measured-peak receipts of finder members and judges (1.17.0)

The charge is the larger of the measured peak and the installed bytes. Without a usable measurement,
the charge is the installed bytes. Missing evidence does not block a load.

**Receipt.** A finder member directory and every model judge package (one that names a `runtime`: the cross-encoder judges; the stub names none and is charged its installed bytes) carries `export-receipt.json` when the lab measured one, schema 1: <!-- external -->
`{"schema_version": 1, "measured_peak_bytes": N}`, other keys (`runs`, `method`) ignored. Swift
`ModelPackageReceipt`, Rust `export_receipt::ModelPackageReceipt` (both ModelRuntimeKit's, MODELRUNTIMEKIT_SPEC § Receipts beside a model asset); the reading rules are the NuExtract receipt's (a
regular file of at most 64 KiB, no symlink, the first of a repeated key, JSON integers only). A judge package may pin
the receipt in `files_sha256`. The export writes it (the model lab's reference implementation in `extractor/measured_receipt.py`,
through `shared/coreai/export_finders.py --product`): the worst `phys_footprint_peak` of
three fresh-process runs of the member's live test, through this product's engine, over its
reference inputs (the member parity tests). A cross-encoder judge carries the receipt too, measured over three runs of its live test (the receipt's `method` names the test) as the larger of the footprint peak and the installed bytes: the shipped packages (the int4 pair, J-v23 and J-v30 `cross-encoder-judge-v2` on `coreai` and J-v23 and J-v30 `cross-encoder-judge-v1` on `onnx`, and the fp16 pair, J-v23-fp16-coreai charged its `measured_peak_bytes` 1083357885 and J-v24-fp16-coreai charged its `measured_peak_bytes` 653035768, both `cross-encoder-judge-v2` on `coreai`) pin `export-receipt.json` in `files_sha256`, and the validation group checks each through activation's descriptor (`MOOT_JUDGE_PACKAGES`, comma-separated package folder names under `MOOT_JUDGE_SHIP_DIR`, picks which; unset or empty means the `coreai` int4 pair, and the fp16 pair, which lives in a ship folder of its own, is named there with that folder as `MOOT_JUDGE_SHIP_DIR`): it is accepted and its charge equals the larger of the measured peak and installed bytes, or installed bytes without a measurement. J-v24-fp16-onnx, `cross-encoder-judge-v2` on `onnx`, pins its `export-receipt.json` in `files_sha256` the same way and is charged its `measured_peak_bytes` 1537821168, the larger of the footprint peak and the installed bytes over three runs of its Rust live test on the ONNX Runtime CPU provider. <!-- external -->
For an Arctic member, measurement runs every listed graph at least once; Core AI retains every compiled shape, so the receipt covers all listed graphs (R-347). The
peak is the whole test process's, so it over-counts, never under-counts, what the model adds to the drain.

**Charge.** Activation reads the receipt when it builds the descriptor (Swift
`ProcessModelRuntime.memberDescriptor` and `FactJudgeRuntime.descriptor`; Rust AriaMcpKit
`fact_finders_runtime::descriptor` and `fact_judge_runtime::descriptor`). The receipt is an asset, so its hash
joins the package identity, and `estimatedPeakBytes` is its `measured_peak_bytes`, never less than the package's installed bytes. A model judge with a lower measurement logs one line
(Swift OSLog notice, Rust stderr): `FactExtractionKit: judge <folder> export receipt measured_peak_bytes <m> is below installed <i>; charging installed`. A missing or
unparsable receipt loads: the package is charged its installed file bytes, and the receipt is the one home of a
measured peak (no recorded-peak table backs it, ADR 0303); a Tiny is charged its installed bytes
(§ The ONNX Tiny (Rust), Receipt and charge). A symlinked or
oversized receipt, or any other non-regular file at the receipt path (a directory, a FIFO, a socket), is tampering and is refused, `unsupportedPackage`.
A judge whose `files_sha256` pins a receipt it does not ship loads as one with no receipt; a present receipt that
fails its pin is refused as `assetMismatch`. A readable receipt the judge ships but `files_sha256` does not list loads too: activation's
file check lets it through, it charges the package as above, and the hash of the bytes read joins the identity.
A present but unparsable receipt still joins the package identity as an asset, so replacing it with a measured one
makes a new package. A peak past the process budget, which no
admission could ever grant, is `resourceDenied` (Swift `ProcessModelRuntime.requireFitsBudget`, Rust
`require_fits_budget`), the one refusal left: a memory fit, not a receipt rule. `mootx01 models install` follows the
same rules. The judge descriptor reads the receipt once. It checks any pin against those bytes and reads
its charge from them. Without a pin, it hashes the bytes as `judge/export-receipt.json`; an unreadable
unpinned receipt contributes no asset. A pinned receipt whose size cannot be read is listed at zero bytes.
The stub judge (test-only, no model files) needs no receipt and is charged its installed bytes.

The `fact_extraction.receipt_bypass` row is retired: with no receipt gate it had nothing to bypass.

**The judge through the runtime.** The judge is a runtime backend like every member, so it is charged, loaded and
unloaded by the process's `ModelRuntimeManager` (MODELRUNTIMEKIT_SPEC § Admission and lifetime):

- `FactJudgeRuntime.descriptor` / `fact_judge_runtime::descriptor`: the manifest, pinned files and any
  receipt listed as above, named `judge/<path>`, backend ABI `fact-judge-v1`,
  architecture the manifest's, checkpoint revision the package identity.
- `RuntimeFactJudge`: each score registers the descriptor, reserves, opens a session, classifies and releases. The
  candidate and the span travel as sorted-key JSON in the request text under the one label `true`
  (task recipe `fact-judge-score-v1`, at most 64 KiB, a 600 s deadline). A runtime refusal (`resourceDenied`,
  `deadlineExceeded`, `cancelled`, `unavailableBackend`) is `unavailable("judge model: …")`; any other runtime failure
  `inferenceFailed("judge model: …")`.
- `FactJudgeRuntimeBackend`: one loaded judge; `classify` answers its confidence as the `true` label's score;
  `unload` drops the judge and its model.
- **What the host sees from a judge's model load (ADR 0105).** In the mootai child a judge's model load gives the
  host the walk's ending, as every loader does (MODELRUNTIMEKIT_INTERFACE § 1, `runtime_failure_for_walk`): a refused
  walk (a Neural Engine refusal, or the GPU barred after one) is `resourceDenied`, and the model waits by the Neural
  Engine's rule (§ The compute ladder); a Rust ONNX walk with no rung, an ONNX Runtime that does not start included, is `unavailableBackend`; any other load failure
  is `unsupportedPackage`. Swift compiles the judge's Core AI asset on its first chunk scored, so a `RuntimeFailure`
  that load throws comes out of `classify` as itself, not `inferenceFailed`, and one thrown while the backend loads
  comes out as itself, not `unsupportedPackage`. A refusal while a loaded judge scores stays `resourceDenied`. The
  parent sees no change: `RuntimeFactJudge` reads both endings as `unavailable`, and the source waits.
  `FactExtractionError` gains no case or field for this, and its wire form does not change: the ending goes from the
  walk to the host inside the providers (Rust `judge_load_failure`, through `runtime_failure_for_walk`; Swift
  `CoreAIHostedClassifier.backend` passes a `RuntimeFailure` through as itself and turns any other load error into
  `unsupportedPackage`).
- `FactJudgeBackendRegistry`: the product factory's judge arm (`backendABI == fact-judge-v1`). Activation registers
  the validated package under the descriptor's package id; a backend load builds a fresh judge from it (Swift
  `FactJudgePackage.freshJudge()`, Rust `FactJudgeLoader::load`) without re-validating the manifest. Rust keeps the
  loader and the package's `template_sha256`, never a loaded judge, so the model the package loaded to validate is
  dropped at activation. Each port answers the digest per descriptor (2.1.0): Swift `judgeTemplateSHA256(for:)` reads
  the registered package's `templateSHA256`, Rust `judge_template_sha256(descriptor)` reads the kept digest, both nil
  when the descriptor's package id is unregistered. A child judge load (`load_backend(descriptor, Some(digest))`) takes
  that digest. A later activation under the same package id replaces the entry in both ports.

## Measured-peak receipts beside a model asset (1.27.0)

The standalone Arctic selector is charged the measured peak in the receipt beside its model asset
(`<selector_package>/selector.aimodel` in Swift, `<selector_package>/model.onnx` in Rust), by
MODELRUNTIMEKIT_SPEC § Receipts beside a model asset: a missing, unreadable or unparsable receipt, or one with no pin or no measured
peak, loads, charged the larger of the measured peak and its installed bytes (the installed bytes alone when nothing
is measured); a peak below the installed bytes is charged the installed bytes with one log line; only tampering refuses
(`unsupportedPackage`), and a peak past the process budget is `resourceDenied`. After a refusal the selector stays off.

## Stage-ordered prefetch (1.17.0)

`ShapedFactExtractor` has `prefetch(requests)` and `endPrefetch()` / `end_prefetch()` (both ports; the defaults do
nothing). `SelectedTinyFactExtractor` runs a prefetch stage by stage: each selector pass (one finder seed member)
over every request's spans, then every routed entry through Tiny, then every stored candidate through the judge.
Each answer is kept by that stage's exact inputs (the pass and the record's span texts; the prompt and the input
token budget; the candidate and its span) until the
prefetch ends, and `extractShaped` reads them first and calls a model only for what is missing, so a prefetched
request's result is the one it would have had. A stage that fails for a request stops that request's stage; the
request meets the failure again when it is extracted. Through the runtime manager each model then serves the whole
batch before the next loads, so admission unloads an idle model once per batch, not once per source. Ending the
prefetch also lets go of the judge's model (`FactJudge.releaseModel()` / `release_model`, default nothing;
`RuntimeFactJudge` unloads its idle backend): the next batch needs the judge last, after its finders and Tiny, so
admission does not unload the Tiny extractor in the mootai child, the least recently used, to load the next batch's finders.
GeniusLocusKit's fact-extraction batch calls it (GENIUSLOCUSKIT_SPEC § Fact extraction batch prefetch).

A cancelled batch stops its prefetch before the next request's stage, so no further model is called (1.20.0). Swift
reads its task's cancellation (`Task.isCancelled`); Rust's `prefetch` takes the batch's `FactBatchCancellation`, a
shared flag, and checks it at the same point.

## Observation (1.20.0)

`SelectedTinyFactExtractor` reports to an optional in-process `FactExtractionObserver` (both ports). With none it
reports nothing and behaves exactly as without the seam; the products pass none. The observer is called synchronously
on the extracting task and must return promptly; nothing it does changes the chain. The extractor writes nothing to
disk for it.

- `modelCall(stage, seconds)` is sent as each model call returns (one finder pass over a record's spans, one Tiny
  generation, one judge score), in the prefetch or in the extraction, so their order is the order the models ran.
- Once per extraction of a source request, in send order: `record` (the request's spans, its route with the
  router's decision, the seconds its finder passes took in all), then per routed entry `generation` (the span index,
  the selection, the prompt, the raw output or none for a subdivision request, the generation's seconds, and the
  parser's accepted rows with their fields and evidence and its named refusals, before a repeat of an earlier entry's
  candidate is dropped), and per scored candidate `judged` (span, selection, fields, the judge's confidence, the
  score's seconds; a repeat is never scored, so never reported). An answer kept by a prefetch is reported with the
  seconds its model call took.
- `FactTemplateSelector.routeExplained` / `route_explained` returns the route with the decision behind it: the same
  entries, and for the finder router each finder's per-variant probabilities per span and its router output (bins,
  send list with bin, sort and trusted span, bitmaps). The extractor generates from these entries, so what an
  observer sees is the route that ran. A selector without a router returns its entries and no groups (the default).
- A judge refusal is not an observation: a judge error fails the source (§ Judge stage).

The observer reaches the extractor through activation (`FactExtractorBuilder.build(observer:)`, Rust
`build_observed_fact_extraction_settle_cycle`); the KGFact acceptance harness is its consumer.

## Provider implementation modules (1.45.0)

How each port lays out code that serves one contract. These are module layouts, not behaviour.

- `focused_template_router` holds the Tiny adapter's template definitions: `TemplateChoice` (template, shape,
  primary and fallback predicates, extraction instruction), `QuestionGroup` and `TemplateQuestionBank::standard()`,
  validated on use. `specialized_fact_templates` builds one request per catalog shape, keeping only the selected
  templates authorised for that shape (`for_shape`), and builds the output schema keys (`topic`, `tiny_topic`); how
  the Rust adapter uses `for_shape` departs from § Tiny shape groups (§ Known gaps). Both serve `TinyFactTemplateAdapter`; the trained selector path reads `FactTemplateLibrary`
  instead. The Swift Tiny adapter carries its own rendering inside `TinyFactTemplateAdapter`.

## Clocks

The core library reads no clock: every time it uses arrives as a value (`FactWorkBudget.deadlineUnixMilliseconds`,
`now` parameters). The providers read the wall clock for deadlines, watchdogs, timings and pauses. Where a port
does not meet a limit below, § Known gaps says so.

- Default deadline: `RuntimeFactExtractor` uses 60 s plus 100 ms per output token when the work budget states none
  (`generatePrompt`), and always for the non-shaped `extract`, whose request carries no budget. Generation checks
  the budget's deadline as it runs.
- Fixed limits independent of `FactWorkBudget`: each finder member's classification (60 s, both ports); the Arctic
  selector (60 s); the judge runtime's score (600 s,
  Swift `FactJudgeRuntime.scoreSeconds`, Rust `SCORE_MILLIS`); the Jev request, 10 s per step or read (Swift
  `JevRequest.timeoutSeconds`, Rust `JEV_TIMEOUT`) and 30 s for the whole request in both ports (Swift's resource
  limit, `timeoutSeconds * 3`; Rust `JEV_TOTAL_TIMEOUT`).
- The mootai child: its exchange watchdog, load and `health` bounds, idle exit, stops, reap deadline and death
  breaker are ModelRuntimeKit's (MODELRUNTIMEKIT_SPEC § The mootai child). This kit's Tiny clients wait 60 s for an
  exchange when no deadline is given (configurable on the clients). The absolute deadline of the request or the work
  budget is not moved: it is forwarded unchanged and the wait is spent out of the time it allows. While the child's
  breaker is open, this kit's models report as § Models in the mootai child says.
- Timings reported to the observer or the log (extraction seconds, stage milliseconds) change nothing.
- Pauses: the Jev judge pauses 60 s after a failure (Swift `JevFactJudge.pauseSeconds`, Rust `JEV_PAUSE_MILLIS`),
  measured on a clock the host injects (`JevClock`; Rust `jev_wall_clock`, Swift's `now`); while paused the local
  judge answers.

A clock therefore decides whether a call completes, times out, falls back to the local judge or is refused; it
never changes the value extracted from a call that completes.

## Base and adapters

The extractor is one resident base with swappable LoRA adapters (ADR 0313; MODELRUNTIMEKIT_SPEC § Resident base with
LoRA adapters). FactExtractionKit owns the choice of adapter, in both ports. Status: not built in either port. The
base and adapters replace the stand-in extractor outright (ADR 0325); there is no default to move and no step that
moves one.

- **One table.** One table, `template_adapter_table_v1`, maps each template to at most one row. It is a conformance
  fixture that both ports read, so the ports cannot choose differently. No precedence rule decides overlaps. Where
  two adapters cover a template, the table names one of them: the one aimodel measured higher on that template.
- **Row forms.** A row is either an adapter row, `{"template", "adapter", "picked"}` with `picked` `measured` or
  `assigned` (an assigned row carries its cause), or a base row, `{"template": "<t>", "picked": "base"}`, which has
  no `adapter` key and names no base id. Any other `picked`, a base row with an `adapter` key, or an adapter row
  without one is refused when the table is read.
- **Base row.** A template with a base row is served by the resident base with the zero adapter (MODELRUNTIMEKIT_SPEC
  § Resident base with LoRA adapters). The choice is `serveBase`; it is made without asking the loader, so it is never
  `adapter <id> not installed`. There is one resident base, so the row has nothing to match against it and adds no
  refusal.
- **Template with no row.** A template that is not in the table is unavailable on the adapter path, with the
  reason `no adapter for <template>`.
- **Adapter not installed.** A template whose adapter is in the table but not installed is unavailable, with the reason
  `adapter <id> not installed`.
- **Adapter refused.** A template whose adapter ModelRuntimeKit refused at load is unavailable, with that refusal as
  the reason.
- **No fallback.** The base serves a template only through its base row: it never stands in for a template with no
  row, or for an adapter that is missing or refused, and no other adapter does either.
- **The product's extractor (ADR 0326).** In both ports the product's selected extractor generates through the
  resident engine: for each template, the engine step that the template's choice names (`serve(adapterID)` with that
  adapter, `serveBase` with the zero adapter). The product builds no extractor from a Tiny package, and the
  `fact_extraction` extractor package key selects nothing. The base and adapters it loads are the installed default
  ones for the port's runtime (INSTALLER_INTERFACE, `models.json`). With no base installed, fact extraction is
  unavailable with the reason `resident base not installed`.
- **The shipped table.** The 12 templates attribute, characteristic, commitment, confirmation, event, pattern,
  possession, preference, routine, schedule, terms and work_event have base rows; the 8 policy rows are adapter rows.

**Generation receipt (ADR 0320).** The live generation test in each port writes a `resident-generation-v2` receipt,
which aimodel reads, one file per port. A run holds `schema`, `port`, `run_id` (the load record's, lowercase),
`adapter_id`, `peak_bytes`, `peak_method` and `assets`. Each asset is `step`, `path` and `files`, a list of
`{path, sha256}` copied from the load record's pinned files (MODELRUNTIMEKIT_SPEC § Resident base with LoRA adapters,
Load record and the live test). The builder refuses an asset whose list is empty. Each new run is merged into the
port's file, which keeps the newest run's fields at the top. `runs` holds up to three runs, oldest first, with the new
one last: earlier runs are kept only when they have the same `schema` and `port` and a different `run_id`. A
`summary` gives `runs` (the count), `complete` (three runs), `run_ids`, `peak_method` and `peak_bytes_max`. A file
of any other schema, the retired v1 (one sha256 per asset) included, adds no runs.

**Placement check (Swift).** Before its first prefill, each Swift live generation test (zero and adapted selectors)
refuses the run on any miss, and the test fails naming the value. The placement is a record of the load path, not a
proof of where the graph runs (see the stack-sample note at the Arctic member graphs). The base's placement record
must read `neural-engine` for both the requested unit and the loaded unit. The bundle id, the OS build and the asset's
`main.hash` must equal `MOOT_LORA_EXPECT_BUNDLE_ID`, `MOOT_LORA_EXPECT_OS_BUILD` and `MOOT_LORA_EXPECT_MAIN_HASH`.
All three are required and have no default in code. An unset or empty one fails the test naming the variable; it
never skips and never passes. A mismatch fails the test naming the expected and the observed value. The check is Swift
only, because the resident adapter path is not built in either port (§ Base and adapters).

## Known gaps

These are places where the code does not yet meet this specification, plus explicitly labelled port differences
and open out-of-zone integration items. They stay listed until resolved. A port difference or integration item is
not by itself a defect in this kit's behaviour. Where the contract above had to pick one port's behaviour, the gap
is marked "ruling".

| Gap | Rule | Where |
|---|---|---|
| Rust's NomicBERT encoder is a separate later work order after Bob's step-7 Medium pick and the lab's package. Until it lands, Rust runs Arctic members at 512 only: the ONNX form has one length, and the candle `bert` stand-in left with the candle member (ADR 0030). | R-347 | Rust Arctic member runtime |
| The 512 vector checks the shipped member's shortest and longest reference spans (31 and 510 content tokens) against lab probabilities in both ports. The exact 1-content-token lab case, with lab logits, is in follow-up order `fek-arctic-size-vectors`, once aimodel exports it beside the stand-in. Above-512 vectors follow in the same order once aimodel's member-size-list exports arrive: `bert` stand-in [512, 2048] and FAL [512, 2048, 8192], both for Core AI. | R-347, S-436 | Arctic member live parity vectors |
| The ports advertise different Tiny adapter IDs: Swift `tiny-fact-values-v8-source-attribution-v1-calendar-v2-full-clause-v1`, Rust `tiny-fact-values-v16`. Ruling: which string is the one ID. | § Active native adapters | Swift `TinyFactTemplateAdapter.swift:20`, Rust `tiny_fact_template_adapter/shaped_fact_extractor_for_tiny_fact_template_adapter.rs:15` |
| The Rust Tiny adapter sends one request per requested catalog shape from the start (`specialized_fact_templates::for_shape`) and never expands on `NeedsSubdivision`. A failure before any group has completed fails the request; a later failure ends it as a partial result carrying `group_failure:<shape>:<code>`. | § Tiny shape groups | Rust `tiny_fact_template_adapter.rs` (`tiny_fact_template_adapter/shaped_fact_extractor_for_tiny_fact_template_adapter.rs:34-62`) |
| Both ports refuse a `nuextract2` or `nuextract3` native package, so the NuExtract 2 engine this document describes does not run. | § Active native adapters, § NuExtract 2 grouped native requests, § Rejection reason counts | Swift `NativeFactPackage.swift:19`, Rust `native_fact_package.rs` (`native_fact_package/native_fact_package_impl.rs:17-26`) |
| Arctic selector manifest checks differ. Swift's resolver and serve apply the set listed in § Template projection. The Rust resolver also refuses an empty-string label and a non-integer top_k. Rust serve skips head order and the per-file template set and identity format (it checks the template directory digest against `template_sha256`) and adds every `variant__*` head multilabel and the ONNX form's `output` block, graph and `vocab.txt` (§ Finder router package, **Rust ONNX standalone selector**). Ruling: whether the Rust-only checks join the contract. | § Template projection (installed library) | Rust `selector_package/installed_template_library.rs:17-109` (resolver); the Rust standalone selector's load (serve) |
| Rust serve's `RuntimeFailure` carries no reason, so a refused selector library is written to stderr ("AriaResident: … refused: <reason>") and serve fails `UnsupportedPackage` instead of with the library error. | § Template library v4 (packages) | Rust AriaMcpKit `arctic_selector_runtime/refused.rs:8-11` |
| The threshold-mode identity suffix is `\nthreshold_mode:<mode>` in Rust, `:threshold_mode:<mode>` in Swift. | § Finder router package (threshold mode) | Swift `apps/mootx01/Sources/MootFactExtractorActivation/ProcessModelRuntime+FindersSelectedExtractor.swift:54`, Rust AriaMcpKit `fact_finders_runtime/selected_extractor.rs:65` |
| Swift checks a Core AI judge's files at two times: the file roles (the tokenizer) when `freshJudge()` builds the judge, and every pinned file just before its first call compiles the asset (`VerifiedFactJudge`). A file-role failure comes out of the runtime as `unsupportedPackage` (it is not a `RuntimeFailure`, so the hosted backend does not pass it through); a failure at the second check comes out of `classify` as `invalidRequest`, and that judge keeps refusing every later call until its backend unloads. Rust checks every pinned file once, just before the model is read on each runtime backend load (`FactJudgeLoader::load`; the cross-encoder judge hashes them again just before its ONNX Runtime session is built); the runtime reports a file that differs as `UnsupportedPackage` for that load (a failed walk ending, `WalkFailure::Failed`) and keeps no refusal (the package's own `LazyFactJudge`, not the product path, keeps a failed load and refuses every later call with `InvalidRequest`; a refused walk or one with no rung is `Unavailable` there and is not kept). Ruling: whether a refused judge keeps refusing until it unloads. | § Package checks after a load (model judge) | Swift `FactJudgePackage.swift:111-119`, `VerifiedFactJudge.swift:28-41`, `FactJudgeRuntimeBackend.swift:14-28`, Rust `fact_judge_package/fact_judge_loader.rs:26-37` and `fact_judge_package/lazy_fact_judge.rs:7-17`, `kept_load.rs`, `fact_judge_runtime/fact_judge_backend_registry.rs:40-45` |
| When the model omits a requested relation, Swift records `missing_relation:<relation>` and treats the call as completed (every shape covered, `complete: true`); Rust records the same reason but returns a partial result (`complete: false`, the shape left unattempted, stop reason "model omitted required relations"). Ruling: whether an omitted relation leaves its shape covered. | completed calls establish coverage (§ Tiny shape groups, rejection counts) | Swift `TinyFactTemplateAdapter.swift:102-103`, `TinyFactTemplateAdapter+Parse.swift:21`, Rust `tiny_fact_template_adapter/shaped_fact_extractor_for_tiny_fact_template_adapter.rs:58,92-99` |
| A native package manifest with `"engine": null` is accepted as Tiny in Swift (read as absent) and refused in Rust. Ruling: whether null is absent. | interface § Native package engine selection (absent engine is Tiny) | Swift `NativeFactPackage.swift:18-19`, Rust `native_fact_package.rs` (`native_fact_package/native_fact_package_impl.rs:17-26`) |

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

## Rejection reason counts

Persist valid facts independently of rejected siblings. Preserve bounded rejection
reason counts as optional `rejectionReasonCounts` metadata in typed progress and
the existing canonical fact artifact. Model usefulness is measured from stored
facts through ordinary queries; recipe accuracy is not an implementation gate.
Templates and selectors remain provider adapters behind the same shaped request
and result contracts. The active adapters are Tiny (its adapter ID in § Active native adapters) and NuExtract2 v5;
§ Known gaps lists where the code departs from that.
