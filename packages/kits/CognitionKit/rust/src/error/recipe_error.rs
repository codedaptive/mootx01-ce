use crate::capability::NeuronKitCapability;

/// Errors raised by CognitionKit recipes and the decision core.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecipeError {
    /// A required NeuronKit capability is unavailable. Raised by
    /// `verify_capabilities` BEFORE any execution begins (spec § 4, B-5 (§ 7)).
    MissingCapability(NeuronKitCapability),

    /// A recipe deriving competing branches got fewer inputs than the
    /// minimum it needs to run a meaningful comparison.
    InsufficientBranches { minimum: i64, provided: i64 },

    /// Two or more plans share a name. Plan names key the branch map and
    /// the confirmation step, so a duplicate would silently collide and
    /// leak a derived branch; the recipe rejects it before deriving any.
    DuplicatePlanName(String),

    /// A migration plan's branch silently lost at least one origin concept
    /// (its lost set was non-empty). Non-recoverable; promoting a
    /// disqualified branch raises this (spec C-5). `branch_id` is the
    /// string form of the branch UUID (estate-side identity; empty on the
    /// pure path where no branch exists).
    SilentConceptLoss {
        branch_id: String,
        lost_concepts: Vec<String>,
    },

    /// A tournament produced no rankable survivor (every branch
    /// disqualified, or the input set empty).
    TournamentNoWinner { disqualified_count: i64 },

    /// A recipe reached a step requiring explicit human confirmation and
    /// none was provided. Recipes never auto-confirm (spec B-3).
    UserConfirmationRequired { action: String },

    /// More migration plans than the recipe admits. Each plan derives a
    /// retained COW branch, so an unbounded plan count is a
    /// resource-exhaustion vector. Refused before any branch is derived.
    TooManyPlans { count: usize, maximum: usize },

    /// More origin entries than the recipe admits. Each entry is captured
    /// into every branch, so an unbounded corpus is O(plans × entries)
    /// work. Refused before any branch is derived.
    TooManyOriginEntries { count: usize, maximum: usize },

    /// A `cap` parameter was zero. The type is `usize`, so negative values
    /// cannot occur. `Some(0)` is the one value that yields a silent empty
    /// synthesis set, a vacuous context document, so it is refused as a
    /// caller error like `TooManyPlans` and `TooManyOriginEntries`.
    InvalidCap { value: usize },
    /// A recipe configuration the recipe cannot run as written: a required
    /// slot is empty, a source names nothing to read, a threshold reads a
    /// column the configuration does not request, or a count is out of
    /// range. `parameter` is the configuration path (e.g. `gather`,
    /// `select.thresholds`, `gather[0].chain.depth`); `reason` says what is
    /// wrong. Raised before the recipe reads the estate where the
    /// configuration alone decides it; never answered with a default.
    InvalidConfiguration { parameter: String, reason: String },
}
