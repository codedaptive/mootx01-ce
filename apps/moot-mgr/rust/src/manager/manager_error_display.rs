use super::ManagerError;

impl std::fmt::Display for ManagerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ManagerError::NotStarted => f.write_str("manager not started"),
            ManagerError::InvalidRetention => f.write_str("invalid retention window"),
            ManagerError::Storage { reason } => write!(f, "storage error: {reason}"),
            ManagerError::ObserverSink { reason } => f.write_str(reason),
            ManagerError::UnknownTopologyView => f.write_str("unknown topology view"),
        }
    }
}
