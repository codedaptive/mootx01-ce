//! Golden JSON vector tests for the cross-port wire contract. Assertions
//! check decoded fields and substrings, not whole encoded strings.

mod camel_case_golden;
mod hostile_dimension;
mod support;
mod sync_value_box_golden;
mod timestamp_decode;
mod timestamp_unit_vectors;

pub(crate) use support::{assert_refused_out_of_range, refusal_of};
