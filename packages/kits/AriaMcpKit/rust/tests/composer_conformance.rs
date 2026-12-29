//! composer_conformance.rs
//!
//! Central conformance suite for the Rust result_composer — ARIA_MCP_INTERFACE
//! §11 grammar. Reads the SAME physical fixture as the Swift port at:
//!   `packages/kits/AriaMcpKit/Tests/Conformance/composer_fixtures.json`
//! (CARGO_MANIFEST_DIR resolves to `packages/kits/AriaMcpKit/rust/`; the
//! fixture is one level up at `../Tests/Conformance/`).
//!
//! Both the text payload and the structuredContent JSON are compared
//! byte-identically to the golden values in the fixture. A discrepancy
//! in either port must be resolved by updating the fixture — both ports
//! change together.
//!
//! Row format: uuid · subject · bestSpan · sscFacts · eventTime · score (S1)
//!             uuid · subject · bestSpan · sscFacts · eventTime (S2)
//! The row schema carries no activeAdornments, firstSentence or ssc (object) field.

mod support;
mod verify_case;
mod fixture_cases;
mod row_columns;
