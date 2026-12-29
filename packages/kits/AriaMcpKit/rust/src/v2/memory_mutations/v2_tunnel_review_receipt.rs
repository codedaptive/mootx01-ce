//! `V2TunnelReviewReceipt`: what a tunnel review did in the estate.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum V2TunnelReviewReceipt {
    Endorsed { new_endorser: bool, distinct_endorsers: usize, contested: bool },
    // is_objection distinguishes the model-rejection path (object_to_tunnel)
    // from the user-verdict path (settle_tunnel). The surface hands it to the
    // review confirmation as `reviewer` (`agent` or `user`), which replies
    // `{withdrawn, contested}` with "Recorded an objection to the tunnel." for
    // an objection and `{}` with "Reviewed tunnel." for a user verdict.
    Settled { withdrawn: bool, contested: bool, is_objection: bool },
}
