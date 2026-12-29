use super::recording_builder::RecordingBuilder;
use crate::environment_build::EnvironmentBuild;

impl EnvironmentBuild for RecordingBuilder {
    fn with_telemetry(self, enable: bool) -> Self {
        self.log.borrow_mut().push(format!("with_telemetry({enable})"));
        self
    }

    fn commit(self) -> ort::Result<bool> {
        self.log.borrow_mut().push("commit".to_string());
        Ok(true)
    }
}
