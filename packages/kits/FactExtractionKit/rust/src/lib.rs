//! Provider-neutral source-grounded fact extraction contract.
//! Swift mirror: `Sources/FactExtractionKit`.

pub mod compute_placement;
pub mod contract;
pub mod continuation;
pub mod grounding;

pub use compute_placement::*;
pub use contract::*;
pub use continuation::*;
pub use grounding::*;

pub mod canonical_fact;
pub mod shape_catalog;
pub use canonical_fact::*;
pub use shape_catalog::*;

pub mod qualification;
pub use qualification::*;

pub mod source_attribution;
pub use source_attribution::SourceAttributionProof;

pub mod fact_template;
pub use fact_template::*;

pub mod fact_finder;
pub use fact_finder::*;

pub mod fact_router;
pub use fact_router::*;

pub mod fact_level_map;
pub use fact_level_map::*;

pub mod fact_judge;
pub use fact_judge::*;

pub mod fact_confidence_floor;
pub use fact_confidence_floor::*;

pub mod fact_observation;
pub use fact_observation::*;
