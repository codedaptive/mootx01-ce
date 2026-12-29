// RECALL_ROUTES: the ordered route list.

use super::{RecallRoute, CROSS_ENCODER_ROUTE};

/// The ordered route list the coordinator applies once per scored recall.
/// `apply_recall_routes` fires the first entry whose preference is on and
/// whose predicate is true, then stops. Adding a route is appending an entry
/// here (with its own preference key, predicate and transform); the apply
/// function does not change.
pub const RECALL_ROUTES: &[RecallRoute] = &[CROSS_ENCODER_ROUTE];
