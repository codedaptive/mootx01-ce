use std::fmt;
use super::ModelHostError;

impl fmt::Display for ModelHostError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotHosted(model) => write!(f, "{model}: not hosted by this process"),
            Self::Unavailable { model, state, reason } => {
                write!(f, "{model}: {}", serde_json::to_value(state).ok().and_then(|v| v.as_str().map(String::from)).unwrap_or_default())?;
                if let Some(reason) = reason { write!(f, ": {reason}")?; }
                Ok(())
            }
            Self::EngineRefused { model, reason } => write!(f, "{model}: the Neural Engine refused it: {reason}"),
            Self::Failed(reason) => f.write_str(reason),
            Self::Unloaded(package_id) => write!(f, "{package_id}: unloaded while it loaded"),
        }
    }
}
