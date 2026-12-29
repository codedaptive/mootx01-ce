//! The distil helpers the v23.2 tests share, and the full-row conformance runner from the
//! shared copy in tests/shared/v23_full_row.rs.

use context_distill_lib::complete_content::ReferenceExpansionLimits;
use context_distill_lib::converter::ContextDistillConverter;
use context_distill_lib::distiller::ContextDistiller;
use context_distill_lib::input::DistillationInput;

#[path = "../shared/v23_full_row.rs"]
mod v23_full_row;

pub(super) use v23_full_row::run_v23_full_row_conformance;

pub(super) fn mode(result: &context_distill_lib::distiller::DistilledRepresentation) -> &str {
    result.selection_details["mode"].as_str().expect("mode")
}

pub(super) fn distill(
    source: &str,
    converter: ContextDistillConverter,
) -> context_distill_lib::distiller::DistilledRepresentation {
    ContextDistiller::new(ReferenceExpansionLimits::new(8_388_608, 64)).distill(&DistillationInput::new(source, ""), converter)
}
