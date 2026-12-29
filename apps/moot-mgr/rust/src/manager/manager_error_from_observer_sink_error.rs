use observer_sink::ObserverSinkError;

use super::ManagerError;

impl From<ObserverSinkError> for ManagerError {
    fn from(e: ObserverSinkError) -> Self {
        match e {
            ObserverSinkError::Storage(error) => ManagerError::from(error),
            ObserverSinkError::MigrationRequired { .. } => ManagerError::ObserverSink {
                reason: e.to_string(),
            },
        }
    }
}
