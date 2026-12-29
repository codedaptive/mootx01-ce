// composed_recall_operators.rs
//
// The pure composed-recall operators (`composed_recall_operators.rs`) against
// the shared fixture ../Tests/Conformance/composed_recall_vectors.json, case
// for case with the Swift twin `ComposedRecallOperatorTests.swift`. Every
// expectation is an exact ordered list; enum parameters decode from the
// fixture's cross-port Codable shape through serde.

mod fixture;
mod parameters;
mod scoring;
mod sequence;
mod support;
mod unit_selection;
mod whole_seconds;
