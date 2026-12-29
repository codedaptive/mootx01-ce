//! `impl V2DataMobilityService`: the constructor.

use super::V2DataMobilityService;

impl<A, L> V2DataMobilityService<A, L> { pub fn new(authority: A, lower: L) -> Self { Self { authority, lower } } }
