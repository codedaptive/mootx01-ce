use crate::RungError;

impl std::fmt::Display for RungError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Gap(gap) => write!(f, "{gap}"),
            Self::Providers(error) => write!(f, "{error}"),
            Self::Failed { unit, refusals } => {
                let refusals: Vec<String> =
                    refusals.iter().map(|refusal| format!("{}: {}", refusal.list, refusal.error)).collect();
                write!(f, "no {} provider list opened the model: {}", unit.label(), refusals.join("; "))
            }
        }
    }
}

#[cfg(test)]
#[path = "rung_error_display_tests.rs"]
mod tests;
