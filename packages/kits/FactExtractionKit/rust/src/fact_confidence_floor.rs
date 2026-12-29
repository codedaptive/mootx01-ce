//! The estate-wide confidence floor (contract 2.0.0 C17). The user sets it
//! from the moot command line; a candidate whose confidence is below it is
//! not stored and is never shown for review. The floor is applied when a
//! source's facts are staged, so raising it later never deletes a stored
//! fact. The default is 0, which keeps every candidate.
//! Swift twin: `Sources/FactExtractionKit/FactConfidenceFloor.swift`.

mod apply_confidence_floor;
mod apply_confidence_floor_to_response;
mod below_floor_reason;
mod default_confidence_floor;
mod validated_confidence_floor;

pub use apply_confidence_floor::apply_confidence_floor;
pub use apply_confidence_floor_to_response::apply_confidence_floor_to_response;
pub use below_floor_reason::BELOW_FLOOR_REASON;
pub use default_confidence_floor::DEFAULT_CONFIDENCE_FLOOR;
pub use validated_confidence_floor::validated_confidence_floor;

#[cfg(test)]
mod tests;
