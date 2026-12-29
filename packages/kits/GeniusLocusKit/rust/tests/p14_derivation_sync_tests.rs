//! P14: transport moves source and immutable result rows; the receiving estate
//! alone decides whether they become readable facts. No model runs on B.

mod support;
mod transport_preserves;
mod acceptance_order;
mod late_arrival;
mod g7_refresh_sweep;
mod g8_source_sweep;
mod publication_sweeps;
mod duplicate_and_replacement;
mod classifier_and_qualification;
mod receiver_configuration;
mod quality_rank;
mod identity_refresh;
mod binding_repair;
mod source_regrade;
mod contested_facts;
mod erase_refusal;
