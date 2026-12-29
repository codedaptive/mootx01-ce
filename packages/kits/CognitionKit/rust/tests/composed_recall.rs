//! The composed-recall executor (`cognition_kit::composed_recall`) over the
//! GeniusLocusKit Part 2 fixture
//! (GeniusLocusKit/Tests/Conformance/composed_recall_vectors.json), case for
//! case with the Swift twin `ComposedRecallTests.swift`. The configurations,
//! filters and expected results are the shared file
//! Tests/CognitionKitTests/Fixtures/composed_recall_cases.json, decoded by
//! both ports.
//!
//! The estate is seeded as the GLK verb tests seed it: every fixture drawer
//! is captured once into its wing and room (so the node tree resolves its
//! placement) and re-filed under its fixed id, event time and lineage; the
//! temporary capture is expunged, and a drawer the fixture marks superseded
//! is moved there by the supersede transition. Tunnels are written straight
//! to the store (the tombstoned one first). Span rows are written under the
//! fixture model and read through a fixed query encoder, so no model runs;
//! BM25 reads the estate's attached CorpusKit engine, which indexes every
//! fixture drawer under its fixed id once the estate is seeded and then
//! reindexes once. Two coordinators share the seeded store, vectors and
//! corpus; only one registers the span source.
//! One mutex guards both coordinators so execution and refusal reads of the
//! shared store and corpus are serialised.

mod support;

mod shared_cases;
mod wire_configuration;
