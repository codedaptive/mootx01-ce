//! What the dream sink did with one candidate.

/// What the dream sink did with one candidate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DreamedTunnelOutcome {
    /// A dreamed tunnel was inserted under the candidate's uppercase hyphenated
    /// UUID with LocusKit's capture audit event in one transaction.
    Created { tunnel_id: String },
    /// The pair's retired dreamed tunnel had its retired bit cleared with
    /// LocusKit's mutate audit event in one transaction; no new row.
    Revived { tunnel_id: String },
    /// The pair has a dreamed tunnel that is not retired; nothing written.
    DreamedTunnelPresent { tunnel_id: String },
    /// The pair has a declared tunnel; it is left as it is and nothing is written.
    DeclaredTunnelPresent { tunnel_id: String },
    /// The candidate did not pass the § 12.5 gate; nothing written for it.
    GateNotPassed,
    /// An endpoint names no live drawer (absent, tombstoned, or with no
    /// resolvable wing and room); nothing written.
    EndpointMissing { drawer_id: String },
    /// The call's bound of creates plus revivals was already spent; nothing written.
    BoundReached,
}
