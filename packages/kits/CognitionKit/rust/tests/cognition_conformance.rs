//! Migration-ranking vector conformance, Rust side. Reads the SAME
//! `Tests/CognitionKitTests/Fixtures/cognition_vectors.json` the Swift
//! `CognitionVectorConformanceTests` suite reads and asserts every
//! migration-ranking function reproduces the expected outputs. Floats travel
//! as bit-pattern hex strings, so equality is exact and JSON-precision-safe.
//!
//! A failure here is a cross-version drift signal. The artifact is
//! re-recorded only from the Swift leg (the design surface), only after a
//! DELIBERATE behavioral change:
//!   RECORD_COGNITION_VECTORS=1 make test-one DIR=packages/kits/CognitionKit SWIFT_TEST_ARGS="--filter CognitionVectorConformance"
//!   (the record run fails by design, "RECORD MODE", after it rewrites the fixture)

mod support;

mod migration_ranking;
