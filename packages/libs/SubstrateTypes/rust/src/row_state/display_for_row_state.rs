use super::RowState;

impl std::fmt::Display for RowState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // English state names used in user-facing error messages.
        // These are the canonical lowercase names that surface at the ARIA
        // boundary, consistent with the moot tool descriptions and cookbook §9.1.
        let name = match self {
            RowState::Active     => "active",
            RowState::Pending    => "pending",
            RowState::Contested  => "contested",
            RowState::Accepted   => "accepted",
            RowState::Superseded => "superseded",
            RowState::Decayed    => "decayed",
            RowState::Withdrawn  => "withdrawn",
            RowState::Expired    => "expired",
            RowState::Rejected   => "rejected",
            RowState::Tombstoned => "tombstoned",
        };
        write!(f, "{name}")
    }
}
