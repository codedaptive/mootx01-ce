//! `V2ConnectionProposalsRequest`: the `moot_connection_proposals` arguments.

use uuid::Uuid;

/// `moot_connection_proposals`: the estate's proposed edges awaiting review.
#[derive(Debug, Clone, PartialEq, Eq)] pub struct V2ConnectionProposalsRequest { pub limit: usize, pub estate_id: Option<Uuid> }
