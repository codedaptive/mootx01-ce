// coverage.rs: byte ranges, outcomes and the coverage a derivation result reports.

mod derivation_coverage;
mod derivation_outcome;
mod source_byte_range;

pub use derivation_coverage::DerivationCoverage;
pub use derivation_outcome::DerivationOutcome;
pub use source_byte_range::SourceByteRange;
