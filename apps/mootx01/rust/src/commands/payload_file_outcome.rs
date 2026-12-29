#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PayloadFileOutcome {
    Placed,
    Unchanged,
    Missing,
    Failed { reason: String },
}

impl PayloadFileOutcome {
    pub fn line(&self, file_name: &str, missing_detail: &str) -> String {
        match self {
            PayloadFileOutcome::Placed => format!("✓ {file_name}: placed from the release payload"),
            PayloadFileOutcome::Unchanged => format!("✓ {file_name}: already in place"),
            PayloadFileOutcome::Missing => format!("! {file_name}: not placed, no release payload carries it{missing_detail}"),
            PayloadFileOutcome::Failed { reason } => format!("✗ {file_name}: not placed, {reason}"),
        }
    }
}
