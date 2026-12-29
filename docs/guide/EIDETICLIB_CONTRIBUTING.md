# Contributing to EideticLib

Thanks for considering a contribution. EideticLib aims to be a small, deterministic, conformance-gated text-to-anchor primitive; that frame shapes what contributions fit naturally and what don't.

## Where contributions land easily

**Cross-language conformance vectors.** New entries in `Tests/SharedVectors/` (`lookup_vectors.json`, `grammar_vectors.json`, `segmenter_vectors.json`, `code_state_vectors.json`, `word_class_vectors.json`) that cover edge cases are welcome. Add the vector, run both ports, and check that both agree. `lookup_vectors.json` is regenerated with `make regen-lookup-vectors`.

**Tests.** A Rust test carries the snake_case form of its Swift twin's function name, or the shared-vector id when it is vector-driven.

**Documentation.** README clarifications, API doc comments and worked examples are easy to land.

## Where contributions need discussion first

**Classification changes.** EideticLib holds no classification data or algorithm: the FDC lexicon, signatures, tokenizer, stemmer, normalizer and word classes belong to LatticeLib. A change to how a term classifies is a change there, not here.

**New public API surface.** EideticLib's public surface is intentionally small (`lookup`, `warm`, the code grammar and state, the sentence splitter and the scored-anchor view). Adding to it expands the maintenance burden. Open an issue describing the use case; often there is a way to support what you need without growing the API. A public API change updates `EIDETICLIB_SPEC.md` and `EIDETICLIB_INTERFACE.md` in the same change.

**New runtime dependencies.** EideticLib depends on LatticeLib and nothing else in the repository, and on `serde` and `serde_json` in Rust. LatticeLib must never depend on EideticLib. New dependencies need justification.

## What doesn't fit

**LLM-based resolution** of any kind. EideticLib is the offline-deterministic path by design; calls that need richer language understanding belong to a different layer.

**State or I/O.** No estate access, no network, no clock, no randomness. Every function is pure apart from LatticeLib's novel-token pool.

## Development setup

Clone the repository. You need the Swift toolchain (Swift 6.2 or later, macOS 27) and stable Rust (1.75 or later). Build and test through make, from the repository root:

```bash
make test-one DIR=packages/libs/EideticLib        # Swift package
make test-one DIR=packages/libs/EideticLib/rust   # Rust crate
```

Both ports must pass. A change that touches the lookup path or the shared vectors also needs the consumers that pin it re-tested (NeuronKit at least); a change to `sentences` needs CorpusKit.

## Pull request checklist

Before opening a PR:

1. Both ports build and their test suites pass.
2. The shared vectors pass in both languages.
3. New code follows the existing style: leading doc comments that describe what the module does and why, not just what the functions are.
4. No em-dashes in prose. The repo uses standard hyphens, parenthetical commas, or sentence breaks instead. This is a style choice across the project; please match it.

## Voice

Documentation and comments are factual rather than promotional. The kit does what it does; we describe it that way. No "blazingly fast," no "elegant," no marketing adjectives. If a thing is genuinely surprising or hard-won, the comment can say so plainly; that's different from selling.

## License and copyright

By contributing, you agree that your contributions are licensed under the same terms as the rest of the project: MIT or Apache 2.0 for code (your choice; we keep both options open for downstream), CC-BY-SA 3.0 for additions to `Sources/EideticLib/Resources/UDCSchedule.json`, and CC0 for additions to `Sources/EideticLib/Resources/WikidataSubset.json`. Don't add data to the wrong file; the license boundary depends on the file path.

If your contribution is substantial and you'd like to be acknowledged in a separate AUTHORS file, mention it in your PR.

## Reporting issues

Issues are welcome. For bug reports, include:

- The input that triggered the unexpected behavior (the exact string).
- The expected output and the actual output.
- The Swift / Rust version and the OS.
- Whether the issue reproduces in both ports or only one.

For feature requests, describe the use case before the proposed feature. The use case is the load-bearing part; the feature is often a different shape than the requester originally imagined.
