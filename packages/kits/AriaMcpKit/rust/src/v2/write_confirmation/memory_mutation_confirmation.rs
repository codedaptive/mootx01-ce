/// The success replies of the memory mutations: update, withdraw, erase,
/// confirm, move, link and review_tunnel.
///
/// The ids these calls name are the caller's, so no reply data or text carries
/// them. What stays is what the server minted or decided: the erase outcome and
/// refused siblings, a new tunnel id, a defaulted lifecycle, and the
/// endorsement and contest state of a review.
pub struct V2MemoryMutationConfirmation;
