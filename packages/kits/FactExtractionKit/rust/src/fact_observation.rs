//! What the selected-Tiny chain reports to an in-process observer: each
//! source request's spans, route (with the router's decision), generations,
//! parses and judge scores, and each model call's seconds. Swift mirror:
//! `FactExtractionObservation.swift`.

mod fact_extraction_observation;
mod fact_extraction_observer;
mod fact_extraction_stage;
mod fact_parsed_row;
mod fact_route_explanation;
mod fact_route_group_detail;

pub use fact_extraction_observation::FactExtractionObservation;
pub use fact_extraction_observer::FactExtractionObserver;
pub use fact_extraction_stage::FactExtractionStage;
pub use fact_parsed_row::FactParsedRow;
pub use fact_route_explanation::FactRouteExplanation;
pub use fact_route_group_detail::FactRouteGroupDetail;
