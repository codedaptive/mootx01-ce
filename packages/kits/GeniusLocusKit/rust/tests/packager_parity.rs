// packager_parity.rs
//
// Cross-port conformance test for GLKResultsPackager.
//
// Reads ONE shared JSON fixture at
//   Tests/Conformance/packager_golden_pins.json
// and asserts identical level/confidence/has_answer_block/row_count per
// gate branch — the golden-pin-twin discipline: one fixture, two ports,
// same assertions.
//
// The Swift twin is
//   Tests/GeniusLocusKitTests/GLKResultsPackagerParityTests.swift
// and must pass on the same fixture with the same expected values.
//
// Pins covered:
//   pin-A: never mode → rowsOnly, all hits, no cliff cutoff
//   pin-B: CONFIDENT gate (m1≥t1, m2≥t2, m4=true) → l0AnswerOnly
//   pin-C: INTERMEDIATE gate (m2<t2) → l1Full with answer block
//   pin-D: WEAK gate (m1<t1') → rowsOnly, no answer block (spec §5)
//
// Pieces: the golden-pin test in `golden_pins`; the citation-id and
// empty-answer tests in `citations`; the fixture hit builders in `support`.

mod citations;
mod golden_pins;
mod support;
