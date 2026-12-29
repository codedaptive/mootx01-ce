use ort::environment::EnvironmentBuilder;

use crate::environment_build::EnvironmentBuild;

impl EnvironmentBuild for EnvironmentBuilder {
    fn with_telemetry(self, enable: bool) -> Self {
        EnvironmentBuilder::with_telemetry(self, enable)
    }

    fn commit(self) -> ort::Result<bool> {
        EnvironmentBuilder::commit(self)
    }
}
