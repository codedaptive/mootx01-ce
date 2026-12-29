# NeuronKit

NeuronKit is the algorithms layer above GeniusLocusKit. It provides on-demand
reasoning and stateful autonomic daemons over an estate, in Swift and Rust.
CognitionKit composes its capabilities into recipes; AriaMcpKit and the
`mootx01` app also consume it.

## What the kit provides

- **Reasoning:** lattice-anchor inference, hybrid recall with MMR diversity,
  context synthesis, branch operations, recall-fidelity benchmarks,
  Bradley-Terry tournament scoring, and scenario profiles.
- **Lenses:** structure, topic, preference, prediction and node-motion results
  shaped over substrate primitives. Matrix and graph math belongs to SubstrateML.
- **Reduction and timing:** bounded recall reranking, composition signals,
  query-date windows, and audit-event timing derivation.
- **Autonomic processing:** dreaming and maintenance daemons, policy/state
  stores, and the `AutonomicGovernor`. `SolverBandit` uses Thompson sampling
  to select a dreaming trigger mode: timer, event or hybrid.

Estate access is governed by the GeniusLocusKit boundary in the SPEC. NeuronKit provides neither
storage backends, behaviour recipes nor an MCP server.

## Platforms

- **Swift:** Swift 6.2 tools, macOS 27.0+ and iOS 27.0+ (`Package.swift`).
- **Rust:** the parallel `rust/` crate. Both ports use shared conformance vectors.

## Contracts

Paths are relative to the repository root.

- `docs/reference/NEURONKIT_SPEC.md`
- `docs/reference/NEURONKIT_INTERFACE.md`
- `docs/reference/GENIUSLOCUS_ARCHITECTURE_SPEC.md`
