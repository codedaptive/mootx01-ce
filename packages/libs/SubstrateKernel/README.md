# SubstrateKernel

Layer 2: bandwidth-bound bit operations of the four-package substrate split.

**Status:** built; four-package split complete (per
`docs/engineering/HARNESS_REFERENCE.md#6-the-four-package-substrate-split`
Phase 6 and the 2026-05-29 addendum). Consumers depend on this package
directly; the transitional `@_exported` re-export shim has been removed.
`SubstrateLib` is RETAINED as the orchestration package of the
four-package end-state (verbs, row-state automaton, AuditGate), not
deleted.

## What lives here

The hot path: the kernel dispatch (`PortableKernel`, with ScalarKernel as
the reference every backend matches bit for bit; Swift backends
SimdKernel, NeonKernel and MetalKernel; Rust backends SimdKernel, behind
the `simd-nightly` feature, and Avx512HammingKernel, never auto-selected),
HammingNN top-K, `BitField`, FloatVecOps, Int8Vec, and the `SHA256`,
HKDF and PBKDF2 primitives. SimHash dispatches through the kernel protocol; its math
lives in SubstrateTypes. The conformance-harness primitives this package
owns are `bit_field_masked_equals` (HARNESS_REFERENCE §2.8) and
`hamming_nn` (§8.2).

The `AuditGate` write gate is **not** here: it lives in `SubstrateLib`
(the orchestration layer) because it validates against
`RowStateAutomaton`; it *consumes* this package's `BitField` and
`SHA256`. The content-ID (`AuditGate.contentID`) is also computed there.
The HLC `HLCGenerator` clock-maker lives in `SubstrateTypes`
alongside the `HLC` value type.

See `docs/engineering/HARNESS_REFERENCE.md` §6 for
the breakdown of where each substrate primitive lives. §6.2 is stale
for this package (see `AGENTS.md`, drift item 11). Cookbook v1.0 §20
gives the rationale.

## Dependency graph

```
SubstrateTypes       (no in-repo dependencies)
IntellectusLib       (no in-repo dependencies; telemetry leaf)
SubstrateKernel      (depends on SubstrateTypes, IntellectusLib)
ContextDistillLib    (Swift: depends on MootProductIdentity,
                      packages/libs/ContextDistillLib/Package.swift:27; the
                      Rust crate depends on substrate-kernel and
                      moot-product-identity,
                      packages/libs/ContextDistillLib/rust/Cargo.toml:17-18)
SubstrateML          (depends on SubstrateTypes, SubstrateKernel,
                      ContextDistillLib, IntellectusLib)
```

Swift (SPM):       `.package(path: "../SubstrateKernel")`
Rust  (Cargo):     `{ path = "../../SubstrateKernel/rust" }`

## Layout

```
SubstrateKernel/
├── AGENTS.md
├── Package.swift                          (Swift SPM)
├── README.md
├── Sources/SubstrateKernel/               (Swift sources, 38 files)
├── Tests/SubstrateKernelTests/            (Swift tests, 19 files)
├── Tests/Integration/                     (Swift integration tests, 1 file)
└── rust/
    ├── Cargo.toml                         (Rust crate)
    ├── src/                               (12 files and 8 module folders; lib.rs declares the modules)
    └── tests/                             (14 files and `serial/`)
```

The kit's changelog is `docs/reference/SUBSTRATEKERNEL_CHANGELOG.md`.

## Substrate end-state

`SubstrateLib` is RETAINED as the orchestration package of the
four-package end-state (it holds the verb mechanics, the row-state
automaton, and the AuditGate write gate, which fit none of
Types/Kernel/ML; see the 2026-05-29 addendum). The migration re-pointed
every downstream consumer to the appropriate sibling(s) and removed the
temporary `@_exported` re-export shim: it did NOT delete `SubstrateLib`.

## License

MIT OR Apache-2.0 (matches `SubstrateLib`).
