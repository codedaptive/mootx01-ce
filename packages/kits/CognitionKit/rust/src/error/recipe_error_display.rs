use std::fmt;

use super::RecipeError;

impl fmt::Display for RecipeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RecipeError::MissingCapability(cap) => write!(
                f,
                "RecipeError.missingCapability: NeuronKit capability '{}' is not available; recipe cannot run.",
                cap.raw_value()
            ),
            RecipeError::InsufficientBranches { minimum, provided } => write!(
                f,
                "RecipeError.insufficientBranches: need at least {} branches, got {}.",
                minimum, provided
            ),
            RecipeError::DuplicatePlanName(name) => write!(
                f,
                "RecipeError.duplicatePlanName: plan name '{}' appears more than once; plan names must be unique.",
                name
            ),
            RecipeError::SilentConceptLoss {
                branch_id,
                lost_concepts,
            } => write!(
                f,
                "RecipeError.silentConceptLoss: branch {} lost {} concept(s): {}.",
                branch_id,
                lost_concepts.len(),
                lost_concepts.join(", ")
            ),
            RecipeError::TournamentNoWinner { disqualified_count } => write!(
                f,
                "RecipeError.tournamentNoWinner: no rankable survivor ({} branch(es) disqualified).",
                disqualified_count
            ),
            RecipeError::UserConfirmationRequired { action } => write!(
                f,
                "RecipeError.userConfirmationRequired: '{}' requires explicit human confirmation.",
                action
            ),
            RecipeError::TooManyPlans { count, maximum } => write!(
                f,
                "RecipeError.tooManyPlans: {} plans exceeds the maximum of {}.",
                count, maximum
            ),
            RecipeError::TooManyOriginEntries { count, maximum } => write!(
                f,
                "RecipeError.tooManyOriginEntries: {} origin entries exceeds the maximum of {}.",
                count, maximum
            ),
            RecipeError::InvalidCap { value } => write!(
                f,
                "RecipeError.invalidCap: cap must be > 0, got {}; pass None to synthesize without a cap.",
                value
            ),
            RecipeError::InvalidConfiguration { parameter, reason } => {
                write!(f, "RecipeError.invalidConfiguration: {} {}.", parameter, reason)
            }
        }
    }
}
