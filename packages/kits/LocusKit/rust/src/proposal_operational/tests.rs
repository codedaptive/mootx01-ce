use super::*;
use crate::estate_types::LatticeAnchor;
use crate::proposal::Proposal;

mod proposal_accessors_tests;
mod proposal_confidence_bucket_ord_tests;

fn p_with(bits: i64) -> Proposal {
    let mut p = Proposal::new(
        "p".to_string(),
        "d".to_string(),
        LatticeAnchor::udc("547"),
        0,
    );
    p.operational_bitmap = bits;
    p
}
