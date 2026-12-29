//! ADR-037 template mask on KGFact: encode/decode against the shared vector,
//! the row codec, the fact-query filter and the registry record of template bits.
//!
//! The tests live under `template_mask_tests/`, one file per behaviour; the shared helpers are in `support.rs`.

mod support;
mod codec;
mod fact_query_filter;
mod registry_record;
