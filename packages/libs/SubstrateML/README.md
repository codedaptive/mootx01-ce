# SubstrateML

Layer 3: learning + graph algorithms of the four-package SubstrateLib split.

**Status:** built. The four-package split is in place
(`docs/engineering/HARNESS_REFERENCE.md` §6; invariant I-30 in
`docs/reference/SUBSTRATEML_SPEC.md`). Every symbol listed below lives in this
package. SubstrateLib is retained as the orchestration package (verb mechanics,
row-state automaton, AuditGate) and does not re-export this package; consumers
depend on the packages they use. The 2026-05-29 decision that keeps SubstrateLib
is recorded in `docs/validation/CLAIMS_LEDGER.md`.

## What lives here

Cold path / dreaming-driven: `MatrixDecay`, `MomentSummary`,
`BradleyTerryEstimator`, `AnomalyDetection`, `InformationTheory`,
`TemporalCompression`, `PartialStateRecall`, `FFT`,
`NMFAlternatingLeastSquares`, `EigenvalueCentrality`, `AuditLogFold`,
`TierContributionFingerprint`, `PairingHandshake`. The package also holds the
other public types in `Sources/SubstrateML` (lattice, shingle, sampling,
community, apriori, association-rule, formal-concept (FCA), content-fingerprint,
token-compaction and PPMI families); HARNESS_REFERENCE.md §2.0 maps each
primitive to its files. Tier-2 and Tier-3 harness primitives are in this package
(HARNESS_REFERENCE.md §6.3).

See `docs/engineering/HARNESS_REFERENCE.md` §2.0 for the canonical per-primitive
map of where each substrate primitive lives, §6.3 for this package's summary,
and cookbook v1.0 §20 for the rationale.

## Dependency graph

```
SubstrateTypes        (no deps)
       │
       ▼
SubstrateKernel       (depends on SubstrateTypes, IntellectusLib)
       │
       ▼
SubstrateML           (depends on SubstrateTypes, SubstrateKernel, ContextDistillLib, IntellectusLib)
```

ContextDistillLib and IntellectusLib are outside the four-package split;
IntellectusLib is the zero-dependency telemetry leaf.

From a package under `packages/libs/`: Swift `.package(path: "../SubstrateML")`,
Rust `{ path = "../../SubstrateML/rust" }`. From a kit under
`packages/kits/<Kit>/`: Swift `.package(path: "../../libs/SubstrateML")`, Rust
`{ path = "../../../libs/SubstrateML/rust" }`.

## Layout

```
SubstrateML/
├── AGENTS.md  SKILL.md  README.md
├── Package.swift                          (Swift SPM)
├── Sources/SubstrateML/                   (170 Swift files)
├── Tests/
│   ├── SubstrateMLTests/                  (Swift Testing suites)
│   ├── Integration/SubstrateMLIntegrationTests/  (integration group: JacobiSVD parallel rounds)
│   └── SharedVectors/                     (PPMI, ambient narrowing)
└── rust/
    ├── Cargo.toml                         (Rust crate substrate-ml)
    ├── src/                               (45 module files plus lib.rs; parts in same-named folders)
    └── tests/                             (14 test files compiled as one program `main` via tests/main.rs)
        └── serial/mod.rs                  (shared Intellectus sink/enabled lock)
```

## License

MIT OR Apache-2.0 (matches `SubstrateLib`).
