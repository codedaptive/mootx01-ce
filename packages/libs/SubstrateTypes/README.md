# SubstrateTypes

Layer 1 of the four-package substrate (I-30): the value types every kit uses
to describe the substrate, plus the scalar reference algebra over them
(Hamming, Jaccard, SimHash signing, OR-reduce, bitwise algebra, FNV-1a,
HLC generation). No I/O, no transcendentals, no SIMD or Metal.

The four-package split is complete. Consumers depend on this package
directly. SubstrateLib is the orchestration layer. Its Swift target does not
re-export this package; its Rust crate re-exports a few types
(`pub use substrate_types::...`).

## Dependency graph

```
              SubstrateLib            (orchestration: verbs, automaton, AuditGate)
                ↑    ↑    ↑
       SubstrateML  ↑   SubstrateKernel
                ↘  ↑  ↙
              SubstrateTypes          (no in-repo dependencies)
```

SubstrateML also depends on SubstrateKernel; the arrows above show only the
dependency on SubstrateTypes.

Swift (SPM):   `.package(path: "../../libs/SubstrateTypes")`
Rust (Cargo):  `substrate-types = { path = "../../../libs/SubstrateTypes/rust" }`

## Layout

```
SubstrateTypes/
├── Package.swift
├── Sources/SubstrateTypes/        Swift sources
├── Tests/SubstrateTypesTests/     Swift tests (Swift Testing)
└── rust/
    ├── Cargo.toml                 crate substrate-types
    └── src/                       one module per concept; unit tests under src/
```

## Documents

- `AGENTS.md`: working guide covering the surface, invariants, port mapping, validation and doc drift.
- `docs/reference/SUBSTRATETYPES_SPEC.md`, `SUBSTRATETYPES_INTERFACE.md`: the contract.

## License

Functional Source License 1.1 with Apache 2.0 as the future license
(FSL-1.1-ALv2); see `LICENSE` at the repository root.
