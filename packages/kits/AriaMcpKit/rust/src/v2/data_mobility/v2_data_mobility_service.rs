//! `V2DataMobilityService`: admission, the lower, then revalidation.

pub struct V2DataMobilityService<A, L> { pub(super) authority: A, pub(super) lower: L }
